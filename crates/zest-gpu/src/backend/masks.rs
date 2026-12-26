//! GPU storage and pipeline for per-instance clip and gradient tables.
use super::*;

pub(super) fn limit(limits: &wgpu::Limits) -> u64 {
    limits
        .max_buffer_size
        .min(limits.max_storage_buffer_binding_size)
        & !3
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
        slot.take_if(|s| s.buffer.size() < size);
        let slot = slot.get_or_insert_with(|| {
            let buffer = device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("Zest frame clips and gradients"),
                size: size.next_power_of_two().min(limit(&device.limits())),
                usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            });
            let group = self.bind(device, &buffer);
            Slot { buffer, group }
        });
        queue.write_buffer(&slot.buffer, 0, bytes);
        slot.group.clone()
    }
}
