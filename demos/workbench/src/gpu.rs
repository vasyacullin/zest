//! A custom wgpu pass drawn into a Zest texture. The GPU sees one target per
//! viewport size. Unchanged parameters reuse the previous pass and pixels.
use crate::{Result, model::Recipe};
use zest::{
    desktop::FrameRenderer,
    gpu::{Renderer, RendererId, wgpu},
    paint::ImageId,
    prelude::*,
};

const SOURCE: &str = include_str!(concat!(env!("OUT_DIR"), "/preview.wgsl"));
const FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8UnormSrgb;
const PARAM_BYTES: u64 = 12 * 4;

#[derive(Default)]
pub struct Preview {
    gpu: Option<Pipeline>,
    pub draws: usize,
}

struct Target {
    id: ImageId,
    view: wgpu::TextureView,
    size: (u32, u32),
}

struct Pipeline {
    owner: RendererId,
    device: wgpu::Device,
    pipeline: wgpu::RenderPipeline,
    uniform: wgpu::Buffer,
    params: wgpu::BindGroup,
    target: Option<Target>,
    last: Option<[f32; 12]>,
}

impl Pipeline {
    fn new(renderer: &Renderer) -> Self {
        let device = renderer.device();
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("Material preview.wesl"),
            source: wgpu::ShaderSource::Wgsl(SOURCE.into()),
        });
        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("Material viewport"),
            layout: None,
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: Some("vs_main"),
                buffers: &[],
                compilation_options: Default::default(),
            },
            fragment: Some(wgpu::FragmentState {
                module: &shader,
                entry_point: Some("fs_main"),
                compilation_options: Default::default(),
                targets: &[Some(wgpu::ColorTargetState {
                    format: FORMAT,
                    blend: None,
                    write_mask: wgpu::ColorWrites::ALL,
                })],
            }),
            primitive: Default::default(),
            depth_stencil: None,
            multisample: Default::default(),
            multiview_mask: None,
            cache: None,
        });
        let uniform = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("Surface settings"),
            size: PARAM_BYTES,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let params = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("Material settings"),
            layout: &pipeline.get_bind_group_layout(0),
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: uniform.as_entire_binding(),
            }],
        });
        Self {
            owner: renderer.id(),
            device: device.clone(),
            pipeline,
            uniform,
            params,
            target: None,
            last: None,
        }
    }

    fn resize(&mut self, renderer: &mut FrameRenderer, size: (u32, u32)) -> Result {
        if self.target.as_ref().is_some_and(|t| t.size == size) {
            return Ok(());
        }
        let texture = self.device.create_texture(&wgpu::TextureDescriptor {
            label: Some("Material preview"),
            size: wgpu::Extent3d {
                width: size.0,
                height: size.1,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: FORMAT,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::RENDER_ATTACHMENT,
            view_formats: &[],
        });
        let id = renderer.register_texture(&texture)?;
        let view = texture.create_view(&Default::default());
        if let Some(old) = self.target.replace(Target { id, view, size }) {
            renderer.remove_image(old.id)?;
        }
        self.last = None;
        Ok(())
    }
}

impl Preview {
    pub fn draw(
        &mut self,
        renderer: &mut FrameRenderer,
        room: Size<Logical>,
        scale: ScaleFactor,
        material: Recipe,
        angles: [f32; 2],
    ) -> Result<ImageId> {
        let device = renderer.renderer().device();
        if self
            .gpu
            .as_ref()
            .is_none_or(|gpu| gpu.owner != renderer.renderer().id())
        {
            self.gpu = Some(Pipeline::new(renderer.renderer()));
        }
        let gpu = self.gpu.as_mut().unwrap();
        let size = room.to_physical(scale);
        let cap = f64::from(device.limits().max_texture_dimension_2d.min(1920));
        let factor = (cap / size.width.max(size.height)).min(1.0);
        let w = (size.width * factor).round().max(1.0) as u32;
        let h = (size.height * factor).round().max(1.0) as u32;
        gpu.resize(renderer, (w, h))?;
        let target = gpu.target.as_ref().unwrap();
        let [r, g, b, _] = material.color().linear();
        let params = [
            r,
            g,
            b,
            material.roughness,
            material.bands,
            material.twist,
            material.finish as f32,
            material.exposure,
            w as f32,
            h as f32,
            angles[0],
            angles[1],
        ];
        if gpu.last == Some(params) {
            return Ok(target.id);
        }
        let queue = renderer.renderer().queue();
        let mut bytes = [0; PARAM_BYTES as usize];
        for (dst, value) in bytes.as_chunks_mut::<4>().0.iter_mut().zip(params) {
            dst.copy_from_slice(&value.to_le_bytes());
        }
        queue.write_buffer(&gpu.uniform, 0, &bytes);
        let mut encoder = gpu.device.create_command_encoder(&Default::default());
        {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("Shade material"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &target.view,
                    resolve_target: None,
                    depth_slice: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                ..Default::default()
            });
            pass.set_pipeline(&gpu.pipeline);
            pass.set_bind_group(0, Some(&gpu.params), &[]);
            pass.draw(0..3, 0..1);
        }
        queue.submit([encoder.finish()]);
        self.draws += 1;
        gpu.last = Some(params);
        Ok(target.id)
    }
}

#[test]
fn linked_material_shader_validates() {
    let module = naga::front::wgsl::parse_str(SOURCE)
        .unwrap_or_else(|e| panic!("{}", e.emit_to_string(SOURCE)));
    naga::valid::Validator::new(
        naga::valid::ValidationFlags::all(),
        naga::valid::Capabilities::empty(),
    )
    .validate(&module)
    .unwrap();
    assert_eq!(module.entry_points.len(), 2);
    assert!(module.types.iter().any(|(_, kind)| {
        matches!(kind.inner, naga::TypeInner::Struct { span, .. } if span == PARAM_BYTES as u32)
    }));
}
