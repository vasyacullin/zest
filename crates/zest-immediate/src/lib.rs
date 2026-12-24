//! Встраиваемые окна ZEST для приложений с собственным циклом winit и проходом wgpu.
mod context;
mod controls;
mod draw;
mod fonts;
mod input;
mod layout;
mod menu;
mod popup;
mod render;
mod scroll;
mod slider;
mod style;
mod text;
mod texture_registration;
mod windows;
pub use context::*;
pub use controls::*;
pub use draw::*;
pub use fonts::*;
pub use input::*;
pub use layout::*;
pub use render::*;
pub use slider::*;
pub use style::*;
pub use text::*;
pub use texture_registration::TextureRegistration;
pub use windows::*;
pub use zest_paint::{Layer, PaintError};

use zest_core::geometry::{Logical, Point, Rect};
type V = [f32; 2];
type Color = [f32; 4];
type Bounds = Rect<Logical>;
fn rect(a: V, b: V) -> Bounds {
    Rect::from_xywh(
        a[0].into(),
        a[1].into(),
        (b[0] - a[0]).into(),
        (b[1] - a[1]).into(),
    )
}
fn point(a: V) -> Point<Logical> {
    Point::new(a[0].into(), a[1].into())
}
fn add(a: V, b: V) -> V {
    [a[0] + b[0], a[1] + b[1]]
}
fn sub(a: V, b: V) -> V {
    [a[0] - b[0], a[1] - b[1]]
}
fn label(s: &str) -> &str {
    s.split_once("##").map_or(s, |(name, _)| name)
}
