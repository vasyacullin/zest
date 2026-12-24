use super::*;

pub(super) fn supports_format(format: wgpu::TextureFormat) -> bool {
    use wgpu::TextureFormat::{Bgra8Unorm, Rgba8Unorm, Rgba16Float};
    matches!(format, RGBA | BGRA | Rgba8Unorm | Bgra8Unorm | Rgba16Float)
}

pub(super) fn image_layout(device: &wgpu::Device) -> wgpu::BindGroupLayout {
    let entry = |binding, ty| wgpu::BindGroupLayoutEntry {
        binding,
        visibility: wgpu::ShaderStages::FRAGMENT,
        ty,
        count: None,
    };
    device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
        label: Some("Zest image layout"),
        entries: &[
            entry(
                0,
                wgpu::BindingType::Texture {
                    sample_type: wgpu::TextureSampleType::Float { filterable: true },
                    view_dimension: wgpu::TextureViewDimension::D2,
                    multisampled: false,
                },
            ),
            entry(
                1,
                wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
            ),
        ],
    })
}

pub(super) fn create(
    device: &wgpu::Device,
    format: wgpu::TextureFormat,
    samples: u32,
    images: &wgpu::BindGroupLayout,
    masks: Option<&wgpu::BindGroupLayout>,
    cropped: bool,
) -> wgpu::RenderPipeline {
    let groups = [Some(images), masks];
    let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
        label: Some("Zest UI layout"),
        bind_group_layouts: &groups[..1 + usize::from(masks.is_some())],
        immediate_size: 0,
    });
    let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
        label: Some("Zest quad.wesl"),
        source: wgpu::ShaderSource::Wgsl(SHADER.into()),
    });
    let buffers = [
        Some(wgpu::VertexBufferLayout {
            array_stride: INSTANCE_BYTES as u64,
            step_mode: wgpu::VertexStepMode::Instance,
            attributes: &wgpu::vertex_attr_array![
                0 => Float32x4, 1 => Float32x4, 2 => Float32x4, 3 => Float32x4, 4 => Float32x4, 5 => Float32x2
            ],
        }),
        Some(wgpu::VertexBufferLayout {
            array_stride: 0,
            step_mode: wgpu::VertexStepMode::Vertex,
            attributes: &wgpu::vertex_attr_array![6 => Float32x4, 7 => Float32x4],
        }),
    ];
    device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: Some("Zest instanced shapes and images"),
        layout: Some(&layout),
        vertex: wgpu::VertexState {
            module: &module,
            entry_point: Some(if cropped { "vs_layer" } else { "vs_main" }),
            compilation_options: Default::default(),
            buffers: &buffers[..1 + usize::from(cropped)],
        },
        fragment: Some(wgpu::FragmentState {
            module: &module,
            entry_point: Some(if masks.is_some() {
                "fs_clipped"
            } else {
                "fs_main"
            }),
            compilation_options: Default::default(),
            targets: &[Some(wgpu::ColorTargetState {
                format,
                blend: Some(wgpu::BlendState::PREMULTIPLIED_ALPHA_BLENDING),
                write_mask: wgpu::ColorWrites::ALL,
            })],
        }),
        primitive: Default::default(),
        depth_stencil: None,
        multisample: wgpu::MultisampleState {
            count: samples,
            ..Default::default()
        },
        multiview_mask: None,
        cache: None,
    })
}

impl NativeRenderer {
    /// The previous pass resolves its color before the next one starts, so
    /// one transient attachment suffices for both frame slots.
    pub(super) fn ensure_attachment(&mut self, size: wgpu::Extent3d) -> Result<(), RenderError> {
        if self.samples == 1
            || self
                .multisampled
                .as_ref()
                .is_some_and(|v| v.texture().size() == size)
        {
            return Ok(());
        }
        let texture = self.device.create_texture(&wgpu::TextureDescriptor {
            label: Some("Zest MSAA"),
            size,
            mip_level_count: 1,
            sample_count: self.samples,
            dimension: wgpu::TextureDimension::D2,
            format: self.format,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            view_formats: &[],
        });
        self.check()?;
        self.multisampled = Some(texture.create_view(&Default::default()));
        self.check()
    }

    pub(crate) fn capture(
        &mut self,
        primitives: impl ExactSizeIterator<Item = Primitive>,
        list: &DisplayList,
        scale: ScaleFactor,
        width: u32,
        height: u32,
    ) -> Result<Capture, RenderError> {
        if !matches!(self.format, RGBA | BGRA) {
            return Err(error(
                "capture",
                "RGBA8 or BGRA8 sRGB is required for built-in readback",
            ));
        }
        self.validate_extent(width, height)?;
        let batch = self.prepare(primitives, list, scale, width, height)?;
        let row = width * 4;
        let pitch = row.next_multiple_of(wgpu::COPY_BYTES_PER_ROW_ALIGNMENT);
        let size = u64::from(pitch) * u64::from(height);
        if size > self.device.limits().max_buffer_size {
            return Err(error(
                "capture",
                "padded readback exceeds the device buffer limit",
            ));
        }
        let target = self.device.create_texture(&wgpu::TextureDescriptor {
            label: Some("Zest offscreen"),
            size: wgpu::Extent3d {
                width,
                height,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: self.format,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
            view_formats: &[],
        });
        let buffer = self.device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("Zest capture"),
            size,
            usage: wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        self.check()?;
        let view = target.create_view(&Default::default());
        let (mut encoder, stats) = self.encode(&view, batch)?;
        encoder.copy_texture_to_buffer(
            target.as_image_copy(),
            wgpu::TexelCopyBufferInfo {
                buffer: &buffer,
                layout: wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(pitch),
                    rows_per_image: None,
                },
            },
            target.size(),
        );
        self.submit(encoder)?;
        let (tx, rx) = std::sync::mpsc::channel();
        let slice = buffer.slice(..);
        slice.map_async(wgpu::MapMode::Read, move |result| {
            let _ = tx.send(result);
        });
        self.wait_idle()?;
        rx.recv()
            .map_err(|e| error("readback callback", e))?
            .map_err(|e| error("readback map", e))?;
        let mut rgba8 = Vec::with_capacity(row as usize * height as usize);
        {
            let mapped = slice
                .get_mapped_range()
                .map_err(|e| error("readback range", e))?;
            for line in mapped.chunks_exact(pitch as usize) {
                rgba8.extend_from_slice(&line[..row as usize]);
            }
        }
        buffer.unmap();
        if self.format == BGRA {
            for px in rgba8.as_chunks_mut::<4>().0.iter_mut() {
                px.swap(0, 2);
            }
        }
        self.stats = stats;
        Ok(Capture {
            width,
            height,
            rgba8,
        })
    }
}
