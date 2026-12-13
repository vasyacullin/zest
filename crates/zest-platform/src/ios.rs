//! Single-window iOS host. Call [run] on the main thread, before UIKit starts.
//! The event loop creates its Metal surface when the application resumes.
mod controls;
pub use crate::{FrameRenderer, Result, WindowOptions, run_with as run};
use objc2::{MainThreadMarker, available};
use objc2_foundation::{NSData, NSString};
use objc2_ui_kit::{UIApplication, UIPasteboard};
use std::time::{Duration, Instant};
use winit::window::Window;
use zest_widgets::Edges;

const TEXT_TYPE: &str = "public.utf8-plain-text";

#[allow(deprecated)]
pub(crate) fn appearance() -> Option<winit::window::Theme> {
    use objc2_ui_kit::{UIColor, UITraitCollection, UITraitEnvironment, UIUserInterfaceStyle};
    use winit::window::Theme;
    let window = UIApplication::sharedApplication(MainThreadMarker::new()?).keyWindow()?;
    let background = UIColor::systemBackgroundColor();
    let actual = background.resolvedColorWithTraitCollection(&window.traitCollection());
    let dark = UITraitCollection::traitCollectionWithUserInterfaceStyle(UIUserInterfaceStyle::Dark);
    Some(
        if actual == background.resolvedColorWithTraitCollection(&dark) {
            Theme::Dark
        } else {
            Theme::Light
        },
    )
}

pub(crate) fn copy(text: &str) -> bool {
    let Some(_) = MainThreadMarker::new() else {
        return false;
    };
    UIPasteboard::generalPasteboard().setData_forPasteboardType(
        &NSData::with_bytes(text.as_bytes()),
        &NSString::from_str(TEXT_TYPE),
    );
    true
}

pub(crate) fn paste() -> Option<String> {
    MainThreadMarker::new()?;
    let data =
        UIPasteboard::generalPasteboard().dataForPasteboardType(&NSString::from_str(TEXT_TYPE))?;
    String::from_utf8(data.to_vec()).ok()
}

// winit 0.30 uses the application lifecycle with one UIWindow and no
// UISceneDelegate. Query that window only on the UIKit main thread.
fn keyboard_height() -> Option<f64> {
    if !available!(ios = 15.0) {
        return None;
    }
    let app = UIApplication::sharedApplication(MainThreadMarker::new()?);
    #[allow(deprecated)]
    let window = app.keyWindow()?;
    let guide = window.keyboardLayoutGuide().layoutFrame();
    let bounds = window.bounds();
    // The docked guide may include the home indicator. A floating iPad
    // keyboard does not consume the entire bottom edge.
    if guide.size.width < bounds.size.width - 1. || guide.size.height <= 0. {
        return None;
    }
    Some((bounds.origin.y + bounds.size.height - guide.origin.y).clamp(0., bounds.size.height))
}

pub(crate) fn insets(window: &Window) -> Edges {
    let scale = window.scale_factor();
    // winit reports inner geometry in the safe area. Its touch coordinates
    // and the CAMetalLayer are relative to the full window.
    let outer = window.outer_size().to_logical::<f64>(scale);
    let inner = window.inner_size().to_logical::<f64>(scale);
    let (left, top) = match (window.inner_position(), window.outer_position()) {
        (Ok(start), Ok(origin)) => (
            (f64::from(start.x) - f64::from(origin.x)) / scale,
            (f64::from(start.y) - f64::from(origin.y)) / scale,
        ),
        _ => (0., 0.),
    };
    crate::insets::safe_edges(
        (outer.width, outer.height),
        (left, top, inner.width, inner.height),
        keyboard_height().unwrap_or_default(),
    )
}

#[derive(Default)]
pub(crate) struct Keyboard {
    pub(crate) controls: controls::Controls,
    check_until: Option<Instant>,
}

impl Keyboard {
    pub fn changed(&mut self) {
        self.check_until = Some(Instant::now() + Duration::from_millis(550));
    }

    pub fn next_check(&self, now: Instant, editing: bool) -> Option<Instant> {
        if self.check_until.is_some_and(|until| now < until) {
            Some(now + Duration::from_millis(50))
        } else {
            editing.then_some(now + Duration::from_millis(200))
        }
    }
}
