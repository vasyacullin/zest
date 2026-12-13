//! Immediate UI with retained focus, scrolling, layout and paragraph caches.
//! One [Context] owns one scene. A host sends logical [Event]s and calls
//! [Context::frame] to produce window-independent paint and texture data.
//! Application data is borrowed only during the UI closure.
mod background;
mod canvas;
mod color_picker;
mod context;
mod controls;
mod editor;
mod image;
mod input;
mod list;
mod motion;
mod paint;
mod popup;
mod shortcut;
pub mod testing;
mod text;
mod theme;
#[cfg(feature = "theme-files")]
mod theme_file;
mod ui;

pub use background::{AsyncResource, LoadRequest, LoadState, RepaintSignal};
pub use canvas::{CanvasProjection, CanvasView};
pub use color_picker::ColorPicker;
pub use context::EditorSnapshot;
pub use context::{Context, Frame, FrameInput, FrameStats, UiError};
pub use controls::{Button, ButtonStyle, Icon, Label, ProgressBar, Slider, SliderInfo};
pub use editor::TextEdit;
pub use image::{Image, ImageData, ImageFilter, ImageFit, InvalidImage, Texture};
pub use input::{Cursor, Event, Key, Modifiers, TouchPhase};
pub use list::{ListAnchor, ListLayout, ListRange};
pub use motion::Transition;
pub use popup::{ComboBox, MenuItem};
pub use shortcut::Shortcut;
pub use text::CanvasText;
pub use theme::{Color, Font, Palette, Theme};
#[cfg(feature = "theme-files")]
pub use theme_file::{ThemeError, ThemeWatcher};
pub use ui::{CanvasInfo, Panel, Response, Ui, Widget};
pub use zest_core::geometry::{
    Affine, Canvas, CanvasTransform, Logical, Point, Rect, ScaleFactor, Size,
};
pub use zest_core::{WidgetId, WidgetState};
pub use zest_layout::{Align, Axis, Edges, Justify, Length, Style};

pub mod prelude {
    pub use crate::Cursor;
    #[cfg(feature = "theme-files")]
    pub use crate::ThemeWatcher;
    pub use crate::{
        Affine, Align, Axis, Button, ButtonStyle, Canvas, CanvasInfo, CanvasProjection, CanvasText,
        CanvasTransform, CanvasView, Color, ColorPicker, Context, Edges, Event, Font, Frame,
        FrameInput, Image, ImageData, ImageFilter, ImageFit, Justify, Key, Label, Length,
        ListLayout, Logical, Modifiers, Panel, Point, ProgressBar, Rect, Response, ScaleFactor,
        Size, Slider, SliderInfo, Style, TextEdit, Theme, TouchPhase, Transition, Ui, UiError,
        Widget, WidgetId,
    };
    pub use crate::{
        AsyncResource, ComboBox, ListAnchor, ListRange, LoadState, MenuItem, RepaintSignal,
        Shortcut,
    };
    pub use zest_core::semantics::{SemanticProperties, SemanticRole, SemanticValue};
    #[cfg(feature = "paths")]
    pub use zest_paint::path::PathMesh;
    pub use zest_paint::{
        Line, LinearGradient, PaintError, Painter, Quad, RoundedClip, RoundedRect, Shadow,
        SrgbGradient, Triangle,
    };
    pub use zest_text::TextBuffer;
}
