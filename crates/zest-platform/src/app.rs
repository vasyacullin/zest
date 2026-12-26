#[cfg(feature = "accessibility")]
use crate::accessibility::WindowAdapter;
use crate::{FrameRenderer, Result, keyboard::Keyboard};
use std::{
    sync::Arc,
    time::{Duration, Instant},
};
use winit::{
    application::ApplicationHandler,
    dpi::PhysicalSize,
    event::{
        ElementState, Ime, MouseButton, MouseScrollDelta, TouchPhase as NativeTouch, WindowEvent,
    },
    event_loop::{ActiveEventLoop, ControlFlow, EventLoop},
    window::{Window, WindowId},
};
#[cfg(not(target_os = "ios"))]
use winit::{
    dpi::{LogicalPosition, LogicalSize},
    window::CursorIcon,
};
use zest_core::frame_trace::{self, Phase};
use zest_gpu::{RenderError, RenderStatus, Renderer, RendererOptions};
use zest_text::Selection;
use zest_widgets::prelude::*;

#[cfg(any(target_os = "windows", target_os = "linux"))]
fn resize_edge(
    point: Point<Logical>,
    size: Size<Logical>,
) -> Option<winit::window::ResizeDirection> {
    use winit::window::ResizeDirection::*;
    if !Rect::from_xywh(0., 0., size.width, size.height).contains(point) {
        return None;
    }
    let x = point.x < 5.;
    let y = point.y < 5.;
    let right = point.x >= size.width - 5.;
    let bottom = point.y >= size.height - 5.;
    match (x, right, y, bottom) {
        (true, _, true, _) => Some(NorthWest),
        (_, true, true, _) => Some(NorthEast),
        (true, _, _, true) => Some(SouthWest),
        (_, true, _, true) => Some(SouthEast),
        (true, _, _, _) => Some(West),
        (_, true, _, _) => Some(East),
        (_, _, true, _) => Some(North),
        (_, _, _, true) => Some(South),
        _ => None,
    }
}

fn surface_size(window: &Window) -> PhysicalSize<u32> {
    #[cfg(target_os = "ios")]
    return window.outer_size();
    #[cfg(not(target_os = "ios"))]
    window.inner_size()
}

/// How the desktop host initializes and updates the application's theme.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum PlatformStyle {
    /// Leave the application's theme and fonts untouched.
    #[default]
    Classic,
    /// Follow system appearance, platform controls and the preferred UI font.
    Native,
}

/// Settings applied when the host opens a window. Start with [Self::new].
///
/// ```
/// use zest_platform::{PlatformStyle, WindowOptions};
/// use zest_core::geometry::Size;
///
/// let mut options = WindowOptions::new("Settings")
///     .with_platform_style(PlatformStyle::Native);
/// options.min_size = Some(Size::new(360., 240.));
/// assert!(options.native_theme && options.decorations);
/// ```
#[derive(Clone, Debug)]
pub struct WindowOptions {
    /// Follow the system appearance and prefer the platform UI font.
    /// Defaults to false, leaving the application's theme untouched.
    pub native_theme: bool,
    /// Keep the platform title bar and frame. For a client-side title bar,
    /// disable this and build one with [Ui::title_bar].
    pub decorations: bool,
    /// Native Windows caption background and foreground.
    pub caption_colors: Option<(Color, Color)>,
    /// Title passed to the window manager.
    pub title: String,
    /// Native window icon. The Windows host also uses it in the taskbar.
    /// Platforms with application-wide icons use their bundle or launcher.
    pub icon: Option<crate::WindowIcon>,
    /// Requested initial content size in logical pixels.
    pub size: Size<Logical>,
    /// Smallest requested content size in logical pixels, or `None` for the platform default.
    pub min_size: Option<Size<Logical>>,
    /// Device selection, presentation and rendering preferences for this window.
    pub renderer: RendererOptions,
}
impl WindowOptions {
    /// Choose whether the host follows system appearance. This sets the same
    /// flag as [Self::with_native_theme] and preserves the window decorations.
    pub fn with_platform_style(self, style: PlatformStyle) -> Self {
        self.with_native_theme(style == PlatformStyle::Native)
    }

    /// Enable or disable system theme integration without changing window decorations.
    pub fn with_native_theme(mut self, enabled: bool) -> Self {
        self.native_theme = enabled;
        self
    }

    /// Create a decorated 960 × 680 window configuration using the application's theme.
    pub fn new(title: impl Into<String>) -> Self {
        Self {
            native_theme: false,
            decorations: true,
            caption_colors: None,
            title: title.into(),
            icon: None,
            size: Size::new(960.0, 680.0),
            min_size: None,
            renderer: RendererOptions::default(),
        }
    }
}

