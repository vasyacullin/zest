use zest_core::geometry::{Logical, Point, Size};

/// Dimensions use logical pixels; percentage values are fractions (0.5 = 50%).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Length {
    #[default]
    Auto,
    Px(f32),
    Percent(f32),
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Axis {
    Row,
    #[default]
    Column,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Align {
    Start,
    Center,
    End,
    #[default]
    Stretch,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Justify {
    #[default]
    Start,
    Center,
    End,
    SpaceBetween,
}
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Edges {
    pub left: f32,
    pub right: f32,
    pub top: f32,
    pub bottom: f32,
}
impl Edges {
    pub const fn all(value: f32) -> Self {
        Self {
            left: value,
            right: value,
            top: value,
            bottom: value,
        }
    }
}

/// A CSS grid track. Percentages use fractions of available space.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Track {
    Auto,
    Px(f32),
    Percent(f32),
    Fr(f32),
}

#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Grid {
    pub columns: &'static [Track],
    pub rows: &'static [Track],
}

/// CSS line numbers start at one. Zero requests automatic placement.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct GridCell {
    pub column: i16,
    pub row: i16,
    pub columns: u16,
    pub rows: u16,
}

/// Flexbox or grid style. Sizes, gap and padding must be nonnegative
/// and finite. Minimum sizes default to zero; leaves use caller-provided
/// intrinsic content sizes when their dimensions are auto. Containers measure
/// their children instead. Text/font measurement remains the caller's job.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Style {
    /// Paint and input transformation around this widget's center. Layout
    /// dimensions are unchanged. Children inherit the composed matrix.
    pub transform: zest_core::geometry::Affine<Logical, Logical>,
    pub grid: Option<Grid>,
    pub cell: GridCell,
    pub axis: Axis,
    /// Allow a row or column to wrap onto additional lines.
    pub wrap: bool,
    /// An explicit top-left offset takes this item out of normal flex flow.
    /// Relative to the parent, in logical coordinates. Negative offsets are allowed.
    pub absolute: Option<Point<Logical>>,
    pub width: Length,
    pub height: Length,
    pub min_size: Size<Logical>,
    pub intrinsic_size: Size<Logical>,
    pub gap: f32,
    pub padding: Edges,
    pub grow: f32,
    pub shrink: f32,
    pub align: Align,
    pub justify: Justify,
    /// Clip descendants to this node's border bounds. Does not change layout or
    /// clip this node's own paint; viewport/ancestor clips still apply to it.
    pub clip_children: bool,
    /// Corner radius in logical pixels for child clipping and pointer hits.
    /// Zero keeps rectangular clips. Ignored when clipping is disabled.
    pub clip_radius: f32,
    /// Requested positive content scroll in logical pixels. Applied to children
    /// only when `clip_children` is true, clamped to the computed scroll range.
    pub scroll_offset: Point<Logical>,
}
impl Default for Style {
    fn default() -> Self {
        Self {
            grid: None,
            cell: GridCell::default(),
            transform: zest_core::geometry::Affine::IDENTITY,
            axis: Axis::Column,
            wrap: false,
            absolute: None,
            width: Length::Auto,
            height: Length::Auto,
            min_size: Size::new(0.0, 0.0),
            intrinsic_size: Size::new(0.0, 0.0),
            gap: 0.0,
            padding: Edges::default(),
            grow: 0.0,
            shrink: 1.0,
            align: Align::Stretch,
            justify: Justify::Start,
            clip_children: false,
            clip_radius: 0.0,
            scroll_offset: Point::new(0.0, 0.0),
        }
    }
}
pub(crate) fn valid_size(size: Size<Logical>) -> bool {
    [size.width, size.height]
        .into_iter()
        .all(|value| value.is_finite() && value >= 0.0 && value <= f64::from(f32::MAX))
}
impl Style {
    pub(crate) fn same_layout(self, other: Self) -> bool {
        Self {
            clip_children: false,
            clip_radius: 0.0,
            scroll_offset: Point::new(0.0, 0.0),
            ..self
        } == Self {
            clip_children: false,
            clip_radius: 0.0,
            scroll_offset: Point::new(0.0, 0.0),
            ..other
        }
    }
    pub fn invalid_field(self) -> Option<&'static str> {
        if self.transform.inverse().is_none() {
            return Some("transform");
        }
        if let Some(grid) = self.grid
            && (grid.columns.len().max(grid.rows.len()) > 4096
                || grid.columns.iter().chain(grid.rows).any(|t| match *t {
                    Track::Auto => false,
                    Track::Px(n) | Track::Fr(n) | Track::Percent(n) => !n.is_finite() || n < 0.,
                }))
        {
            return Some("grid");
        }
        if self
            .cell
            .column
            .unsigned_abs()
            .max(self.cell.row.unsigned_abs())
            .max(self.cell.columns)
            .max(self.cell.rows)
            > 4096
        {
            return Some("cell");
        }
        if let Some(point) = self.absolute
            && [point.x, point.y].iter().any(|n| !(*n as f32).is_finite())
        {
            return Some("absolute");
        }
        for (field, value) in [
            ("scroll_offset.x", self.scroll_offset.x),
            ("scroll_offset.y", self.scroll_offset.y),
        ] {
            if !value.is_finite() || value < 0.0 {
                return Some(field);
            }
        }
        for (field, length) in [("width", self.width), ("height", self.height)] {
            match length {
                Length::Auto => {}
                Length::Px(value) | Length::Percent(value) if !value.is_finite() || value < 0.0 => {
                    return Some(field);
                }
                _ => {}
            }
        }
        for (field, value) in [
            ("gap", self.gap),
            ("clip_radius", self.clip_radius),
            ("padding.left", self.padding.left),
            ("padding.right", self.padding.right),
            ("padding.top", self.padding.top),
            ("padding.bottom", self.padding.bottom),
            ("grow", self.grow),
            ("shrink", self.shrink),
        ] {
            if !value.is_finite() || value < 0.0 {
                return Some(field);
            }
        }
        if !valid_size(self.min_size) {
            return Some("min_size");
        }
        if !valid_size(self.intrinsic_size) {
            return Some("intrinsic_size");
        }
        None
    }
    pub(crate) fn taffy(self) -> taffy::Style {
        use taffy::{
            AlignItems, Dimension, FlexDirection, JustifyContent, LengthPercentage,
            LengthPercentageAuto, Rect, Size,
        };
        let dimension = |length| match length {
            Length::Auto => Dimension::auto(),
            Length::Px(value) => Dimension::length(value),
            Length::Percent(value) => Dimension::percent(value),
        };
        use taffy::prelude::{auto, fr, length, line, percent, span};
        let tracks = |list: &[Track]| {
            list.iter()
                .map(|t| match *t {
                    Track::Auto => auto(),
                    Track::Px(n) => length(n),
                    Track::Percent(n) => percent(n),
                    Track::Fr(n) => fr(n),
                })
                .collect()
        };
        let placement = |start: i16, count: u16| taffy::Line {
            start: if start == 0 { auto() } else { line(start) },
            end: if count == 0 { auto() } else { span(count) },
        };
        let grid = self.grid.unwrap_or_default();
        taffy::Style {
            display: if self.grid.is_some() {
                taffy::Display::Grid
            } else {
                taffy::Display::Flex
            },
            grid_template_columns: tracks(grid.columns),
            grid_template_rows: tracks(grid.rows),
            grid_column: placement(self.cell.column, self.cell.columns),
            grid_row: placement(self.cell.row, self.cell.rows),
            flex_wrap: if self.wrap {
                taffy::FlexWrap::Wrap
            } else {
                taffy::FlexWrap::NoWrap
            },
            position: if self.absolute.is_some() {
                taffy::Position::Absolute
            } else {
                taffy::Position::Relative
            },
            inset: self.absolute.map_or_else(
                || <taffy::Style>::default().inset,
                |p| Rect {
                    left: LengthPercentageAuto::length(p.x as f32),
                    top: LengthPercentageAuto::length(p.y as f32),
                    right: LengthPercentageAuto::auto(),
                    bottom: LengthPercentageAuto::auto(),
                },
            ),
            size: Size {
                width: dimension(self.width),
                height: dimension(self.height),
            },
            min_size: Size {
                width: LengthPercentageAuto::length(self.min_size.width as f32),
                height: LengthPercentageAuto::length(self.min_size.height as f32),
            },
            flex_direction: match self.axis {
                Axis::Row => FlexDirection::Row,
                Axis::Column => FlexDirection::Column,
            },
            flex_grow: self.grow,
            flex_shrink: self.shrink,
            gap: Size {
                width: LengthPercentage::length(self.gap),
                height: LengthPercentage::length(self.gap),
            },
            padding: Rect {
                left: LengthPercentage::length(self.padding.left),
                right: LengthPercentage::length(self.padding.right),
                top: LengthPercentage::length(self.padding.top),
                bottom: LengthPercentage::length(self.padding.bottom),
            },
            align_items: match self.align {
                Align::Start => AlignItems::START,
                Align::Center => AlignItems::CENTER,
                Align::End => AlignItems::END,
                Align::Stretch => AlignItems::STRETCH,
            },
            justify_content: match self.justify {
                Justify::Start => JustifyContent::START,
                Justify::Center => JustifyContent::CENTER,
                Justify::End => JustifyContent::END,
                Justify::SpaceBetween => JustifyContent::SPACE_BETWEEN,
            },
            ..Default::default()
        }
    }
}
