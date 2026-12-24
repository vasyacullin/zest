use super::*;
use std::collections::HashMap;
use zest_core::geometry::ScaleFactor;
pub use zest_gpu::RenderError;
use zest_gpu::Renderer;
use zest_paint::{
    DisplayList, Image, ImageId, Line, PaintError, Painter, RoundedRect, SrgbGradient, Triangle,
    path::PathMesh,
};

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Hash)]
pub struct TextureId(u64);
impl From<u64> for TextureId {
    fn from(v: u64) -> Self {
        Self(v)
    }
}
impl TextureId {
    pub fn id(self) -> u64 {
        self.0
    }
}

pub(crate) enum Paint {
    Rect(RoundedRect),
    Line(Line),
    Triangle(Triangle),
    Gradient(SrgbGradient),
    Path(PathMesh, Color),
    Image {
        bounds: Bounds,
        uv: Rect<zest_paint::Uv>,
        id: TextureId,
        nearest: bool,
        tint: Color,
    },
}
struct External {
    smooth: ImageId,
    pixel: ImageId,
    premultiplied: bool,
}
pub struct DrawData {
    pub(crate) layers: Vec<Vec<(Bounds, Paint)>>,
    pub(crate) atlas: Atlas,
    pub(crate) display: V,
    pub(crate) scale: f32,
}
impl Default for DrawData {
    fn default() -> Self {
        Self {
            layers: vec![vec![], vec![], vec![], vec![]],
            atlas: Atlas::default(),
            display: [0.; 2],
            scale: 1.,
        }
    }
}
pub struct WgpuRenderer {
    gpu: Renderer,
    atlas: wgpu::Texture,
    textures: HashMap<TextureId, External>,
    serial: u64,
    retired: super::texture_registration::RetiredTextures,
}
impl WgpuRenderer {
    pub fn new(
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        format: wgpu::TextureFormat,
    ) -> Result<Self, RenderError> {
        let mut gpu = Renderer::from_device(device, queue, format)?;
        let atlas = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("ZEST"),
            size: wgpu::Extent3d {
                width: SIDE,
                height: SIDE,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba8Unorm,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
        });
        let id = gpu.register_texture(&atlas)?;
        let font = External {
            smooth: id,
            pixel: id,
            premultiplied: false,
        };
        Ok(Self {
            gpu,
            atlas,
            textures: HashMap::from([(TextureId(0), font)]),
            serial: 0,
            retired: Default::default(),
        })
    }
    pub fn register(
        &mut self,
        texture: &wgpu::Texture,
        premultiplied: bool,
    ) -> Result<TextureId, RenderError> {
        let pixel = self.gpu.register_texture(texture)?;
        let smooth = match self
            .gpu
            .register_filtered(texture, wgpu::FilterMode::Linear)
        {
            Ok(id) => id,
            Err(err) => {
                self.gpu.remove_image(pixel)?;
                return Err(err);
            }
        };
        self.serial += 1;
        let id = TextureId(self.serial);
        self.textures.insert(
            id,
            External {
                smooth,
                pixel,
                premultiplied,
            },
        );
        Ok(id)
    }
    /// Возвращает привязку, которая освобождается при удалении владельца.
    pub fn register_owned(
        &mut self,
        texture: &wgpu::Texture,
        premultiplied: bool,
    ) -> Result<TextureRegistration, RenderError> {
        let id = self.register(texture, premultiplied)?;
        Ok(TextureRegistration::new(id, &self.retired))
    }

    pub fn owns_texture(&self, registration: &TextureRegistration) -> bool {
        registration.belongs_to(&self.retired) && self.textures.contains_key(&registration.id())
    }

    /// Освобождает обе привязки до сборки следующего пакета команд.
    pub fn collect_retired_textures(&mut self) {
        let ids = std::mem::take(&mut *self.retired.lock().unwrap_or_else(|e| e.into_inner()));
        for id in ids {
            self.unregister_texture(id);
        }
    }

    pub fn unregister_texture(&mut self, id: TextureId) {
        if id.0 != 0
            && let Some(t) = self.textures.remove(&id)
        {
            for key in [t.smooth, t.pixel] {
                if let Err(err) = self.gpu.remove_image(key) {
                    log::warn!("Ошибка освобождения текстуры ZEST: {err}");
                }
            }
        }
    }
    fn upload(&self, atlas: &mut Atlas) {
        let Some((top, bottom)) = atlas.dirty.take() else {
            return;
        };
        let width = SIDE;
        let bytes: Vec<u8> = atlas.pixels[(top * width) as usize..(bottom * width) as usize]
            .iter()
            .flat_map(|&a| [255, 255, 255, a])
            .collect();
        self.gpu.queue().write_texture(
            wgpu::TexelCopyTextureInfo {
                texture: &self.atlas,
                mip_level: 0,
                origin: wgpu::Origin3d { x: 0, y: top, z: 0 },
                aspect: wgpu::TextureAspect::All,
            },
            &bytes,
            wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(width * 4),
                rows_per_image: None,
            },
            wgpu::Extent3d {
                width,
                height: bottom - top,
                depth_or_array_layers: 1,
            },
        );
    }
    fn emit(&self, p: &mut Painter<'_>, cmd: &Paint) -> Result<(), PaintError> {
        match cmd {
            Paint::Rect(r) => p.rounded_rect(*r),
            Paint::Line(line) => p.line(*line),
            Paint::Triangle(t) => p.triangle(*t),
            Paint::Gradient(g) => p.srgb_gradient(*g),
            Paint::Path(mesh, c) => p.mesh(
                mesh,
                zest_core::geometry::CanvasTransform::new([1., 0., 0., 1., 0., 0.]),
                *c,
            ),
            Paint::Image {
                bounds,
                uv,
                id,
                nearest,
                tint,
            } => {
                let Some(ext) = self.textures.get(id) else {
                    return Ok(());
                };
                let mut image = Image::new(if *nearest { ext.pixel } else { ext.smooth }, *bounds);
                image.uv = *uv;
                image.tint = *tint;
                image.premultiplied = ext.premultiplied;
                p.image(image)
            }
        }
    }
    pub fn render_draw_data(
        &mut self,
        data: &mut DrawData,
        pass: &mut wgpu::RenderPass<'_>,
    ) -> Result<(), Box<dyn std::error::Error>> {
        self.collect_retired_textures();
        let [w, h] = data.display.map(|v| (v * data.scale).round() as u32);
        if w == 0 || h == 0 {
            return Ok(());
        }
        self.upload(&mut data.atlas);
        let list = DisplayList::build(|p| {
            for (clip, cmd) in data.layers.iter().flatten() {
                if let Err(e) = p.with_clip(*clip, |p| self.emit(p, cmd)) {
                    log::debug!("Пропуск некорректной фигуры ZEST: {e}");
                }
            }
            Ok(())
        })?;
        if !list.is_empty() {
            let bundle = self
                .gpu
                .bundle_list(&list, ScaleFactor::new(data.scale.into())?, w, h)?;
            pass.execute_bundles([&bundle]);
        }
        Ok(())
    }
}
