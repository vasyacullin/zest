use crate::*;
use wgpu::util::DeviceExt;
use zest_widgets::Image;

const WRAPPER: &str = r#"
@group(0) @binding(0) var<uniform> zest_params: vec4<f32>;
struct ZestVertex {
 @builtin(position) position:vec4<f32>,
 @location(0) uv:vec2<f32>,
}
@vertex fn zest_vertex(@builtin(vertex_index) i:u32)->ZestVertex{
 let u=f32((i<<1u)&2u);
 let v=f32(i&2u);
 return ZestVertex(vec4(u*2.0-1.0,1.0-v*2.0,0.,1.),vec2(u,v));
}
@fragment fn zest_fragment(in_vertex:ZestVertex)->@location(0) vec4<f32>{
 return material(in_vertex.uv,zest_params);
}
"#;

/// A reusable, device-local shader texture. The WESL source defines
/// `fn material(uv:vec2<f32>, params:vec4<f32>)->vec4<f32>` in linear RGBA.
/// Use one instance per independently parameterized control. Release the
/// registered texture with [Self::remove] when retiring the component.
pub struct Material {
    owner: RendererId,
    id: ImageId,
    width: u32,
    height: u32,
    view: wgpu::TextureView,
    params: wgpu::Buffer,
    group: wgpu::BindGroup,
    pipeline: wgpu::RenderPipeline,
}
fn compile(source: &str) -> Result<String, RenderError> {
    let mut modules = wesl::VirtualResolver::new();
    let root = "package::user_material".parse().unwrap();
    modules.add_module(root, format!("{source}\n{WRAPPER}").into());
    let wgsl = wesl::Wesl::new(".")
        .set_custom_resolver(modules)
        .compile(&"package::user_material".parse().unwrap())
        .map_err(|e| error("WESL", e))?
        .to_string();
    let shader = naga::front::wgsl::parse_str(&wgsl)
        .map_err(|e| error("shader", e.emit_to_string(&wgsl)))?;
    naga::valid::Validator::new(
        naga::valid::ValidationFlags::all(),
        naga::valid::Capabilities::empty(),
    )
    .validate(&shader)
    .map_err(|e| error("material", e))?;
    if shader.entry_points.len() != 2
        || shader
            .global_variables
            .iter()
            .any(|(_, v)| v.binding.is_some() && v.name.as_deref() != Some("zest_params"))
    {
        return Err(error(
            "material",
            "custom entry points and bindings are not supported",
        ));
    }
    Ok(wgsl)
}
impl Material {
    /// Compile the material and register a linearly sampled sRGB texture.
    /// Pass nonzero pixel dimensions within the device's 2D texture limit.
    /// The source supplies `material` and leaves entry points and bindings to Zest.
    pub fn new(
        renderer: &mut FrameRenderer,
        source: &str,
        width: u32,
        height: u32,
    ) -> Result<Self, RenderError> {
        let device = renderer.renderer().device();
        if width.min(height) == 0 || width.max(height) > device.limits().max_texture_dimension_2d {
            return Err(error("shader", "invalid texture dimensions"));
        }
        let wgsl = compile(source)?;
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("Zest material"),
            source: wgpu::ShaderSource::Wgsl(wgsl.into()),
        });
        let params = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("Zest material parameters"),
            contents: &[0; 16],
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
        });
        let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: None,
            entries: &[wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::FRAGMENT,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Uniform,
                    has_dynamic_offset: false,
                    min_binding_size: wgpu::BufferSize::new(16),
                },
                count: None,
            }],
        });
        let group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: None,
            layout: &layout,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: params.as_entire_binding(),
            }],
        });
        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: None,
            bind_group_layouts: &[Some(&layout)],
            immediate_size: 0,
        });
        let format = wgpu::TextureFormat::Rgba8UnormSrgb;
        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("Zest material"),
            layout: Some(&pipeline_layout),
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: Some("zest_vertex"),
                buffers: &[],
                compilation_options: Default::default(),
            },
            fragment: Some(wgpu::FragmentState {
                module: &shader,
                entry_point: Some("zest_fragment"),
                compilation_options: Default::default(),
                targets: &[Some(format.into())],
            }),
            primitive: Default::default(),
            depth_stencil: None,
            multisample: Default::default(),
            multiview_mask: None,
            cache: None,
        });
        let texture = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("Zest material texture"),
            size: wgpu::Extent3d {
                width,
                height,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::RENDER_ATTACHMENT,
            view_formats: &[],
        });
        let view = texture.create_view(&Default::default());
        let id = renderer.register_filtered(&texture, wgpu::FilterMode::Linear)?;
        Ok(Self {
            owner: renderer.renderer().id(),
            id,
            width,
            height,
            view,
            params,
            group,
            pipeline,
        })
    }
    /// Submit a draw with four uniform values to the original renderer.
    /// Each returned image references the same texture and reflects later draws.
    pub fn render(
        &self,
        renderer: &FrameRenderer,
        values: [f32; 4],
    ) -> Result<Image<'static>, RenderError> {
        let gpu = renderer.renderer();
        if self.owner != gpu.id() {
            return Err(error("material", "wrong renderer"));
        }
        gpu.queue()
            .write_buffer(&self.params, 0, values.map(f32::to_ne_bytes).as_flattened());
        let mut encoder = gpu.device().create_command_encoder(&Default::default());
        {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("Zest material pass"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &self.view,
                    resolve_target: None,
                    depth_slice: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                ..Default::default()
            });
            pass.set_pipeline(&self.pipeline);
            pass.set_bind_group(0, &self.group, &[]);
            pass.draw(0..3, 0..1);
        }
        gpu.queue().submit([encoder.finish()]);
        Ok(Image::from_texture(self.id, self.width, self.height))
    }
    /// Consume the material and remove its texture from the creating renderer.
    /// A stale or foreign handle returns `Ok(false)`.
    pub fn remove(self, renderer: &mut FrameRenderer) -> Result<bool, RenderError> {
        renderer.remove_image(self.id)
    }
}