/// Open one desktop window. The closure can capture ordinary application state.
pub fn run(title: impl Into<String>, view: impl FnMut(&mut Ui<'_>)) -> Result {
    run_with(WindowOptions::new(title), Context::new(), view)
}

/// Run one window with an existing widget context and update it on demand.
/// The view can borrow local state until the event loop returns. See [run_windows]
/// for multiple windows.
pub fn run_with(options: WindowOptions, context: Context, view: impl FnMut(&mut Ui<'_>)) -> Result {
    run_windows([DesktopWindow::new(options, context, view)])
}

/// A native window with independent focus, UI cache, GPU device and repaint
/// schedule. Closures may borrow local state for the duration of [run_windows].
pub struct DesktopWindow<'a> {
    options: WindowOptions,
    context: Context,
    #[cfg(target_os = "macos")]
    last_system_theme: Option<Theme>,
    view: Box<WindowView<'a>>,
    close_handler: Option<Box<dyn FnMut() -> bool + 'a>>,
    #[cfg(feature = "accessibility")]
    access: Option<WindowAdapter>,
    window: Option<Arc<Window>>,
    renderer: Option<FrameRenderer>,
    recovering: bool,
    last: Option<Frame>,
    keyboard: Keyboard,
    pointer: Option<Point<Logical>>,
    batch_motion: bool,
    pending_motion: bool,
    click: Option<(Instant, Point<Logical>, u8)>,
    start: Instant,
    repaint: Option<Instant>,
    ime: bool,
    occluded: bool,
    #[cfg(not(any(target_os = "android", target_os = "ios")))]
    metrics: Option<crate::native::Metrics>,
}

type WindowView<'a> = dyn FnMut(&mut Ui<'_>, &mut FrameRenderer) -> Result + 'a;

