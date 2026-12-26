//! Zest provides a headless ECS scene and an optional wgpu renderer
//! behind the `gpu` feature. The `text` feature adds a window-independent Unicode
//! editing model; `text-raster` adds explicit-font paragraph rasterization.
//! The optional `layout` feature adds retained headless Flexbox and Grid layout.
//! `layout-text` connects shaped paragraph measurement to layout leaves.
//! Enable `widgets` for immediate controls, themes, input and painted frames.
//! `desktop`, `android` and `ios` add native event loops on the corresponding
//! platforms. `extras` adds optional editor controls.
//!
//! ```
//! use zest::geometry::{Logical, Point, Rect, ScaleFactor};
//! let scale = ScaleFactor::new(1.25)?;
//! let bounds = Rect::<Logical>::from_xywh(0.0, 0.0, 100.0, 40.0);
//! assert!(bounds.contains(Point::<Logical>::new(10.0, 5.0)));
//! let physical = bounds.to_physical(scale);
//! assert_eq!(physical.size.width, 125.0);
//! # Ok::<(), zest::geometry::InvalidScaleFactor>(())
//! ```
#![cfg_attr(feature = "desktop", doc = include_str!("../docs/widgets.md"))]
#![cfg_attr(feature = "widgets", doc = include_str!("../docs/devtools.md"))]
#![cfg_attr(feature = "extras", doc = include_str!("../docs/extras.md"))]
#![cfg_attr(feature = "theme-files", doc = include_str!("../docs/themes.md"))]
#![cfg_attr(feature = "paths", doc = include_str!("../docs/paths.md"))]
#![cfg_attr(feature = "accessibility", doc = include_str!("../docs/accessibility.md"))]
pub use zest_core::commands;
pub use zest_core::event;
pub use zest_core::geometry;
pub use zest_core::input;
pub use zest_core::resource;
pub use zest_core::semantics;
pub use zest_core::{
    FocusDirection, NodeKind, PaintInvalidation, ReconcileError, Scene, SceneStats, ScopedKey,
    StructureRevision, Ui, UpdateStats, WidgetId, WidgetState,
};
#[cfg(feature = "extras")]
pub use zest_extras as extras;
#[cfg(feature = "gpu")]
pub use zest_gpu as gpu;
#[cfg(feature = "layout")]
pub use zest_layout as layout;
pub use zest_paint as paint;
#[cfg(feature = "desktop")]
pub use zest_platform as desktop;
#[cfg(all(feature = "android", target_os = "android"))]
pub use zest_platform::android;
#[cfg(all(feature = "ios", target_os = "ios"))]
pub use zest_platform::ios;
#[cfg(feature = "desktop")]
pub use zest_platform::{run, run_windows, run_with};
#[cfg(feature = "text")]
pub use zest_text as text;
#[cfg(feature = "widgets")]
pub use zest_widgets as widgets;

/// Immediate-mode UI. The low-level scene builder is still available at `zest::Ui`.
#[cfg(feature = "widgets")]
pub mod prelude {
    #[cfg(feature = "desktop")]
    pub use zest_platform::{
        DesktopWindow, PlatformStyle, WindowOptions, run, run_windows, run_with,
    };
    pub use zest_widgets::prelude::*;
}
