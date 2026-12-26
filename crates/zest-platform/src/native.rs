use winit::window::Theme as Appearance;
use zest_widgets::prelude::*;

#[cfg(target_os = "linux")]
mod linux;

pub(crate) fn resolve(appearance: Option<Appearance>) -> Theme {
    #[cfg(target_os = "linux")]
    let appearance = linux::appearance().or(appearance);
    #[cfg(target_os = "ios")]
    let appearance = crate::ios::appearance().or(appearance);
    native_theme(appearance == Some(Appearance::Dark))
}

/// Platform-specific colors, spacing and type metrics for a requested appearance.
/// Use `WindowOptions::with_native_theme(true)` to also load the system UI font
/// at startup and follow changes reported by the window system.
pub fn native_theme(dark: bool) -> Theme {
    platform_theme(dark)
}

#[cfg(not(target_os = "macos"))]
fn platform_theme(dark: bool) -> Theme {
    let mut t = if dark { Theme::dark() } else { Theme::light() };
    let (radius, height, size, accent) = if cfg!(target_os = "windows") {
        (4., 32., 14., 0x0067c0)
    } else if cfg!(target_os = "ios") {
        (10., 44., 17., 0x007aff)
    } else if cfg!(target_os = "android") {
        (22., 48., 16., 0x6750a4)
    } else {
        (6., 34., 14., 0x3584e4)
    };
    t.radius = radius;
    t.control_height = height;
    t.body = Font::new(size, 400);
    let c = &mut t.colors;
    c.background = Color::rgb(if dark { 0x202020 } else { 0xf3f3f3 });
    c.surface = Color::rgb(if dark { 0x303030 } else { 0xffffff });
    c.text = Color::rgb(if dark { 0xf6f6f6 } else { 0x171717 });
    c.accent = Color::rgb(accent);
    #[cfg(target_os = "windows")]
    {
        use windows::UI::ViewManagement::{UIColorType, UISettings};
        if let Ok(settings) = UISettings::new() {
            if let Ok(scale) = settings.TextScaleFactor() {
                t.body.size *= scale.clamp(1., 3.) as f32;
            }
            if matches!(settings.AnimationsEnabled(), Ok(false)) {
                t.transition = std::time::Duration::ZERO;
            }
            let get = |kind, default| {
                settings
                    .GetColorValue(kind)
                    .map(|v| Color([v.R, v.G, v.B, v.A]))
                    .unwrap_or(default)
            };
            c.accent = get(
                if dark {
                    UIColorType::AccentLight2
                } else {
                    UIColorType::AccentDark1
                },
                c.accent,
            );
            let surface = get(UIColorType::Background, c.surface);
            let text = get(UIColorType::Foreground, c.text);
            if (surface.0[0] < 128) == dark {
                c.surface = surface.mix(text, if dark { 0.16 } else { 0. });
                c.background = surface.mix(text, if dark { 0.12 } else { 0.05 });
                c.text = text;
            }
        }
    }
    #[cfg(target_os = "linux")]
    linux::customize(&mut t);
    #[cfg(target_os = "ios")]
    {
        c.background = if dark {
            Color::BLACK
        } else {
            Color::rgb(0xf2f2f7)
        };
        c.surface = if dark {
            Color::rgb(0x1c1c1e)
        } else {
            Color::WHITE
        };
        c.text = if dark { Color::WHITE } else { Color::BLACK };
        if objc2_ui_kit::UIAccessibilityIsReduceMotionEnabled() {
            t.transition = std::time::Duration::ZERO;
        }
    }
    finish(&mut t);
    t
}

#[cfg(not(target_os = "macos"))]
pub(crate) fn finish(t: &mut Theme) {
    t.heading = Font::new(t.body.size * 1.55, 650);
    t.caption = Font::new((t.body.size * 0.87).max(11.), 400);
    t.control_height = t.control_height.max(t.body.size * 1.75 + 5.);
    t.gap = (t.body.size * 0.55).round();
    let c = &mut t.colors;
    c.raised = c.background.mix(c.text, 0.06);
    c.muted = c.text.mix(c.surface, 0.32);
    c.border = c.surface.mix(c.text, 0.2);
    c.control = c.surface.mix(c.text, 0.56);
    let accent = c.accent;
    *t = t.with_accent(accent);
}