impl<'a> DesktopWindow<'a> {
    /// Pair a context and a view with the options for a future [run_windows] call.
    pub fn new(
        options: WindowOptions,
        context: Context,
        mut view: impl FnMut(&mut Ui<'_>) + 'a,
    ) -> Self {
        Self::with_gpu(options, context, move |ui, _| {
            view(ui);
            Ok(())
        })
    }

    /// Access the window's wgpu renderer during UI construction. Custom passes
    /// can submit to this queue and register a texture for the following UI
    /// pass. Recreate device-bound resources if the device changes on resume
    /// or after loss. Key caches by [Renderer::id] across renderer replacements.
    pub fn with_gpu(
        options: WindowOptions,
        context: Context,
        view: impl FnMut(&mut Ui<'_>, &mut FrameRenderer) -> Result + 'a,
    ) -> Self {
        Self {
            options,
            context,
            #[cfg(target_os = "macos")]
            last_system_theme: None,
            view: Box::new(view),
            close_handler: None,
            #[cfg(feature = "accessibility")]
            access: None,
            window: None,
            renderer: None,
            recovering: false,
            last: None,
            keyboard: Keyboard::default(),
            pointer: None,
            batch_motion: false,
            pending_motion: false,
            click: None,
            start: Instant::now(),
            repaint: None,
            ime: false,
            occluded: false,
            #[cfg(not(any(target_os = "android", target_os = "ios")))]
            metrics: None,
        }
    }

    /// Coalesce repeated hover and opted-in canvas moves into one UI build.
    /// Discrete input always sees the effects of preceding moves.
    pub fn coalesce_pointer_moves(mut self, enable: bool) -> Self {
        self.batch_motion = enable;
        self
    }

    /// Allow native close requests immediately by returning true, or defer a
    /// request by returning false and use Ui::close after confirmation.
    pub fn on_close_requested(mut self, handler: impl FnMut() -> bool + 'a) -> Self {
        self.close_handler = Some(Box::new(handler));
        self
    }

    fn initialize(
        &mut self,
        events: &ActiveEventLoop,
        #[cfg(feature = "accessibility")] proxy: winit::event_loop::EventLoopProxy<Wake>,
    ) -> Result {
        if self.window.is_some() {
            return Ok(());
        }
        let attrs = Window::default_attributes().with_visible(!cfg!(feature = "accessibility"));
        #[cfg(not(target_os = "ios"))]
        let attrs = {
            let options = &self.options;
            let mut attrs = attrs
                .with_title(&options.title)
                .with_decorations(options.decorations)
                .with_window_icon(options.icon.clone())
                .with_inner_size(LogicalSize::new(options.size.width, options.size.height));
            #[cfg(target_os = "windows")]
            {
                use winit::platform::windows::WindowAttributesExtWindows;
                attrs = attrs.with_taskbar_icon(options.icon.clone());
                if let Some((bg, fg)) = options.caption_colors {
                    let convert =
                        |Color([r, g, b, _])| winit::platform::windows::Color::from_rgb(r, g, b);
                    attrs = attrs
                        .with_title_background_color(Some(convert(bg)))
                        .with_title_text_color(convert(fg));
                }
            }
            if let Some(min) = options.min_size {
                attrs = attrs.with_min_inner_size(LogicalSize::new(min.width, min.height));
            }
            attrs
        };
        let window = Arc::new(events.create_window(attrs)?);
        if self.options.native_theme {
            #[cfg(not(any(target_os = "ios", target_os = "android")))]
            let appearance = window.theme();
            #[cfg(any(target_os = "ios", target_os = "android"))]
            let appearance = None;
            self.sync_native(appearance, true);
        }
        #[cfg(feature = "accessibility")]
        {
            self.access = Some(WindowAdapter::new(events, &window, proxy));
        }
        self.window = Some(window.clone());
        self.create_renderer()?;
        self.occluded = false;
        self.rebuild(&window)?;
        #[cfg(feature = "accessibility")]
        window.set_visible(true);
        window.request_redraw();
        Ok(())
    }

    fn sync_native(&mut self, appearance: Option<winit::window::Theme>, fonts: bool) {
        #[cfg(target_os = "android")]
        let theme = self
            .keyboard
            .android
            .as_ref()
            .map(|p| p.theme())
            .unwrap_or_else(|| crate::native::resolve(appearance));
        #[cfg(not(target_os = "android"))]
        let theme = crate::native::resolve(appearance);
        // Refocusing the window should preserve in-app theme edits unless a
        // system preference actually changed while the app was inactive.
        #[cfg(target_os = "macos")]
        if self.last_system_theme.replace(theme) == Some(theme) && !fonts {
            return;
        }
        crate::native::apply(&mut self.context, theme, fonts);
    }

    fn create_renderer(&mut self) -> Result {
        let window = self.window.as_ref().expect("initialized window");
        let size = surface_size(window);
        self.renderer = Some(FrameRenderer::new(Renderer::with_options(
            window.clone(),
            size.width,
            size.height,
            self.options.renderer,
        )?));
        Ok(())
    }

    // A replacement must present one frame before we try again. Neither
    // validation failures nor an unavailable adapter should create a busy loop.
    fn replace_lost_renderer(&mut self) -> Result<bool> {
        if self.recovering
            || self
                .renderer
                .as_ref()
                .and_then(|r| r.renderer().device_lost_reason())
                .is_none()
        {
            return Ok(false);
        }
        self.recovering = true;
        // Release the surface before creating another one for this window.
        // Retain the UI context but discard the frame's host texture IDs.
        self.last = None;
        self.renderer = None;
        self.create_renderer()?;
        Ok(true)
    }

    fn resize(&mut self, size: PhysicalSize<u32>) -> Result {
        if let Err(error) = self
            .renderer
            .as_mut()
            .unwrap()
            .resize(size.width, size.height)
            && !self.replace_lost_renderer()?
        {
            return Err(error.into());
        }
        Ok(())
    }

    fn rebuild(&mut self, window: &Window) -> Result {
        self.pending_motion = false;
        self.replace_lost_renderer()?;
        match self.build_frame(window) {
            Err(error) if error.is::<RenderError>() && self.replace_lost_renderer()? => {
                // Rebuild custom passes on the new device. The original input
                // was already consumed by Context::frame and is never replayed.
                self.build_frame(window)
            }
            result => result,
        }
    }

    fn build_frame(&mut self, window: &Window) -> Result {
        let _build = frame_trace::span(Phase::Build);
        let scale = ScaleFactor::new(window.scale_factor())?;
        #[cfg(target_os = "android")]
        if let Some(platform) = &self.keyboard.android {
            self.context.safe_area = platform.insets(scale.get());
        }
        #[cfg(target_os = "ios")]
        {
            self.context.safe_area = crate::ios::insets(window);
        }
        let size = surface_size(window);
        let viewport = Size::new(
            f64::from(size.width) / scale.get(),
            f64::from(size.height) / scale.get(),
        );
        let mut result = Ok(());
        let renderer = self.renderer.as_mut().expect("initialized window");
        self.context.screen_origin = window
            .inner_position()
            .ok()
            .map(|p| [f64::from(p.x), f64::from(p.y)]);
        #[cfg(not(any(target_os = "android", target_os = "ios")))]
        if self.context.inspector().open {
            renderer.profile_gpu(true);
            self.metrics
                .get_or_insert_with(Default::default)
                .sample(&mut self.context, renderer.renderer().gpu_timings());
        } else if self.metrics.take().is_some() {
            renderer.profile_gpu(false);
        }
        if self.context.inspector().open
            && self.context.inspector().atlas
            && let Some(last) = &self.last
        {
            self.context.inspector_mut().pages = renderer.atlas_pages(last);
        }
        let frame = self.context.frame(
            FrameInput {
                viewport,
                scale,
                time: self.start.elapsed(),
            },
            |ui| result = (self.view)(ui, renderer),
        )?;
        result?;
        self.repaint = frame
            .repaint_after
            .and_then(|delay| Instant::now().checked_add(delay));
        #[cfg(not(any(target_os = "android", target_os = "ios")))]
        {
            let commands = &frame.window_commands;
            if let Some(title) = &commands.title
                && title != &self.options.title
            {
                window.set_title(title);
                self.options.title.clone_from(title);
            }
            if commands.toggle_maximize {
                window.set_maximized(!window.is_maximized());
            }
            if commands.drag {
                let _ = window.drag_window();
            }
            #[cfg(target_os = "windows")]
            if let Some(p) = commands.system_menu {
                window.show_window_menu(LogicalPosition::new(p.x, p.y));
            }
        }
        #[cfg(target_os = "android")]
        if let Some(host) = self.keyboard.android.as_mut() {
            host.publish(&self.context, scale.get());
        }
        #[cfg(target_os = "ios")]
        self.keyboard.ios.controls.publish(&self.context);
        if self.ime != frame.wants_text_input {
            self.ime = frame.wants_text_input;
            #[cfg(not(any(target_os = "android", target_os = "ios")))]
            window.set_ime_allowed(self.ime);
            #[cfg(target_os = "android")]
            if !self.keyboard.android.as_ref().is_some_and(|p| p.native()) {
                window.set_ime_allowed(self.ime);
            }
            #[cfg(target_os = "ios")]
            self.keyboard.ios.changed();
            #[cfg(target_os = "android")]
            if let Some(platform) = &mut self.keyboard.android {
                platform.keyboard_changed();
            }
        }
        #[cfg(not(target_os = "ios"))]
        if let Some(rect) = frame.ime_cursor {
            window.set_ime_cursor_area(
                LogicalPosition::new(rect.origin.x, rect.origin.y),
                LogicalSize::new(rect.size.width, rect.size.height),
            );
        }
        if let Some(text) = &frame.clipboard {
            self.keyboard.copy(text);
        }
        #[cfg(not(target_os = "ios"))]
        if frame.minimize_requested {
            #[cfg(target_os = "android")]
            if let Some(platform) = &self.keyboard.android {
                platform.background();
            }
            #[cfg(not(target_os = "android"))]
            window.set_minimized(true);
        }
        #[cfg(not(target_os = "ios"))]
        self.set_cursor(window, frame.cursor);
        #[cfg(feature = "accessibility")]
        if let Some(access) = &mut self.access {
            access.publish(&self.context, scale, &self.options.title);
        }
        self.last = Some(frame);
        Ok(())
    }

    #[cfg(any(target_os = "windows", target_os = "linux"))]
    fn resize_handle(&self, window: &Window) -> Option<winit::window::ResizeDirection> {
        if self.options.decorations
            || self.context.pointer_captured()
            || window.is_maximized()
            || !window.is_resizable()
            || window.fullscreen().is_some()
        {
            return None;
        }
        let size = window.inner_size().to_logical::<f64>(window.scale_factor());
        resize_edge(self.pointer?, Size::new(size.width, size.height))
    }

    #[cfg(not(target_os = "ios"))]
    fn set_cursor(&self, window: &Window, cursor: Cursor) {
        #[cfg(any(target_os = "windows", target_os = "linux"))]
        if let Some(edge) = self.resize_handle(window) {
            window.set_cursor(CursorIcon::from(edge));
            return;
        }
        window.set_cursor(match cursor {
            Cursor::Pointer => CursorIcon::Pointer,
            Cursor::Text => CursorIcon::Text,
            Cursor::ResizeHorizontal => CursorIcon::EwResize,
            Cursor::ResizeVertical => CursorIcon::NsResize,
            Cursor::Grab => CursorIcon::Grab,
            Cursor::Grabbing => CursorIcon::Grabbing,
            Cursor::Crosshair => CursorIcon::Crosshair,
            Cursor::Default => CursorIcon::Default,
        });
    }

    fn flush_motion(&mut self, window: &Window) -> Result {
        if self.pending_motion {
            self.rebuild(window)?;
        }
        Ok(())
    }

    fn redraw(&mut self, window: &Window) -> Result {
        let size = surface_size(window);
        if size.width == 0 || size.height == 0 || self.occluded {
            return Ok(());
        }
        if self.pending_motion
            || self.repaint.is_some_and(|at| at <= Instant::now())
            || self.last.is_none()
        {
            self.rebuild(window)?;
        }
        let gpu = self.renderer.as_mut().unwrap();
        let result = {
            let _render = frame_trace::span(Phase::Render);
            gpu.render(self.last.as_ref().unwrap())
        };
        let status = match &result {
            Ok(RenderStatus::Presented) => "Presented",
            Ok(RenderStatus::Skipped) => "Skipped",
            Ok(RenderStatus::NeedsResize) => "NeedsResize",
            Ok(RenderStatus::Suspended) => "Suspended",
            Err(_) => "Error",
        };
        let elapsed = self.start.elapsed();
        if matches!(&result, Ok(RenderStatus::Presented)) {
            gpu.record_presentation(elapsed);
        } else {
            gpu.reset_presentation_fps();
        }
        frame_trace::finish(elapsed, [size.width, size.height], status);
        match result {
            Err(_) if self.replace_lost_renderer()? => {
                self.rebuild(window)?;
                window.request_redraw();
            }
            Err(error) => return Err(error.into()),
            Ok(RenderStatus::NeedsResize) => {
                self.resize(size)?;
                window.request_redraw();
            }
            Ok(RenderStatus::Skipped) => {
                self.repaint = Some(Instant::now() + Duration::from_millis(100));
            }
            Ok(RenderStatus::Presented) => self.recovering = false,
            Ok(RenderStatus::Suspended) => {}
        }
        Ok(())
    }

    fn press(&mut self, position: Point<Logical>) -> Event {
        let now = Instant::now();
        let clicks = self
            .click
            .filter(|(time, old, _)| {
                now.duration_since(*time) <= Duration::from_millis(400)
                    && (old.x - position.x).hypot(old.y - position.y) <= 5.0
            })
            .map_or(1, |(_, _, n)| n % 3 + 1);
        self.click = Some((now, position, clicks));
        Event::Press {
            position,
            modifiers: self.keyboard.flags(),
            clicks,
        }
    }

    fn process(&mut self, window: &Window, event: WindowEvent) -> Result {
        let is_move = matches!(&event, WindowEvent::CursorMoved { .. });
        let batch = is_move && self.batch_motion && self.context.can_batch_pointer_motion();
        if !batch && !matches!(&event, WindowEvent::RedrawRequested) {
            self.flush_motion(window)?;
        }
        let dpi = window.scale_factor();
        #[cfg(target_os = "android")]
        let touch_end = match &event {
            WindowEvent::Touch(touch) if touch.phase == NativeTouch::Ended && self.ime => {
                Some(Point::new(touch.location.x / dpi, touch.location.y / dpi))
            }
            _ => None,
        };
        let input = match event {
            WindowEvent::Resized(_) | WindowEvent::ScaleFactorChanged { .. } => {
                #[cfg(any(target_os = "android", target_os = "ios"))]
                if self.options.native_theme {
                    self.sync_native(None, false);
                }
                let size = surface_size(window);
                self.resize(size)?;
                self.context.handle_event(Event::Cancel);
                self.pointer = None;
                self.rebuild(window)?;
                window.request_redraw();
                None
            }
            WindowEvent::ThemeChanged(appearance) if self.options.native_theme => {
                self.sync_native(Some(appearance), false);
                self.rebuild(window)?;
                window.request_redraw();
                None
            }
            WindowEvent::Moved(_) => {
                self.rebuild(window)?;
                window.request_redraw();
                None
            }
            WindowEvent::Occluded(occluded) => {
                self.occluded = occluded;
                if occluded {
                    if let Some(gpu) = self.renderer.as_mut() {
                        gpu.reset_presentation_fps();
                    }
                } else {
                    window.request_redraw();
                }
                None
            }
            WindowEvent::Focused(focused) => {
                // Accent and accessibility changes may leave light/dark mode intact.
                #[cfg(target_os = "macos")]
                if focused && self.options.native_theme {
                    self.sync_native(window.theme(), false);
                }
                if !focused {
                    self.pointer = None;
                    self.click = None;
                    self.keyboard.modifiers = Default::default();
                }
                Some(Event::Focus(focused))
            }
            WindowEvent::CursorMoved { position, .. } if self.context.active_touch().is_none() => {
                let point = Point::new(position.x / dpi, position.y / dpi);
                self.pointer = Some(point);
                #[cfg(any(target_os = "windows", target_os = "linux"))]
                if !self.options.decorations
                    && let Some(frame) = &self.last
                {
                    // The native cursor must also change over otherwise idle pixels.
                    self.set_cursor(window, frame.cursor);
                }
                Some(Event::Move(point))
            }
            WindowEvent::CursorLeft { .. } if self.context.active_touch().is_none() => {
                if !self.context.pointer_captured() {
                    self.pointer = None;
                }
                Some(Event::Leave)
            }
            WindowEvent::MouseInput {
                button: MouseButton::Left,
                state,
                ..
            } if self.context.active_touch().is_none() => match state {
                ElementState::Pressed => {
                    #[cfg(any(target_os = "windows", target_os = "linux"))]
                    if let Some(edge) = self.resize_handle(window)
                        && window.drag_resize_window(edge).is_ok()
                    {
                        self.click = None;
                        self.context.handle_event(Event::Cancel);
                        return Ok(());
                    }
                    self.pointer.map(|p| self.press(p))
                }
                ElementState::Released => Some(self.pointer.map_or(Event::Cancel, Event::Release)),
            },
            WindowEvent::MouseInput {
                button: MouseButton::Right,
                state: ElementState::Pressed,
                ..
            } if self.context.active_touch().is_none() => {
                #[cfg(target_os = "windows")]
                if let Some(p) = self.pointer
                    && let Some(last) = &self.last
                    && let Some(id) = &last.window_commands.title_region
                    && self.context.scene().input_allowed(id)
                    && last.layout.hit_test(p, |id| id.role().focusable()) == Some(id)
                {
                    window.show_window_menu(LogicalPosition::new(p.x, p.y));
                    return Ok(());
                }
                self.pointer.map(|p| Event::ContextMenu(Some(p)))
            }
            WindowEvent::MouseWheel { delta, .. } => self.pointer.map(|position| {
                let delta = match delta {
                    MouseScrollDelta::LineDelta(x, y) => {
                        Point::new(-f64::from(x) * 36.0, -f64::from(y) * 36.0)
                    }
                    MouseScrollDelta::PixelDelta(p) => Point::new(-p.x / dpi, -p.y / dpi),
                };
                let flags = self.keyboard.flags();
                if flags.command && !flags.alt && delta.y != 0. {
                    return Event::Zoom {
                        position,
                        factor: (-delta.y / 144.).clamp(-8., 8.).exp2(),
                    };
                }
                let delta = if flags.shift && delta.x == 0.0 {
                    Point::new(delta.y, 0.0)
                } else {
                    delta
                };
                Event::Scroll { position, delta }
            }),
            WindowEvent::PinchGesture { delta, phase, .. }
                if phase != NativeTouch::Cancelled && delta.is_finite() =>
            {
                self.pointer.map(|position| Event::Zoom {
                    position,
                    factor: delta.clamp(-6., 6.).exp(),
                })
            }
            WindowEvent::Touch(touch) => {
                let phase = match touch.phase {
                    NativeTouch::Started => {
                        self.pointer = None;
                        self.click = None;
                        TouchPhase::Start
                    }
                    NativeTouch::Moved => TouchPhase::Move,
                    NativeTouch::Ended => TouchPhase::End,
                    NativeTouch::Cancelled => TouchPhase::Cancel,
                };
                Some(Event::Touch {
                    id: touch.id,
                    phase,
                    position: Point::new(touch.location.x / dpi, touch.location.y / dpi),
                })
            }
            WindowEvent::ModifiersChanged(modifiers) => {
                self.keyboard.modifiers = modifiers.state();
                if !self.keyboard.modifiers.is_empty() && self.context.release_held_arrows() {
                    self.rebuild(window)?;
                    window.request_redraw();
                }
                None
            }
            WindowEvent::HoveredFile(path) => Some(Event::HoveredFile(path)),
            WindowEvent::HoveredFileCancelled => Some(Event::HoveredFileCancelled),
            WindowEvent::DroppedFile(path) => Some(Event::DroppedFile(path)),
            WindowEvent::KeyboardInput {
                event,
                is_synthetic: false,
                ..
            } => self.keyboard.translate(event, &self.context),
            WindowEvent::Ime(ime) => match ime {
                Ime::Preedit(s, cursor) => {
                    Some(Event::Preedit(s, cursor.map(|(a, b)| Selection::new(a, b))))
                }
                Ime::Commit(text) => Some(Event::Commit(text)),
                Ime::Disabled if self.context.composing() => {
                    Some(Event::Preedit(String::new(), None))
                }
                _ => None,
            },
            WindowEvent::RedrawRequested => {
                self.redraw(window)?;
                None
            }
            _ => None,
        };
        if let Some(event) = input
            && {
                let _input = frame_trace::span(Phase::Input);
                self.context.handle_event(event)
            }
        {
            if batch {
                // Input actions are still routed in order. Only the expensive
                // build can wait for redraw or the next discrete input.
                self.pending_motion = true;
            } else {
                self.rebuild(window)?;
            }
            window.request_redraw();
            #[cfg(target_os = "android")]
            if let Some(point) = touch_end
                && self.ime
                && let Some(platform) = &mut self.keyboard.android
                && !platform.native()
                && !platform.keyboard_visible()
                && let Some(target) = self.context.press_target(point)
                && self.context.scene().focused() == Some(target.id())
            {
                window.set_ime_allowed(true);
                platform.keyboard_changed();
            }
        }
        Ok(())
    }

    fn closing(&self) -> bool {
        self.last
            .as_ref()
            .is_some_and(|frame| frame.close_requested)
    }

    fn suspend(&mut self) {
        self.pending_motion = false;
        self.context.handle_event(Event::Cancel);
        #[cfg(feature = "accessibility")]
        {
            self.access = None;
        }
        self.renderer = None;
        self.recovering = false;
        self.window = None;
        self.last = None;
        self.context.trim_memory();
        self.pointer = None;
        self.click = None;
        self.keyboard.modifiers = Default::default();
        self.repaint = None;
        self.ime = false;
    }
}

/// Run one or more windows on a single event loop. Closing a window drops just
/// its view and resources. Use [RepaintSignal] to notify a sibling of changes.
/// An empty collection returns immediately, without creating an event loop.
pub fn run_windows<'a>(windows: impl IntoIterator<Item = DesktopWindow<'a>>) -> Result {
    let windows: Vec<_> = windows.into_iter().map(Some).collect();
    if windows.is_empty() {
        return Ok(());
    }
    if cfg!(target_os = "android") {
        return Err("call zest::android::run with the AndroidApp passed to android_main".into());
    }
    drive(windows, EventLoop::<Wake>::with_user_event().build()?)
}

/// Run this activity's UI until Android destroys the activity or the view
/// requests a close. Suspended windows release their GPU surface and device.
#[cfg(target_os = "android")]
pub fn run_android(
    app: winit::platform::android::activity::AndroidApp,
    activity: crate::android::Activity,
    options: WindowOptions,
    context: Context,
    view: impl FnMut(&mut Ui<'_>),
) -> Result {
    use winit::platform::android::EventLoopBuilderExtAndroid;
    let events = EventLoop::<Wake>::with_user_event()
        .with_android_app(app.clone())
        .build()?;
    let mut window = DesktopWindow::new(options, context, view);
    window.keyboard.android = Some(crate::android::Platform::new(app, activity));
    drive(vec![Some(window)], events)
}

fn drive(mut windows: Vec<Option<DesktopWindow<'_>>>, event_loop: EventLoop<Wake>) -> Result {
    for (index, slot) in windows.iter_mut().enumerate() {
        let proxy = event_loop.create_proxy();
        slot.as_mut()
            .unwrap()
            .context
            .set_repaint_callback(move || {
                let _ = proxy.send_event(Wake::Redraw(index));
            });
    }
    let mut app = App {
        windows,
        #[cfg(feature = "accessibility")]
        proxy: event_loop.create_proxy(),
        failure: None,
    };
    event_loop.run_app(&mut app)?;
    app.failure.map_or(Ok(()), Err)
}

pub(crate) enum Wake {
    Redraw(usize),
    #[cfg(feature = "accessibility")]
    Access(accesskit_winit::Event),
}
#[cfg(feature = "accessibility")]
impl From<accesskit_winit::Event> for Wake {
    fn from(value: accesskit_winit::Event) -> Self {
        Self::Access(value)
    }
}

struct App<'a> {
    // Stable slots prevent a delayed worker wake from reaching another view.
    windows: Vec<Option<DesktopWindow<'a>>>,
    #[cfg(feature = "accessibility")]
    proxy: winit::event_loop::EventLoopProxy<Wake>,
    failure: Option<Box<dyn std::error::Error>>,
}

impl App<'_> {
    fn exit_if_empty(&self, events: &ActiveEventLoop) {
        if self.windows.iter().all(Option::is_none) {
            events.exit();
        }
    }
}

