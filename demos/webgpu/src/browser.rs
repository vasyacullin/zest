use super::*;
use std::time::Duration;
use wasm_bindgen::prelude::*;
use web_sys::HtmlCanvasElement;
use zest_gpu::{FrameRenderer, Renderer, wgpu};

fn js(e: impl ToString) -> JsValue {
    JsValue::from_str(&e.to_string())
}

#[wasm_bindgen(getter_with_clone)]
pub struct NativeField {
    pub text: String,
    pub name: String,
    pub start: usize,
    pub end: usize,
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}

#[wasm_bindgen]
pub struct Browser {
    ctx: Context,
    studio: Studio,
    renderer: FrameRenderer,
    surface: wgpu::Surface<'static>,
    config: wgpu::SurfaceConfiguration,
    clipboard: Option<String>,
    cursor: Cursor,
}

#[wasm_bindgen]
impl Browser {
    pub async fn open(canvas: HtmlCanvasElement) -> Result<Browser, JsValue> {
        let instance = wgpu::Instance::new(wgpu::InstanceDescriptor {
            backends: wgpu::Backends::BROWSER_WEBGPU,
            ..wgpu::InstanceDescriptor::new_without_display_handle()
        });
        let surface = instance
            .create_surface(wgpu::SurfaceTarget::Canvas(canvas.clone()))
            .map_err(js)?;
        let adapter = instance
            .request_adapter(&wgpu::RequestAdapterOptions {
                compatible_surface: Some(&surface),
                ..Default::default()
            })
            .await
            .map_err(js)?;
        let (device, queue) = adapter
            .request_device(&wgpu::DeviceDescriptor::default())
            .await
            .map_err(js)?;
        let mut config = surface
            .get_default_config(&adapter, canvas.width().max(1), canvas.height().max(1))
            .ok_or_else(|| js("No WebGPU surface format"))?;
        let format = config.format.add_srgb_suffix();
        if config.format != format {
            config.view_formats = vec![format];
        }
        surface.configure(&device, &config);
        let renderer =
            FrameRenderer::new(Renderer::from_device(&device, &queue, format).map_err(js)?);
        Ok(Browser {
            ctx: context(),
            studio: Studio::default(),
            surface,
            config,
            renderer,
            clipboard: None,
            cursor: Cursor::Default,
        })
    }
    /// Apply browser system colors without resetting the user's document.
    pub fn system_theme(&mut self, dark: bool, colors: &[u32]) -> Result<(), JsValue> {
        let [canvas, text, field, accent, on_accent] = colors else {
            return Err(js("Missing browser system colors"));
        };
        let mut theme = if dark { Theme::dark() } else { Theme::light() };
        let p = &mut theme.colors;
        p.background = Color::rgb(*canvas);
        p.text = Color::rgb(*text);
        p.surface = Color::rgb(*field);
        p.accent = Color::rgb(*accent);
        p.on_accent = Color::rgb(*on_accent);
        p.focus = p.accent;
        p.muted = p.text.mix(p.background, 0.32);
        p.raised = p.background.mix(p.text, 0.08);
        p.control = p.surface.mix(p.text, 0.58);
        p.border = p.surface.mix(p.text, 0.28);
        p.selection = p.surface.mix(p.accent, 0.2);
        self.ctx.theme = theme;
        Ok(())
    }
    pub fn pointer(&mut self, kind: &str, x: f64, y: f64) {
        let pt = Point::new(x, y);
        self.ctx.handle_event(match kind {
            "pointerdown" => Event::press(pt),
            "pointerup" => Event::Release(pt),
            "pointerleave" => Event::Leave,
            "pointercancel" => Event::Cancel,
            _ => Event::Move(pt),
        });
    }
    pub fn cursor(&self) -> String {
        match self.cursor {
            Cursor::Pointer => "pointer",
            Cursor::Text => "text",
            Cursor::ResizeHorizontal => "ew-resize",
            Cursor::ResizeVertical => "ns-resize",
            Cursor::Grab => "grab",
            Cursor::Grabbing => "grabbing",
            Cursor::Crosshair => "crosshair",
            Cursor::Default => "default",
        }
        .into()
    }
    pub fn touch(&mut self, id: u32, kind: &str, x: f64, y: f64) {
        let phase = match kind {
            "pointerdown" => TouchPhase::Start,
            "pointerup" => TouchPhase::End,
            "pointermove" => TouchPhase::Move,
            "pointercancel" => TouchPhase::Cancel,
            _ => return,
        };
        self.ctx.handle_event(Event::Touch {
            id: id.into(),
            phase,
            position: Point::new(x, y),
        });
    }
    pub fn editor(&self) -> Option<NativeField> {
        let id = self.ctx.scene().focused()?;
        let edit = self.ctx.editor_snapshot(id)?;
        let bounds = self.ctx.layout()?.visible_bounds(id)?;
        let [start, end] = edit.selection_utf16();
        Some(NativeField {
            text: edit.text().to_owned(),
            name: self.ctx.semantics().node(id)?.name.clone(),
            start,
            end,
            x: bounds.origin.x,
            y: bounds.origin.y,
            width: bounds.size.width,
            height: bounds.size.height,
        })
    }
    pub fn edit(&mut self, text: String, anchor: usize, head: usize) {
        if let Some(id) = self.ctx.scene().focused()
            && let Some(target) = self.ctx.scene().semantic_target(id)
        {
            self.ctx.native_edit_utf16(&target, text, anchor, head);
        }
    }
    pub fn wheel(&mut self, x: f64, y: f64, dx: f64, dy: f64) {
        self.ctx.handle_event(Event::Scroll {
            position: Point::new(x, y),
            delta: Point::new(dx, dy),
        });
    }
    pub fn text(&mut self, text: String) {
        self.ctx.handle_event(Event::Text(text));
    }
    pub fn focus(&mut self, active: bool) {
        self.ctx.handle_event(Event::Focus(active));
    }
    pub fn key(
        &mut self,
        key: &str,
        pressed: bool,
        shift: bool,
        command: bool,
        repeat: bool,
    ) -> bool {
        let key = match key {
            "F12" => {
                if pressed && !repeat {
                    self.ctx
                        .handle_event(Event::Shortcut(Shortcut::function(12)));
                }
                return true;
            }
            "Tab" => Key::Tab,
            "Enter" => Key::Enter,
            " " => Key::Space,
            "Escape" => Key::Escape,
            "ArrowLeft" => Key::Left,
            "ArrowRight" => Key::Right,
            "ArrowUp" => Key::Up,
            "ArrowDown" => Key::Down,
            "Backspace" => Key::Backspace,
            "Delete" => Key::Delete,
            "Home" => Key::Home,
            "End" => Key::End,
            "PageUp" => Key::PageUp,
            "PageDown" => Key::PageDown,
            "a" | "A" if command => Key::SelectAll,
            "z" | "Z" if command => {
                if shift {
                    Key::Redo
                } else {
                    Key::Undo
                }
            }
            _ => return false,
        };
        self.ctx.handle_event(Event::Key {
            key,
            pressed,
            repeat,
            modifiers: Modifiers {
                shift,
                word: command,
                command,
                alt: false,
            },
        });
        true
    }
    pub fn clipboard(&mut self) -> Option<String> {
        self.clipboard.take()
    }
    pub fn draw(
        &mut self,
        w: u32,
        h: u32,
        ratio: f64,
        ms: f64,
        reduced: bool,
    ) -> Result<f64, JsValue> {
        let gpu = self.renderer.renderer();
        if self.config.width != w || self.config.height != h {
            self.config.width = w;
            self.config.height = h;
            self.surface.configure(gpu.device(), &self.config);
        }
        self.ctx.theme.transition = Duration::from_millis(if reduced { 0 } else { 120 });
        let frame = self
            .ctx
            .frame(
                FrameInput {
                    viewport: Size::new(w as f64 / ratio, h as f64 / ratio),
                    scale: ScaleFactor::new(ratio).map_err(js)?,
                    time: Duration::from_secs_f64(ms / 1000.),
                },
                |ui| self.studio.ui(ui),
            )
            .map_err(js)?;
        self.clipboard = frame.clipboard.clone();
        self.cursor = frame.cursor;
        use wgpu::CurrentSurfaceTexture as Current;
        let output = match self.surface.get_current_texture() {
            Current::Success(f) | Current::Suboptimal(f) => f,
            Current::Timeout | Current::Occluded => return Ok(32.),
            Current::Lost | Current::Outdated => {
                self.surface.configure(gpu.device(), &self.config);
                return Ok(16.);
            }
            Current::Validation => return Err(js("WebGPU surface validation failed")),
        };
        let view = output.texture.create_view(&wgpu::TextureViewDescriptor {
            format: Some(gpu.format()),
            ..Default::default()
        });
        let mut encoder = gpu.device().create_command_encoder(&Default::default());
        let bundle = self.renderer.bundle(&frame).map_err(js)?;
        {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &view,
                    depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color::WHITE),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                ..Default::default()
            });
            pass.execute_bundles(std::iter::once(&bundle));
        }
        let queue = self.renderer.renderer().queue();
        queue.submit([encoder.finish()]);
        queue.present(output);
        Ok(frame.repaint_after.map_or(-1., |d| d.as_secs_f64() * 1000.))
    }
}
