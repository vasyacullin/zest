use super::*;
use std::collections::HashMap;
use zest_core::geometry::ScaleFactor;
use zest_gpu::Renderer;
pub use zest_gpu::{PreparedBundle, RenderError};
use zest_paint::{
    DisplayList, Image, ImageId, Line, Painter, RoundedRect, SrgbGradient, Triangle, path::PathMesh,
};

/// Локальный идентификатор текстуры в [WgpuRenderer]. Ноль зарезервирован для атласа шрифта.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Hash)]
pub struct TextureId(u64);
impl From<u64> for TextureId {
    fn from(v: u64) -> Self {
        Self(v)
    }
}
impl TextureId {
    /// Числовое значение в реестре исходного рендерера.
    pub fn id(self) -> u64 {
        self.0
    }
}

pub(crate) enum Paint {
    Layer(Layer, Vec<(Bounds, Paint)>),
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
/// Команды слоёв, атлас, логические размеры и масштаб завершённого кадра.
/// Используйте до следующего вызова [Context::frame].
pub struct DrawData {
    pub(crate) layers: Vec<Vec<(Bounds, Paint)>>,
    pub(crate) atlas: Atlas,
    pub(crate) display: V,
    pub(crate) scale: f32,
}

impl DrawData {
    fn paint_order(&self) -> impl Iterator<Item = &Vec<(Bounds, Paint)>> {
        // Slots 0..=3 are fixed public draw lists. Cascading popup windows
        // use additional slots between the first popup and the foreground.
        self.layers[..3]
            .iter()
            .chain(&self.layers[4..])
            .chain(&self.layers[3..4])
    }
}

struct FrameCommands {
    list: DisplayList,
    scale: ScaleFactor,
    width: u32,
    height: u32,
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
/// Рендерер встраиваемого интерфейса для устройства и очереди wgpu приложения.
pub struct WgpuRenderer {
    gpu: Renderer,
    atlas: wgpu::Texture,
    textures: HashMap<TextureId, External>,
    serial: u64,
    retired: super::texture_registration::RetiredTextures,
}
impl WgpuRenderer {
    /// Создаёт рендерер и регистрацию атласа для формата цветовой цели приложения.
    /// Передайте очередь того же устройства.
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
    /// Регистрирует текстуру для линейной и ближайшей фильтрации.
    /// Укажите `premultiplied`, если RGB уже умножен на альфа-канал.
    /// Для ручной регистрации вызовите [Self::unregister_texture] после использования.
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

    /// Принадлежит ли регистрация этому рендереру и доступна ли ещё её текстура.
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

    /// Снимает обе привязки текстуры. Неизвестные идентификаторы и атлас шрифта пропускаются.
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
    fn emit_all(
        textures: &HashMap<TextureId, External>,
        p: &mut Painter<'_>,
        commands: &[(Bounds, Paint)],
    ) -> Result<(), PaintError> {
        for (clip, cmd) in commands {
            if let Err(e) = p.with_clip(*clip, |p| Self::emit(textures, p, cmd)) {
                log::debug!("Пропуск некорректной фигуры ZEST: {e}");
            }
        }
        Ok(())
    }

    fn emit(
        textures: &HashMap<TextureId, External>,
        p: &mut Painter<'_>,
        cmd: &Paint,
    ) -> Result<(), PaintError> {
        match cmd {
            Paint::Layer(layer, children) => {
                p.with_layer(*layer, |p| Self::emit_all(textures, p, children))
            }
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
                let Some(ext) = textures.get(id) else {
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
    fn commands(
        &mut self,
        data: &mut DrawData,
    ) -> Result<Option<FrameCommands>, Box<dyn std::error::Error>> {
        self.collect_retired_textures();
        let [width, height] = data.display.map(|v| (v * data.scale).round() as u32);
        if width == 0 || height == 0 {
            return Ok(None);
        }
        self.upload(&mut data.atlas);
        let list = DisplayList::build(|p| {
            for commands in data.paint_order() {
                Self::emit_all(&self.textures, p, commands)?;
            }
            Ok(())
        })?;
        if list.is_empty() {
            return Ok(None);
        }
        Ok(Some(FrameCommands {
            list,
            width,
            height,
            scale: ScaleFactor::new(data.scale.into())?,
        }))
    }

    /// Записывает интерфейс с обновляемыми слоями. Для каждого кадра вызовите
    /// [PreparedBundle::encode] после подготовки исходных текстур и до начала
    /// основного прохода. Пустой кадр возвращает `None`.
    pub fn prepare_draw_data(
        &mut self,
        data: &mut DrawData,
    ) -> Result<Option<PreparedBundle>, Box<dyn std::error::Error>> {
        let Some(frame) = self.commands(data)? else {
            return Ok(None);
        };
        Ok(Some(self.gpu.prepare_bundle_list(
            &frame.list,
            frame.scale,
            frame.width,
            frame.height,
        )?))
    }

    /// Рисует в открытом проходе. Содержимое групп фиксируется до отправки
    /// этого прохода. Для динамических текстур в группах используйте
    /// [Self::prepare_draw_data] перед началом прохода.
    pub fn render_draw_data(
        &mut self,
        data: &mut DrawData,
        pass: &mut wgpu::RenderPass<'_>,
    ) -> Result<(), Box<dyn std::error::Error>> {
        if let Some(frame) = self.commands(data)? {
            let bundle =
                self.gpu
                    .bundle_list(&frame.list, frame.scale, frame.width, frame.height)?;
            pass.execute_bundles([&bundle]);
        }
        Ok(())
    }
}

#[cfg(test)]
mod layer_tests {
    use super::*;
    use zest_paint::Primitive;

    #[test]
    fn nested_effects_preserve_list_order_and_drop_aborted_groups() {
        let mut ctx = Context::create();
        ctx.io_mut().set_display_size([100., 80.]);
        let ui = ctx.frame();
        let back = ui.get_background_draw_list();
        let front = ui.get_foreground_draw_list();
        let square = |list: DrawListMut<'_>| {
            list.add_rect([0., 0.], [16., 16.], [1.; 4])
                .filled(true)
                .build();
        };
        let invalid = back.with_opacity(-0.01, || panic!());
        assert_eq!(invalid, Err::<(), _>(PaintError::InvalidLayer));
        let value = back
            .with_opacity(0., || {
                square(back);
                42
            })
            .unwrap();
        assert_eq!(value, 42);
        let panic = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let _ = back.with_opacity(0.5, || {
                square(back);
                panic!("aborted");
            });
        }));
        assert!(panic.is_err());
        back.with_opacity(0.5, || {
            square(back);
            square(front);
            back.with_layer(Layer::IDENTITY.contrast(0.4), || square(back))
                .unwrap();
        })
        .unwrap();
        let data = ctx.render();
        let list = DisplayList::build(|p| {
            for commands in data.paint_order() {
                WgpuRenderer::emit_all(&HashMap::new(), p, commands)?;
            }
            Ok(())
        })
        .unwrap();
        let commands = list.primitives().collect::<Vec<_>>();
        assert_eq!(commands.len(), 5);
        assert!(matches!(commands[0], Primitive::Layer { count: 3, .. }));
        assert!(matches!(commands[2], Primitive::Layer { count: 1, .. }));
        assert!(!matches!(commands[4], Primitive::Layer { .. }));
    }
}
