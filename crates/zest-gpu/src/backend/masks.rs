//! The table starts with one clip head per instance, followed by mask links.
//! Multi-stop gradients append their stops after the links during batching.
//! The ordinary pipeline has no storage bindings or table lookups.
use super::*;
use std::collections::HashMap;

pub(super) fn limit(limits: &wgpu::Limits) -> u64 {
    limits
        .max_buffer_size
        .min(limits.max_storage_buffer_binding_size)
        & !3
}

pub(super) fn encode(
    count: usize,
    spans: &[RoundedClipSpan],
    scale: ScaleFactor,
    max_bytes: u64,
) -> Result<Vec<u8>, RenderError> {
    let max_words = (max_bytes / 4).min(u64::from(u32::MAX)) as usize;
    let too_large = || error("rounded clips", "mask table exceeds storage buffer limit");
    if count > max_words {
        return Err(too_large());
    }
    let mut words: Vec<[u8; 4]> = Vec::new();
    words
        .try_reserve_exact(count)
        .map_err(|e| error("mask allocation", e))?;
    words.resize(count, [0; 4]);
    let mut links = HashMap::new();
    // The painter closes nested ranges inside-out. Reversing them lets each
    // new link inherit its enclosing head without a per-instance stack.
    for span in spans.iter().rev() {
        let b = span.clip.bounds;
        let half_w = b.size.width * 0.5;
        let half_h = b.size.height * 0.5;
        let transform = span.clip.transform;
        let center = transform.map(zest_core::geometry::Point::new(
            b.origin.x + half_w,
            b.origin.y + half_h,
        ));
        let [a, b, c, d, _, _] = transform
            .inverse()
            .ok_or_else(|| error("rounded clips", "invalid mask transform"))?
            .coefficients();
        let fields = [
            center.x * scale.get(),
            center.y * scale.get(),
            half_w * scale.get(),
            half_h * scale.get(),
            span.clip.effective_radius() * scale.get(),
            a,
            b,
            c,
            d,
        ]
        .map(|n| n as f32);
        if !fields.iter().all(|n| n.is_finite()) {
            return Err(error("rounded clips", "mask geometry exceeds f32 range"));
        }
        let parent = u32::from_ne_bytes(words[span.range.start]);
        // Inverting an axis-aligned transform can introduce negative zeros.
        // Equivalent masks must produce the same binary deduplication key.
        let [x, y, w, h, r, a, b, c, d] =
            fields.map(|value| if value == 0. { 0 } else { value.to_bits() });
        let key = [parent, x, y, w, h, r, a, b, c, d];
        let head = if let Some(&head) = links.get(&key) {
            head
        } else {
            if max_words - words.len() < key.len() {
                return Err(too_large());
            }
            let head = words.len() as u32;
            words
                .try_reserve(key.len())
                .map_err(|e| error("mask allocation", e))?;
            words.extend(key.map(u32::to_ne_bytes));
            links.insert(key, head);
            head
        };
        words[span.range.clone()].fill(head.to_ne_bytes());
    }
    Ok(words.into_flattened())
}

pub(super) struct Pipeline {
    pub pipeline: wgpu::RenderPipeline,
    pub(super) layout: wgpu::BindGroupLayout,
}

pub(super) struct Slot {
    buffer: wgpu::Buffer,
    group: wgpu::BindGroup,
}

impl Pipeline {
    pub(super) fn new(gpu: &NativeRenderer) -> Self {
        let layout = gpu
            .device
            .create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
                label: Some("Zest clip and gradient layout"),
                entries: &[wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Storage { read_only: true },
                        has_dynamic_offset: false,
                        min_binding_size: wgpu::BufferSize::new(4),
                    },
                    count: None,
                }],
            });
        let pipeline = pipeline::create(
            &gpu.device,
            gpu.format,
            gpu.samples,
            &gpu.image_layout,
            Some(&layout),
            false,
        );
        Self { pipeline, layout }
    }

    pub(super) fn bind(&self, device: &wgpu::Device, buffer: &wgpu::Buffer) -> wgpu::BindGroup {
        device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("Zest clips and gradients"),
            layout: &self.layout,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: buffer.as_entire_binding(),
            }],
        })
    }

    pub(super) fn write(
        &self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        slot: &mut Option<Slot>,
        bytes: &[u8],
    ) -> wgpu::BindGroup {
        let size = bytes.len() as u64;
        if slot.as_ref().is_none_or(|s| s.buffer.size() < size) {
            let buffer = device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("Zest frame clips and gradients"),
                size: size.next_power_of_two().min(limit(&device.limits())),
                usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            });
            let group = self.bind(device, &buffer);
            *slot = Some(Slot { buffer, group });
        }
        let slot = slot.as_ref().unwrap();
        queue.write_buffer(&slot.buffer, 0, bytes);
        slot.group.clone()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use zest_core::geometry::Rect;
    use zest_paint::RoundedClip;

    #[test]
    fn repeated_siblings_share_links_but_keep_different_parents() {
        let shape = |radius| RoundedClip::new(Rect::from_xywh(2., 4., 40., 20.), radius);
        let a = shape(100.);
        let b = shape(2.);
        let spans = [
            RoundedClipSpan {
                clip: b,
                range: 1..2,
            },
            RoundedClipSpan {
                clip: b,
                range: 2..4,
            },
            RoundedClipSpan {
                clip: a,
                range: 0..4,
            },
            RoundedClipSpan {
                clip: b,
                range: 5..6,
            },
        ];
        let scale = ScaleFactor::new(1.5).unwrap();
        let size = 4 * (6 + 3 * 10);
        let packed = encode(6, &spans, scale, size).unwrap();
        assert_eq!(packed.len() as u64, size);
        let words: Vec<_> = packed
            .as_chunks::<4>()
            .0
            .iter()
            .map(|b| u32::from_ne_bytes(*b))
            .collect();
        assert_eq!(&words[..6], &[16, 26, 26, 26, 0, 6]);
        assert_eq!(words[26], 16);
        assert_eq!(words[16], 0);
        assert_eq!(words[6], 0);
        assert_eq!(
            &words[17..26],
            &[33., 21., 30., 15., 15., 1., 0., 0., 1.].map(f32::to_bits)
        );
        for limit in [0, 23, size - 1] {
            assert!(encode(6, &spans, scale, limit).is_err());
        }
        assert!(encode(6, &spans, ScaleFactor::new(f64::MAX).unwrap(), size).is_err());
    }
}