impl ApplicationHandler<Wake> for App<'_> {
    fn user_event(&mut self, events: &ActiveEventLoop, wake: Wake) {
        let _ = events;
        match wake {
            Wake::Redraw(index) => {
                if let Some(view) = &mut self.windows[index]
                    && view.context.repaint_requested()
                {
                    view.repaint = Some(Instant::now());
                    if let Some(window) = &view.window {
                        window.request_redraw();
                    }
                }
            }
            #[cfg(feature = "accessibility")]
            Wake::Access(e) => {
                for slot in &mut self.windows {
                    let Some(view) = slot else {
                        continue;
                    };
                    let Some(window) = view.window.clone().filter(|w| w.id() == e.window_id) else {
                        continue;
                    };
                    if let Some(access) = &mut view.access
                        && let Ok(scale) = ScaleFactor::new(window.scale_factor())
                        && access.handle(
                            e.window_event,
                            &mut view.context,
                            scale,
                            &view.options.title,
                        )
                    {
                        if let Err(error) = view.rebuild(&window) {
                            self.failure = Some(error);
                            events.exit();
                        } else if view.closing() {
                            *slot = None;
                        } else {
                            window.request_redraw();
                        }
                    }
                    break;
                }
                self.exit_if_empty(events);
            }
        }
    }
    fn resumed(&mut self, events: &ActiveEventLoop) {
        for slot in &mut self.windows {
            let Some(view) = slot else {
                continue;
            };
            if let Err(error) = view.initialize(
                events,
                #[cfg(feature = "accessibility")]
                self.proxy.clone(),
            ) {
                self.failure = Some(error);
                events.exit();
                return;
            }
            if view.closing() {
                *slot = None;
            }
        }
        self.exit_if_empty(events);
    }
    fn window_event(&mut self, events: &ActiveEventLoop, id: WindowId, event: WindowEvent) {
        for slot in &mut self.windows {
            let Some(view) = slot else {
                continue;
            };
            let Some(window) = view.window.clone().filter(|w| w.id() == id) else {
                continue;
            };
            #[cfg(feature = "accessibility")]
            if let Some(access) = &mut view.access {
                access.adapter.process_event(&window, &event);
            }
            if matches!(event, WindowEvent::CloseRequested) {
                if let Err(error) = view.flush_motion(&window) {
                    self.failure = Some(error);
                    events.exit();
                    return;
                }
                if view
                    .close_handler
                    .as_mut()
                    .is_some_and(|on_close| !on_close())
                {
                    view.repaint = Some(Instant::now());
                    window.request_redraw();
                } else {
                    *slot = None;
                }
            } else if let Err(error) = view.process(&window, event) {
                self.failure = Some(error);
                events.exit();
            } else if view.closing() {
                *slot = None;
            }
            break;
        }
        self.exit_if_empty(events);
    }
    fn suspended(&mut self, _events: &ActiveEventLoop) {
        for view in self.windows.iter_mut().flatten() {
            view.suspend();
        }
    }
    fn memory_warning(&mut self, events: &ActiveEventLoop) {
        for view in self.windows.iter_mut().flatten() {
            // Rebuild lazily on the next input, scheduled wake or OS redraw.
            // Keep the previous geometry available for pending input.
            view.last.take_if(|frame| !frame.close_requested);
            view.context.trim_memory();
            if let Some(renderer) = &mut view.renderer
                && let Err(error) = renderer.trim_memory()
            {
                if renderer.renderer().device_lost_reason().is_some()
                    && let Some(window) = &view.window
                {
                    window.request_redraw();
                } else {
                    self.failure = Some(error.into());
                    events.exit();
                    return;
                }
            }
        }
    }
    fn about_to_wait(&mut self, events: &ActiveEventLoop) {
        let now = Instant::now();
        let mut next: Option<Instant> = None;
        for view in self.windows.iter_mut().flatten() {
            #[cfg(target_os = "android")]
            if let Some(window) = &view.window
                && !view.occluded
                && let Some(platform) = &mut view.keyboard.android
            {
                let signal = view.context.repaint_signal();
                // An asynchronous inset update can land between reading
                // the window state and consuming a wake at frame start.
                if view.context.safe_area != platform.insets(window.scale_factor()) {
                    signal.request();
                }
                if platform.poll_actions(&mut view.context, view.options.native_theme) {
                    signal.request();
                }
                next = platform.refresh(signal, now, view.ime);
                if platform.native() {
                    let poll = now + Duration::from_millis(if view.ime { 32 } else { 120 });
                    next = Some(next.map_or(poll, |t| t.min(poll)));
                }
            }
            #[cfg(target_os = "ios")]
            if !view.occluded
                && let Some(window) = &view.window
            {
                let controls = &mut view.keyboard.ios.controls;
                let poll = now
                    + Duration::from_millis(if controls.editing() || controls.voiceover() {
                        32
                    } else {
                        500
                    });
                let changed = controls.poll(&mut view.context);
                let check = view.keyboard.ios.next_check(now, view.ime);
                if changed
                    || (check.is_some() && view.context.safe_area != crate::ios::insets(window))
                {
                    view.context.repaint_signal().request();
                }
                let check = check.map_or(poll, |check| check.min(poll));
                next = Some(next.map_or(check, |old| old.min(check)));
            }
            let (Some(window), Some(at)) = (&view.window, view.repaint) else {
                continue;
            };
            let size = surface_size(window);
            if view.occluded || size.width == 0 || size.height == 0 {
                continue;
            }
            if at <= now {
                window.request_redraw();
            } else {
                next = Some(next.map_or(at, |old| old.min(at)));
            }
        }
        events.set_control_flow(next.map_or(ControlFlow::Wait, ControlFlow::WaitUntil));
    }
}

