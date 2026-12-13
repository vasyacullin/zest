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
use zest_gpu::{RenderError, RenderStatus, Renderer, RendererOptions};
use zest_text::Selection;
use zest_widgets::prelude::*;

fn surface_size(window: &Window) -> PhysicalSize<u32> {
    #[cfg(target_os = "ios")]
    return window.outer_size();
    #[cfg(not(target_os = "ios"))]
    window.inner_size()
}

#[derive(Clone, Debug)]
pub struct WindowOptions {
    pub title: String,
    /// Native window icon. The Windows host also uses it in the taskbar.
    /// Platforms with application-wide icons use their bundle or launcher.
    pub icon: Option<crate::WindowIcon>,
    pub size: Size<Logical>,
    pub min_size: Option<Size<Logical>>,
    pub renderer: RendererOptions,
}
impl WindowOptions {
    pub fn new(title: impl Into<String>) -> Self {
        Self {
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

pub fn run_with(options: WindowOptions, context: Context, view: impl FnMut(&mut Ui<'_>)) -> Result {
    run_windows([DesktopWindow::new(options, context, view)])
}

/// A native window with independent focus, UI cache, GPU device and repaint
/// schedule. Closures may borrow local state for the duration of [run_windows].
pub struct DesktopWindow<'a> {
    options: WindowOptions,
    context: Context,
    view: Box<WindowView<'a>>,
    #[cfg(feature = "accessibility")]
    access: Option<WindowAdapter>,
    window: Option<Arc<Window>>,
    renderer: Option<FrameRenderer>,
    recovering: bool,
    last: Option<Frame>,
    keyboard: Keyboard,
    pointer: Option<Point<Logical>>,
    click: Option<(Instant, Point<Logical>, u8)>,
    start: Instant,
    repaint: Option<Instant>,
    ime: bool,
    occluded: bool,
}

type WindowView<'a> = dyn FnMut(&mut Ui<'_>, &mut FrameRenderer) -> Result + 'a;

impl<'a> DesktopWindow<'a> {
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
            view: Box::new(view),
            #[cfg(feature = "accessibility")]
            access: None,
            window: None,
            renderer: None,
            recovering: false,
            last: None,
            keyboard: Keyboard::default(),
            pointer: None,
            click: None,
            start: Instant::now(),
            repaint: None,
            ime: false,
            occluded: false,
        }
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
                .with_window_icon(options.icon.clone())
                .with_inner_size(LogicalSize::new(options.size.width, options.size.height));
            #[cfg(target_os = "windows")]
            {
                use winit::platform::windows::WindowAttributesExtWindows;
                attrs = attrs.with_taskbar_icon(options.icon.clone());
            }
            if let Some(min) = options.min_size {
                attrs = attrs.with_min_inner_size(LogicalSize::new(min.width, min.height));
            }
            attrs
        };
        let window = Arc::new(events.create_window(attrs)?);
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
        if self.ime != frame.wants_text_input {
            self.ime = frame.wants_text_input;
            window.set_ime_allowed(self.ime);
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
        window.set_cursor(match frame.cursor {
            Cursor::Pointer => CursorIcon::Pointer,
            Cursor::Text => CursorIcon::Text,
            Cursor::ResizeHorizontal => CursorIcon::EwResize,
            Cursor::ResizeVertical => CursorIcon::NsResize,
            Cursor::Grab => CursorIcon::Grab,
            Cursor::Grabbing => CursorIcon::Grabbing,
            Cursor::Crosshair => CursorIcon::Crosshair,
            Cursor::Default => CursorIcon::Default,
        });
        #[cfg(feature = "accessibility")]
        if let Some(access) = &mut self.access {
            access.publish(&self.context, scale, &self.options.title);
        }
        self.last = Some(frame);
        Ok(())
    }

    fn redraw(&mut self, window: &Window) -> Result {
        let size = surface_size(window);
        if size.width == 0 || size.height == 0 || self.occluded {
            return Ok(());
        }
        if self.repaint.is_some_and(|at| at <= Instant::now()) || self.last.is_none() {
            self.rebuild(window)?;
        }
        let result = self
            .renderer
            .as_mut()
            .unwrap()
            .render(self.last.as_ref().unwrap());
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
                let size = surface_size(window);
                self.resize(size)?;
                self.context.handle_event(Event::Cancel);
                self.pointer = None;
                self.rebuild(window)?;
                window.request_redraw();
                None
            }
            WindowEvent::Occluded(occluded) => {
                self.occluded = occluded;
                if !occluded {
                    window.request_redraw();
                }
                None
            }
            WindowEvent::Focused(focused) => {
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
                Some(Event::Move(point))
            }
            WindowEvent::CursorLeft { .. } if self.context.active_touch().is_none() => {
                self.pointer = None;
                Some(Event::Leave)
            }
            WindowEvent::MouseInput {
                button: MouseButton::Left,
                state,
                ..
            } if self.context.active_touch().is_none() => match state {
                ElementState::Pressed => self.pointer.map(|p| self.press(p)),
                ElementState::Released => Some(self.pointer.map_or(Event::Cancel, Event::Release)),
            },
            WindowEvent::MouseInput {
                button: MouseButton::Right,
                state: ElementState::Pressed,
                ..
            } if self.context.active_touch().is_none() => {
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
            && self.context.handle_event(event)
        {
            // Publish geometry before the next input event. The native redraw
            // queue can coalesce presentation without losing individual actions.
            self.rebuild(window)?;
            window.request_redraw();
            #[cfg(target_os = "android")]
            if let Some(point) = touch_end
                && self.ime
                && let Some(platform) = &mut self.keyboard.android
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
                *slot = None;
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
        for view in self.windows.iter().flatten() {
            #[cfg(target_os = "android")]
            if let Some(window) = &view.window
                && !view.occluded
                && let Some(platform) = &view.keyboard.android
            {
                let signal = view.context.repaint_signal();
                // An asynchronous inset update can land between reading
                // the window state and consuming a wake at frame start.
                if view.context.safe_area != platform.insets(window.scale_factor()) {
                    signal.request();
                }
                next = platform.refresh(signal, now, view.ime);
            }
            #[cfg(target_os = "ios")]
            if !view.occluded
                && let Some(window) = &view.window
                && let Some(check) = view.keyboard.ios.next_check(now, view.ime)
            {
                if view.context.safe_area != crate::ios::insets(window) {
                    view.context.repaint_signal().request();
                }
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
