use super::*;
use crate::upload_ring::{Reservation, Ring};

pub(super) fn validate_capacity(
    capacity: u64,
    max_buffer: u64,
    alignment: u64,
) -> Result<(), RenderError> {
    if !capacity.is_power_of_two()
        || capacity < 256
        || capacity > max_buffer
        || !alignment.is_power_of_two()
        || alignment > capacity
    {
        return Err(error(
            "upload ring",
            "capacity must be a power of two, at least 256 bytes, aligned for this adapter and within its buffer limit",
        ));
    }
    Ok(())
}

const ALIGN: u64 = wgpu::COPY_BYTES_PER_ROW_ALIGNMENT as u64;

pub(super) struct UploadRing {
    buffer: Option<wgpu::Buffer>,
    allocator: Ring,
    counters: UploadStats,
}

impl UploadRing {
    pub fn new(capacity: u64, device: &wgpu::Device) -> Result<Self, RenderError> {
        validate_capacity(capacity, device.limits().max_buffer_size, ALIGN)?;
        Ok(Self {
            buffer: None,
            allocator: Ring::new(capacity),
            counters: UploadStats {
                capacity,
                ..UploadStats::default()
            },
        })
    }

    pub fn stats(&self) -> UploadStats {
        UploadStats {
            pending_bytes: self.allocator.used(),
            ..self.counters
        }
    }

    pub fn reclaim(&mut self, completed: u64) {
        self.allocator.reclaim(completed);
    }

    pub fn trim_memory(&mut self) {
        if self.allocator.used() == 0 {
            self.buffer = None;
        }
    }

    pub fn queued(&mut self, bytes: u64) {
        self.counters.queue_uploads += 1;
        self.counters.staged_bytes += bytes;
    }
}

impl NativeRenderer {
    fn reserve(&mut self, size: u64) -> Result<Option<Reservation>, RenderError> {
        self.poll(wgpu::PollType::Poll)?;
        if size > self.uploads.allocator.capacity() {
            return Ok(None);
        }
        if let Some(range) = self.uploads.allocator.reserve(size, ALIGN) {
            return Ok(Some(range));
        }
        // A full ring is the only synchronous wait on the normal upload path.
        if self.uploads.allocator.oldest_fence().is_some() {
            self.uploads.counters.waits += 1;
            self.wait_idle()?;
        }
        self.uploads
            .allocator
            .reserve(size, ALIGN)
            .map(Some)
            .ok_or_else(|| error("upload ring", "reservation counters exhausted"))
    }

    pub(super) fn upload(
        &mut self,
        texture: &wgpu::Texture,
        bytes: &[u8],
        pitch: u32,
        size: u64,
    ) -> Result<(), RenderError> {
        let reservation = self.reserve(size)?;
        let offset = reservation.map_or(0, |r| r.offset);
        let create = |size| {
            self.device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("Zest texture staging"),
                size,
                usage: wgpu::BufferUsages::COPY_SRC | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            })
        };
        let dedicated;
        let buffer = if reservation.is_some() {
            self.uploads.buffer.get_or_insert_with(|| {
                self.uploads.counters.buffer_allocations += 1;
                create(self.uploads.allocator.capacity())
            })
        } else {
            dedicated = create(size);
            &dedicated
        };
        {
            let mut data = self
                .queue
                .write_buffer_with(buffer, offset, wgpu::BufferSize::new(size).unwrap())
                .ok_or_else(|| error("upload", "could not reserve queue staging memory"))?;
            let row = texture.width() as usize * 4;
            for (i, source) in bytes.chunks_exact(row).enumerate() {
                let start = i * pitch as usize;
                data.slice(start..start + row).copy_from_slice(source);
            }
        }
        let mut encoder = self.device.create_command_encoder(&Default::default());
        encoder.copy_buffer_to_texture(
            wgpu::TexelCopyBufferInfo {
                buffer,
                layout: wgpu::TexelCopyBufferLayout {
                    offset,
                    bytes_per_row: Some(pitch),
                    rows_per_image: None,
                },
            },
            texture.as_image_copy(),
            texture.size(),
        );
        let serial = self.submit(encoder)?;
        let stats = &mut self.uploads.counters;
        stats.staged_bytes += size;
        if let Some(range) = reservation {
            if !self.uploads.allocator.commit(range, serial) {
                return Err(error("upload ring", "invalid submission order"));
            }
            stats.ring_uploads += 1;
            stats.wraps += u64::from(range.wrapped);
            stats.peak_pending_bytes = stats.peak_pending_bytes.max(self.uploads.allocator.used());
        } else {
            stats.dedicated_allocations += 1;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn capacity_validation_rejects_bad_limits_before_allocation() {
        for capacity in [0, 128, 300, 8192] {
            assert!(validate_capacity(capacity, 4096, 256).is_err());
        }
        assert!(validate_capacity(256, 4096, 512).is_err());
        assert!(validate_capacity(1024, 4096, 3).is_err());
        assert!(validate_capacity(1024, 4096, 256).is_ok());
    }
}
