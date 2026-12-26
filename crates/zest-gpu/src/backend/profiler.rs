use std::sync::{
    Arc, Mutex,
    atomic::{AtomicUsize, Ordering},
};
use wgpu::{BufferUsages as Usage, Features, util::DeviceExt};

/// GPU timestamps in milliseconds. The upload interval covers the instance
/// buffer copy and transition into the first UI pass. The draw interval spans
/// every layer, backdrop prefix and MSAA resolve through the final output.
#[derive(Clone, Copy, Debug, Default)]
pub struct GpuTimings {
    /// Renderer submission number for this sample. Intermediate frames may be skipped.
    pub serial: u64,
    /// Instance upload interval in milliseconds when encoder timestamps are supported.
    pub upload_ms: Option<f64>,
    /// Elapsed GPU time in milliseconds from the first UI pass to the final output.
    pub draw_ms: f64,
}
#[derive(Default)]
pub(crate) struct Profiler {
    enabled: bool,
    pending: Arc<AtomicUsize>,
    latest: Arc<Mutex<Option<GpuTimings>>>,
}
impl Profiler {
    pub fn enable(&mut self, device: &wgpu::Device, enable: bool) -> bool {
        self.enabled = enable && device.features().contains(Features::TIMESTAMP_QUERY);
        self.enabled
    }
    pub fn latest(&self) -> Option<GpuTimings> {
        *self.latest.lock().unwrap()
    }
    pub fn begin(
        &self,
        device: &wgpu::Device,
        encoder: &mut wgpu::CommandEncoder,
        buffer: Option<&wgpu::Buffer>,
        data: &[u8],
    ) -> Option<Sample> {
        if !self.enabled || self.pending.load(Ordering::Relaxed) >= 3 {
            return None;
        }
        let copy = device
            .features()
            .contains(Features::TIMESTAMP_QUERY_INSIDE_ENCODERS);
        let queries = device.create_query_set(&wgpu::QuerySetDescriptor {
            label: Some("Zest frame timestamps"),
            ty: wgpu::QueryType::Timestamp,
            count: if copy { 3 } else { 2 },
        });
        if copy {
            encoder.write_timestamp(&queries, 0);
            if let Some(dest) = buffer
                && !data.is_empty()
            {
                let staging = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
                    label: Some("Zest measured instances"),
                    contents: data,
                    usage: Usage::COPY_SRC,
                });
                encoder.copy_buffer_to_buffer(&staging, 0, dest, 0, data.len() as u64);
            }
        }
        Some(Sample { queries, copy })
    }
    pub fn finish(
        &self,
        sample: Sample,
        encoder: &mut wgpu::CommandEncoder,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        serial: u64,
    ) {
        let count = if sample.copy { 3 } else { 2 };
        let size = u64::from(count) * 8;
        let buffer = |usage| {
            device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("Zest timestamp results"),
                size,
                usage,
                mapped_at_creation: false,
            })
        };
        let resolved = buffer(Usage::QUERY_RESOLVE | Usage::COPY_SRC);
        let read = buffer(Usage::COPY_DST | Usage::MAP_READ);
        encoder.resolve_query_set(&sample.queries, 0..count, &resolved, 0);
        encoder.copy_buffer_to_buffer(&resolved, 0, &read, 0, size);
        let pending = self.pending.clone();
        pending.fetch_add(1, Ordering::Relaxed);
        let latest = self.latest.clone();
        let ms = f64::from(queue.get_timestamp_period()) / 1e6;
        let mapped = read.clone();
        encoder.map_buffer_on_submit(&read, wgpu::MapMode::Read, .., move |result| {
            pending.fetch_sub(1, Ordering::Relaxed);
            if result.is_ok()
                && let Ok(bytes) = mapped.slice(..).get_mapped_range()
            {
                let ticks =
                    |i: usize| u64::from_le_bytes(bytes[i * 8..i * 8 + 8].try_into().unwrap());
                let dt = |i| ticks(i + 1).saturating_sub(ticks(i)) as f64 * ms;
                let mut last = latest.lock().unwrap();
                if last.is_none_or(|t| t.serial < serial) {
                    *last = Some(GpuTimings {
                        serial,
                        upload_ms: sample.copy.then(|| dt(0)),
                        draw_ms: dt(usize::from(sample.copy)),
                    });
                }
            }
        });
    }
}
pub(crate) struct Sample {
    queries: wgpu::QuerySet,
    pub copy: bool,
}
impl Sample {
    pub fn writes(&self, first: bool, last: bool) -> wgpu::RenderPassTimestampWrites<'_> {
        debug_assert!(first || last);
        let start = u32::from(self.copy);
        wgpu::RenderPassTimestampWrites {
            query_set: &self.queries,
            beginning_of_pass_write_index: first.then_some(start),
            end_of_pass_write_index: last.then_some(start + 1),
        }
    }
}