#[cfg(target_os = "macos")]
fn platform_theme(dark: bool) -> Theme {
    use objc2_app_kit::{NSColor, NSColorSpace, NSFont, NSWorkspace};
    let mut t = Theme::macos(dark);
    let workspace = NSWorkspace::sharedWorkspace();
    if workspace.accessibilityDisplayShouldReduceMotion() {
        t.transition = std::time::Duration::ZERO;
    }
    t.body.size = NSFont::systemFontSize() as f32;
    t.heading.size = t.body.size * 1.55;
    t.caption.size = (t.body.size * 0.88).max(11.);
    t.control_height = t.control_height.max(t.body.size * 1.55 + 6.);
    let c = &mut t.colors;
    let get = |color: &NSColor, fallback: Color| {
        color
            .colorUsingColorSpace(&NSColorSpace::sRGBColorSpace())
            .map(|v| {
                Color(
                    [
                        v.redComponent(),
                        v.greenComponent(),
                        v.blueComponent(),
                        v.alphaComponent(),
                    ]
                    .map(|n| (n.clamp(0., 1.) * 255.).round() as u8),
                )
            })
            .unwrap_or(fallback)
    };
    c.accent = get(&NSColor::controlAccentColor(), c.accent);
    let bg = get(&NSColor::windowBackgroundColor(), c.background);
    if (bg.0[0] < 128) == dark {
        c.text = get(&NSColor::labelColor(), c.text);
        if dark {
            // Dark text fields sit below the page. Grouped content belongs
            // on a lighter surface, with a third level for raised controls.
            c.background = get(&NSColor::underPageBackgroundColor(), c.background);
            c.surface = bg;
            c.raised = get(
                &NSColor::unemphasizedSelectedContentBackgroundColor(),
                c.raised,
            );
        } else {
            c.background = bg;
            c.surface = get(&NSColor::textBackgroundColor(), c.surface);
        }
        c.border = get(&NSColor::separatorColor(), c.border);
        c.muted = get(&NSColor::secondaryLabelColor(), c.muted);
    }
    if workspace.accessibilityDisplayShouldIncreaseContrast() {
        c.border = c.text.mix(c.surface, 0.36);
        c.control = c.border;
        c.muted = c.text;
    }
    let accent = c.accent;
    t.with_accent(accent)
}

/// Apply the native appearance and load the UI font once for an embedded or
/// offscreen context. Desktop windows can follow the system via `PlatformStyle::Native`.
pub fn apply_native_theme(ctx: &mut Context, dark: bool) {
    apply(ctx, native_theme(dark), true);
}

pub(crate) fn apply(ctx: &mut Context, theme: Theme, fonts: bool) {
    let previous = ctx.theme;
    ctx.theme = theme;
    if ctx.root.style.gap == previous.gap {
        ctx.root.style.gap = ctx.theme.gap;
    }
    if !fonts {
        return;
    }
    let load = |ctx: &mut Context, path: &std::path::Path| {
        std::fs::read(path).is_ok_and(|data| {
            ctx.set_fonts(&[
                &data,
                include_bytes!("../../../assets/fonts/NotoSans.ttf"),
                include_bytes!("../../../assets/fonts/NotoSansArabic.ttf"),
            ])
            .is_ok()
        })
    };
    #[cfg(target_os = "windows")]
    if let Some(root) = std::env::var_os("WINDIR") {
        let folder = std::path::PathBuf::from(root).join("Fonts");
        for name in ["SegUIVar.ttf", "segoeui.ttf"] {
            if load(ctx, &folder.join(name)) {
                return;
            }
        }
    }
    #[cfg(target_os = "linux")]
    if let Some(path) = linux::font_path()
        && load(ctx, &path)
    {
        return;
    }
    let paths: &[&str] = if cfg!(target_os = "android") {
        &[
            "/system/fonts/Roboto-Regular.ttf",
            "/system/fonts/RobotoStatic-Regular.ttf",
        ]
    } else if cfg!(target_vendor = "apple") {
        &[
            "/System/Library/Fonts/SFNS.ttf",
            "/System/Library/Fonts/CoreUI/SFUI.ttf",
            "/System/Library/Fonts/Helvetica.ttc",
        ]
    } else if cfg!(target_os = "linux") {
        &[
            "/usr/share/fonts/truetype/ubuntu/Ubuntu-R.ttf",
            "/usr/share/fonts/cantarell/Cantarell-Regular.otf",
            "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",
        ]
    } else {
        &[]
    };
    for path in paths {
        if load(ctx, path.as_ref()) {
            break;
        }
    }
}

#[cfg(not(any(target_os = "android", target_os = "ios")))]
#[derive(Default)]
pub(crate) struct Metrics {
    system: sysinfo::System,
    last: Option<std::time::Instant>,
    gpu_ms: f64,
    serial: u64,
}
#[cfg(not(any(target_os = "android", target_os = "ios")))]
impl Metrics {
    pub fn sample(&mut self, ctx: &mut Context, timing: Option<zest_gpu::GpuTimings>) {
        use sysinfo::*;
        if let Some(t) = timing
            && self.serial != t.serial
        {
            self.serial = t.serial;
            self.gpu_ms += t.draw_ms + t.upload_ms.unwrap_or(0.);
        }
        let now = std::time::Instant::now();
        let elapsed = self.last.map(|last| now.duration_since(last).as_secs_f64());
        if elapsed.is_some_and(|s| s < 0.5) {
            return;
        }
        self.last = Some(now);
        let stats = &mut ctx.inspector_mut().performance;
        if let Some(s) = elapsed
            && timing.is_some()
        {
            stats.gpu_percent = Some((self.gpu_ms / (s * 10.)).clamp(0., 100.) as f32);
        }
        self.gpu_ms = 0.;
        let Ok(pid) = get_current_pid() else {
            return;
        };
        self.system.refresh_processes_specifics(
            ProcessesToUpdate::Some(&[pid]),
            true,
            ProcessRefreshKind::nothing().with_cpu().with_memory(),
        );
        if let Some(p) = self.system.process(pid) {
            if elapsed.is_some() {
                stats.cpu_percent = Some(
                    p.cpu_usage()
                        / std::thread::available_parallelism().map_or(1, usize::from) as f32,
                );
            }
            stats.memory_bytes = Some(p.memory());
        }
    }
}
