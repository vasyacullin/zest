use super::*;
use parley::{FontFamilyName, StyleProperty};

/// Logical font size and physical pixels per logical unit, independent of width.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ShapeOptions {
    /// Positive logical font size up to 256. Scaling must yield 1 to 512 pixels.
    pub font_size: f32,
    /// Physical pixels per logical unit, greater than zero and at most 8.
    pub scale: f32,
}
impl Default for ShapeOptions {
    fn default() -> Self {
        Self {
            font_size: 20.0,
            scale: 1.0,
        }
    }
}
impl ShapeOptions {
    pub(super) fn validate(self) -> Result<(), RasterError> {
        if !self.font_size.is_finite()
            || !(0.0..=256.0).contains(&self.font_size)
            || self.font_size == 0.0
            || !self.scale.is_finite()
            || self.scale <= 0.0
            || self.scale > 8.0
            || self.font_size * self.scale > 512.0
            || self.font_size * self.scale < 1.0
        {
            return Err(RasterError::InvalidOptions);
        }
        Ok(())
    }
}
/// Line-breaking constraint for measuring or reflowing [`ShapedText`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum MeasureWidth {
    /// Break at every permitted line break, preserving unbreakable segments.
    MinContent,
    /// Only explicit hard line breaks constrain line width.
    MaxContent,
    /// A finite nonnegative logical width; zero is a valid measurement constraint.
    Definite(f32),
}

impl MeasureWidth {
    fn physical(self, scale: f32) -> Result<Option<f32>, RasterError> {
        match self {
            Self::MinContent => Ok(Some(0.0)),
            Self::MaxContent => Ok(None),
            Self::Definite(width)
                if width.is_finite() && width >= 0.0 && (width * scale).is_finite() =>
            {
                Ok(Some(width * scale))
            }
            _ => Err(RasterError::InvalidOptions),
        }
    }
}

impl ParagraphLayout {
    pub(super) fn new(
        text: String,
        mut layout: Layout<()>,
        scale: f32,
        width: Option<f32>,
    ) -> Result<Self, RasterError> {
        layout.break_all_lines(width);
        layout.align(Alignment::Start, AlignmentOptions::default());
        if !layout.width().is_finite()
            || !layout.height().is_finite()
            || !layout.full_width().is_finite()
        {
            return Err(RasterError::LayoutTooLarge);
        }
        Ok(Self {
            identity: Arc::new(()),
            text,
            layout,
            scale,
            ink: (0.0, 0.0),
            extent: Default::default(),
        })
    }
}
/// Typographic dimensions of a shaped string after applying a [`MeasureWidth`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TextMeasurement {
    /// Logical typographic width including trailing whitespace, excluding ink overhangs.
    pub width: f32,
    /// Combined height of the displayed lines in logical units.
    pub height: f32,
    /// Number of displayed lines after wrapping.
    pub lines: usize,
}
/// Immutable font-resolved glyph shaping. Measurement reflows a copy of the
/// layout without reshaping or producing glyph masks/bitmaps. Retains its font
/// data; registering more fallback fonts does not alter an existing shape.
pub struct ShapedText {
    pub(super) text: String,
    pub(super) layout: Layout<()>,
    pub(super) scale: f32,
}
impl ShapedText {
    /// Borrow the original UTF-8 input before line breaking.
    pub fn text(&self) -> &str {
        &self.text
    }
    /// Return the physical pixels per logical unit used when shaping.
    pub fn scale(&self) -> f32 {
        self.scale
    }
    /// Retain geometry for scrolling and editing independently of pixel
    /// allocation. Use [Rasterizer::rasterize_region] to paint just one tile.
    pub fn reflow(&self, width: MeasureWidth) -> Result<ParagraphLayout, RasterError> {
        ParagraphLayout::new(
            self.text.clone(),
            self.layout.clone(),
            self.scale,
            width.physical(self.scale)?,
        )
    }
    /// Measure at an intrinsic or definite width without allocating a bitmap.
    /// A definite width can be zero. An unbreakable segment may exceed the constraint.
    pub fn measure(&self, width: MeasureWidth) -> Result<TextMeasurement, RasterError> {
        let width = width.physical(self.scale)?;
        let mut layout = self.layout.clone();
        layout.break_all_lines(width);
        layout.align(Alignment::Start, AlignmentOptions::default());
        let measurement = TextMeasurement {
            width: layout.full_width() / self.scale,
            height: layout.height() / self.scale,
            lines: layout.len(),
        };
        if !measurement.width.is_finite()
            || !measurement.height.is_finite()
            || measurement.width < 0.0
            || measurement.height < 0.0
        {
            return Err(RasterError::LayoutTooLarge);
        }
        Ok(measurement)
    }
}
impl Rasterizer {
    /// Shapes at most 64 KiB of UTF-8 using the same explicit fonts and options
    /// as paragraph rasterization. No bitmap dimension/pixel budget is consumed.
    pub fn shape(
        &mut self,
        text: &str,
        families: &[&str],
        options: ShapeOptions,
    ) -> Result<ShapedText, RasterError> {
        self.shape_weighted(text, families, options, 400)
    }

    /// Shape with an explicit OpenType weight. Variable fonts use the
    /// corresponding axis, static families use the nearest matching face.
    pub fn shape_weighted(
        &mut self,
        text: &str,
        families: &[&str],
        options: ShapeOptions,
        weight: u16,
    ) -> Result<ShapedText, RasterError> {
        options.validate()?;
        if !(1..=1000).contains(&weight) {
            return Err(RasterError::InvalidOptions);
        }
        if text.len() > MAX_TEXT_BYTES {
            return Err(RasterError::InputTooLarge);
        }
        if families.is_empty() || families.len() > 32 {
            return Err(RasterError::InvalidOptions);
        }
        for name in families {
            if self.fonts.collection.family_id(name).is_none() {
                return Err(RasterError::UnknownFamily((*name).to_owned()));
            }
        }
        let names: Vec<_> = families
            .iter()
            .map(|name| FontFamilyName::named(name))
            .collect();
        let mut builder = self
            .layout
            .ranged_builder(&mut self.fonts, text, options.scale, false);
        builder.push_default(StyleProperty::FontSize(options.font_size));
        builder.push_default(StyleProperty::FontWeight(parley::FontWeight::new(
            f32::from(weight),
        )));
        builder.push_default(names.as_slice());
        Ok(ShapedText {
            text: text.to_owned(),
            layout: builder.build(text),
            scale: options.scale,
        })
    }
}

#[cfg(test)]
mod tests;
