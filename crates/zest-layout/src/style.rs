use zest_core::geometry::{Logical, Point, Size};

/// Dimensions use logical pixels; percentage values are fractions (0.5 = 50%).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Length {
    /// Use the sizing rules of the parent layout.
    #[default]
    Auto,
    /// A fixed number of logical pixels.
    Px(f32),
    /// Fraction of the containing dimension.
    Percent(f32),
}
/// Main direction of a flex container.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Axis {
    /// Lay out items horizontally.
    Row,
    /// Lay out items vertically.
    #[default]
    Column,
}
/// Placement of children along the cross axis.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Align {
    /// Align to the leading edge.
    Start,
    /// Center in the available space.
    Center,
    /// Align to the trailing edge.
    End,
    /// Stretch auto-sized children within their size constraints.
    #[default]
    Stretch,
}
/// Distribution of free space along the main axis.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Justify {
    /// Pack children at the start.
    #[default]
    Start,
    /// Center the group of children.
    Center,
    /// Pack children at the end.
    End,
    /// Distribute spare space evenly between children.
    SpaceBetween,
}
/// Spacing around a box in logical pixels, one value per physical side.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Edges {
    /// Left edge.
    pub left: f32,
    /// Right edge.
    pub right: f32,
    /// Top edge.
    pub top: f32,
    /// Bottom edge.
    pub bottom: f32,
}
impl Edges {
    /// The same spacing on every side.
    pub const fn all(value: f32) -> Self {
        Self::xy(value, value)
    }

    /// Symmetric horizontal (left/right) and vertical (top/bottom) spacing.
    pub const fn xy(horizontal: f32, vertical: f32) -> Self {
        Self {
            left: horizontal,
            right: horizontal,
            top: vertical,
            bottom: vertical,
        }
    }
}

/// A CSS grid track. Percentages use fractions of available space.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Track {
    /// Resolve using the intrinsic sizes of the grid items.
    Auto,
    /// A fixed track size in logical pixels.
    Px(f32),
    /// A fraction of the corresponding dimension of the grid.
    Percent(f32),
    /// A weighted share of space remaining after other tracks and gaps.
    Fr(f32),
}

/// Explicit grid tracks. Other tracks are generated automatically as needed.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Grid {
    /// Column widths in declaration order.
    pub columns: &'static [Track],
    /// Row heights in declaration order.
    pub rows: &'static [Track],
}

/// CSS line numbers start at one. Zero requests automatic placement.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct GridCell {
    /// Starting column line.
    pub column: i16,
    /// Starting row line.
    pub row: i16,
    /// Number of columns to span, or zero for automatic placement.
    pub columns: u16,
    /// Number of rows to span, or zero for automatic placement.
    pub rows: u16,
}

/// Flexbox or grid style. Sizes, gap, padding and margins must be nonnegative
/// and finite. Minimum sizes default to zero and maximum sizes to unbounded.
/// Leaves use caller-provided intrinsic content sizes when their dimensions
/// are auto. Containers measure their children.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Style {
    /// Paint and input transformation around this widget's center. Layout
    /// dimensions are unchanged. Children inherit the composed matrix.
    pub transform: zest_core::geometry::Affine<Logical, Logical>,
    /// Enable grid layout for this node's children. Defaults to Flexbox.
    pub grid: Option<Grid>,
    /// Placement of this node in a grid parent.
    pub cell: GridCell,
    /// Main axis when laying out flex children.
    pub axis: Axis,
    /// Allow a row or column to wrap onto additional lines.
    pub wrap: bool,
    /// An explicit top-left offset takes this item out of normal flex flow.
    /// Relative to the parent, in logical coordinates. Negative offsets are allowed.
    pub absolute: Option<Point<Logical>>,
    /// Preferred width including padding, excluding margins.
    pub width: Length,
    /// Preferred height including padding, excluding margins.
    pub height: Length,
    /// Minimum border-box dimensions. A minimum takes precedence over a
    /// smaller maximum on the same axis.
    pub min_size: Size<Logical>,
    /// Upper width limit. [Length::Auto] leaves the width unrestricted.
    pub max_width: Length,
    /// Upper height limit. [Length::Auto] leaves the height unrestricted.
    pub max_height: Length,
    /// Natural content size of an unmeasured leaf before adding padding.
    pub intrinsic_size: Size<Logical>,
    /// Space between adjacent items or tracks on both axes.
    pub gap: f32,
    /// Space between the border box and its contents.
    pub padding: Edges,
    /// Space outside the border box, excluded from painting and hit testing.
    pub margin: Edges,
    /// Flex grow factor, zero by default.
    pub grow: f32,
    /// Flex shrink factor, one by default.
    pub shrink: f32,
    /// Alignment of children on the cross axis.
    pub align: Align,
    /// Distribution of free space on the main axis.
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
            max_width: Length::Auto,
            max_height: Length::Auto,
            intrinsic_size: Size::new(0.0, 0.0),
            gap: 0.0,
            padding: Edges::default(),
            margin: Edges::default(),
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
            transform: zest_core::geometry::Affine::IDENTITY,
            clip_children: false,
            clip_radius: 0.0,
            scroll_offset: Point::new(0.0, 0.0),
            ..self
        } == Self {
            transform: zest_core::geometry::Affine::IDENTITY,
            clip_children: false,
            clip_radius: 0.0,
            scroll_offset: Point::new(0.0, 0.0),
            ..other
        }
    }
    /// The first invalid style field, if any, before geometry computation.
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
        for (field, length) in [
            ("width", self.width),
            ("height", self.height),
            ("max_width", self.max_width),
            ("max_height", self.max_height),
        ] {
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
            ("margin.left", self.margin.left),
            ("margin.right", self.margin.right),
            ("margin.top", self.margin.top),
            ("margin.bottom", self.margin.bottom),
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
        let maximum = |length| match length {
            Length::Auto => LengthPercentageAuto::auto(),
            Length::Px(value) => LengthPercentageAuto::length(value),
            Length::Percent(value) => LengthPercentageAuto::percent(value),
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
            max_size: Size {
                width: maximum(self.max_width),
                height: maximum(self.max_height),
            },
            margin: Rect {
                left: LengthPercentageAuto::length(self.margin.left),
                right: LengthPercentageAuto::length(self.margin.right),
                top: LengthPercentageAuto::length(self.margin.top),
                bottom: LengthPercentageAuto::length(self.margin.bottom),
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
