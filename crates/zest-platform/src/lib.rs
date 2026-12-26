//! Native integration. Window events drive the same Context as headless hosts.
#[cfg(feature = "accessibility")]
pub mod accessibility;
mod app;
mod native;
pub use native::{apply_native_theme, native_theme};
#[cfg(any(target_os = "ios", test))]
mod insets;
mod keyboard;
#[cfg(any(target_os = "android", target_os = "ios", test))]
mod mobile;
#[cfg(all(feature = "shell", not(any(target_os = "android", target_os = "ios"))))]
pub mod shell;
pub use app::{DesktopWindow, PlatformStyle, WindowOptions, run, run_windows, run_with};
pub use winit::window::Icon as WindowIcon;
pub use zest_gpu::FrameRenderer;

#[cfg(target_os = "android")]
pub mod android;
#[cfg(target_os = "ios")]
pub mod ios;

/// Result of a host operation, including window, renderer and native service errors.
pub type Result<T = ()> = std::result::Result<T, Box<dyn std::error::Error>>;
