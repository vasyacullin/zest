//! Immediate UI with retained focus, scrolling, layout and paragraph caches.
//! One [Context] owns one scene. A host sends logical [Event]s and calls
//! [Context::frame] to produce window-independent paint and texture data.
//! Application data is borrowed only during the UI closure.
mod background;
mod canvas;
mod color_picker;
mod context;
mod devtools;
pub use devtools::{Inspector, PerformanceSample, Recording};
mod code;
mod controls;
pub use code::CodeEditor;
#[cfg(feature = "images")]
mod decode;
mod editor;
mod gradient_editor;
mod image;
#[cfg(feature = "theme-files")]
mod theme_editor;
#[cfg(feature = "theme-files")]
pub use theme_editor::ThemeEditor;
mod input;
mod inspect;
pub use inspect::Inspect;
pub use zest_derive::Inspect;
mod list;
mod motion;
mod paint;
mod popup;
mod segmented;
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
pub use controls::{Button, ButtonStyle, CheckState, Icon, Label, ProgressBar, Slider, SliderInfo};
pub use editor::TextEdit;
pub use gradient_editor::GradientEditor;
pub use image::{Image, ImageData, ImageFilter, ImageFit, InvalidImage, Texture};
pub use input::{Cursor, Event, Key, Modifiers, TouchPhase};
pub use list::{ListAnchor, ListLayout, ListRange};
pub use motion::Transition;
pub use popup::{ComboBox, MenuItem};
pub use shortcut::Shortcut;
pub use text::CanvasText;
pub use theme::{Color, Components, ControlStyle, Font, Palette, Theme};
#[cfg(feature = "theme-files")]
pub use theme_file::{ThemeError, ThemeWatcher};
pub use ui::{CanvasInfo, Panel, Response, Ui, Widget, WindowCommands};
pub use zest_core::geometry::{
    Affine, Canvas, CanvasTransform, Logical, Point, Rect, ScaleFactor, Size,
};
pub use zest_core::{WidgetId, WidgetState};
pub use zest_layout::{
    Align, Axis, Edges, Grid, GridCell, Justify, LayoutBox, LayoutSnapshot, Length, Style, Track,
};

/// Common controls, layout types, events and paint primitives for widget code.
pub mod prelude {
    pub use crate::{
        Affine, Align, Axis, Button, ButtonStyle, Canvas, CanvasInfo, CanvasProjection, CanvasText,
        CanvasTransform, CanvasView, CheckState, Color, ColorPicker, Context, ControlStyle, Edges,
        Event, Font, Frame, FrameInput, GradientEditor, Image, ImageData, ImageFilter, ImageFit,
        Justify, Key, Label, Length, ListLayout, Logical, Modifiers, Panel, Point, ProgressBar,
        Rect, Response, ScaleFactor, Size, Slider, SliderInfo, Style, TextEdit, Theme, TouchPhase,
        Transition, Ui, UiError, Widget, WidgetId,
    };
    pub use crate::{
        AsyncResource, ComboBox, ListAnchor, ListRange, LoadState, MenuItem, RepaintSignal,
        Shortcut,
    };
    pub use crate::{CodeEditor, Cursor, Grid, GridCell, Inspect, Track};
    #[cfg(feature = "theme-files")]
    pub use crate::{ThemeEditor, ThemeWatcher};
    pub use zest_core::semantics::{SemanticProperties, SemanticRole, SemanticValue};
    #[cfg(feature = "paths")]
    pub use zest_paint::path::PathMesh;
    pub use zest_paint::{
        Gradient, GradientKind, GradientSpread, GradientStop, Layer, Line, LinearGradient,
        PaintError, Painter, Quad, RoundedClip, RoundedRect, Shadow, SrgbGradient, Triangle,
    };
    pub use zest_text::TextBuffer;
}