#[cfg(all(test, target_os = "macos"))]
mod appearance_tests {
    use super::*;
    use winit::window::Theme as Appearance;

    #[test]
    fn refocusing_with_unchanged_preferences_preserves_app_edits() {
        let options = WindowOptions::new("Test").with_platform_style(PlatformStyle::Native);
        let mut view = DesktopWindow::new(options, Context::new(), |_| {});
        view.sync_native(Some(Appearance::Light), false);
        view.context.theme.radius = 17.;
        view.sync_native(Some(Appearance::Light), false);
        assert_eq!(view.context.theme.radius, 17.);
        view.sync_native(Some(Appearance::Dark), false);
        assert_eq!(view.context.theme, crate::native_theme(true));
    }
}

#[cfg(all(test, any(target_os = "windows", target_os = "linux")))]
mod resize_tests {
    use super::*;
    use winit::window::ResizeDirection::*;

    #[test]
    fn frameless_edges_use_logical_pixels_and_exclude_client_content() {
        let at = |x, y| resize_edge(Point::new(x, y), Size::new(600., 400.));
        assert_eq!(at(3., 2.), Some(NorthWest));
        assert_eq!(at(596., 0.), Some(NorthEast));
        assert_eq!(at(598., 397.), Some(SouthEast));
        assert_eq!(at(0., 399.), Some(SouthWest));
        assert_eq!(at(326., 398.), Some(South));
        assert_eq!(at(3.5, 20.), Some(West));
        assert_eq!(at(200., 4.9), Some(North));
        assert_eq!(at(596., 33.), Some(East));
        assert_eq!(at(600., 20.), None);
        assert_eq!(at(-1., 11.), None);
        assert_eq!(at(20., 14.), None);
    }
}
