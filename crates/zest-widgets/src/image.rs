//! Immutable straight-alpha sRGB images, shared by widgets, canvases and frames.
use crate::{ui::Visual, *};
use std::{fmt, sync::Arc};
use zest_core::semantics::SemanticRole;
use zest_paint::{Image as PaintImage, ImageId, PaintError, Painter};
use zest_text::raster::RasterizedText;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct InvalidImage;

impl fmt::Display for InvalidImage {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(
            "an image requires nonzero dimensions and exactly width × height × 4 RGBA bytes",
        )
    }
}

impl std::error::Error for InvalidImage {}

/// How to sample CPU images between texel centers.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ImageFilter {
    /// Preserve individual texels for pixel art and color pickers.
    #[default]
    Nearest,
    /// Bilinear interpolation of premultiplied colors in linear light.
    Linear,
}

/// Owns tightly packed, top-to-bottom, straight-alpha sRGB pixels. Clone to
/// reuse its identity. Replacing the data produces a new identity, so an
/// earlier frame always resolves its original pixels.
#[derive(Clone)]
pub struct ImageData {
    id: ImageId,
    filter: ImageFilter,
    width: u32,
    height: u32,
    bytes: Arc<[u8]>,
}
impl ImageData {
    pub fn from_rgba8(
        width: u32,
        height: u32,
        rgba8: impl Into<Arc<[u8]>>,
    ) -> Result<Self, InvalidImage> {
        let bytes = rgba8.into();
        if width == 0
            || height == 0
            || (u64::from(width) * u64::from(height)).checked_mul(4) != Some(bytes.len() as u64)
        {
            return Err(InvalidImage);
        }
        Ok(Self {
            id: ImageId::standalone(),
            filter: ImageFilter::Nearest,
            width,
            height,
            bytes,
        })
    }
    pub fn width(&self) -> u32 {
        self.width
    }
    pub fn height(&self) -> u32 {
        self.height
    }
    /// Choose the sampler once when preparing an asset. Changing the filter
    /// gives it a new texture ID while sharing the original CPU bytes.
    #[must_use]
    pub fn with_filter(mut self, filter: ImageFilter) -> Self {
        if self.filter != filter {
            self.id = ImageId::standalone();
            self.filter = filter;
        }
        self
    }
    pub fn filter(&self) -> ImageFilter {
        self.filter
    }
    pub fn rgba8(&self) -> &[u8] {
        &self.bytes
    }
}

#[derive(Clone)]
pub enum Texture {
    Text(Arc<RasterizedText>),
    Image(ImageData),
}

impl Texture {
    pub fn width(&self) -> u32 {
        match self {
            Self::Text(t) => t.width,
            Self::Image(img) => img.width,
        }
    }
    pub fn height(&self) -> u32 {
        match self {
            Self::Text(t) => t.height,
            Self::Image(img) => img.height,
        }
    }
    pub fn rgba8(&self) -> &[u8] {
        match self {
            Self::Text(t) => &t.rgba8,
            Self::Image(img) => img.rgba8(),
        }
    }
    pub fn as_text(&self) -> Option<&RasterizedText> {
        match self {
            Self::Text(t) => Some(t),
            Self::Image(_) => None,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ImageFit {
    /// Place the complete image inside the bounds without distorting it.
    #[default]
    Contain,
    /// Crop the centered image to fill the bounds without distortion.
    Cover,
    Stretch,
}

#[derive(Clone, Copy)]
pub(crate) struct Picture {
    id: ImageId,
    premultiplied: bool,
    aspect: f64,
    fit: ImageFit,
    tint: Color,
    radius: f32,
}
impl Picture {
    pub fn paint(self, painter: &mut Painter<'_>, bounds: Rect<Logical>) -> Result<(), PaintError> {
        let mut image = PaintImage::new(self.id, bounds);
        image.premultiplied = self.premultiplied;
        image.tint = self.tint.linear();
        if self.fit != ImageFit::Stretch {
            let w = bounds.size.width;
            let h = bounds.size.height;
            let ratio = (w / self.aspect) / h;
            let by_width = if self.fit == ImageFit::Contain {
                ratio < 1.0
            } else {
                ratio > 1.0
            };
            let (width, height) = if by_width {
                (w, w / self.aspect)
            } else {
                (h * self.aspect, h)
            };
            image.bounds = Rect::from_xywh(
                bounds.origin.x + (w - width) * 0.5,
                bounds.origin.y + (h - height) * 0.5,
                width,
                height,
            );
        }
        // The painter is clipped to the widget. It adjusts UVs for Cover.
        if self.radius > 0.0 {
            let clip = if self.fit == ImageFit::Contain {
                image.bounds
            } else {
                bounds
            };
            painter.with_rounded_clip(clip, self.radius, |p| p.image(image))
        } else {
            painter.image(image)
        }
    }
}

/// An image with an accessible name. The default size is one logical unit per
/// source pixel. Use [Self::size] and [Self::fit] to choose a different box.
#[must_use]
pub struct Image<'a> {
    data: Option<&'a ImageData>,
    picture: Picture,
    name: String,
    width: f32,
    height: f32,
}

impl<'a> Image<'a> {
    pub fn new(data: &'a ImageData) -> Self {
        Self {
            data: Some(data),
            ..Self::from_texture(data.id, data.width, data.height)
        }
    }
    /// Use a texture handle provided by a host renderer. The dimensions are
    /// the natural image size, used to preserve the aspect ratio.
    pub fn from_texture(id: ImageId, width: u32, height: u32) -> Self {
        Self {
            data: None,
            name: String::new(),
            width: width as f32,
            height: height as f32,
            picture: Picture {
                id,
                premultiplied: false,
                aspect: f64::from(width) / f64::from(height),
                fit: ImageFit::Contain,
                tint: Color::WHITE,
                radius: 0.0,
            },
        }
    }
    pub fn alt(mut self, name: impl Into<String>) -> Self {
        self.name = name.into();
        self
    }
    pub fn fit(mut self, fit: ImageFit) -> Self {
        self.picture.fit = fit;
        self
    }
    pub fn tint(mut self, color: Color) -> Self {
        self.picture.tint = color;
        self
    }
    /// Use with [Self::from_texture] when the host already multiplied RGB
    /// by alpha in linear light. Tint is always supplied as straight color.
    pub fn premultiplied(mut self) -> Self {
        self.picture.premultiplied = true;
        self
    }
    /// Round the visible image, including when `Contain` leaves unused space.
    /// A radius of half the side of a square `Cover` image yields a circle.
    pub fn radius(mut self, radius: f32) -> Self {
        self.picture.radius = radius;
        self
    }
    pub fn size(mut self, width: f32, height: f32) -> Self {
        self.width = width;
        self.height = height;
        self
    }
    pub fn width(mut self, width: f32) -> Self {
        self.width = width;
        self.height = (f64::from(width) / self.picture.aspect) as f32;
        self
    }
}
impl Widget for Image<'_> {
    fn ui(self, ui: &mut Ui<'_>) -> Response {
        let response = ui.interact(SemanticRole::Image, &self.name);
        if !self.picture.radius.is_finite() || self.picture.radius < 0.0 {
            ui.build.error = Some(UiError::InvalidWidget(response.id.clone(), "image radius"));
            return response;
        }
        if !self.picture.aspect.is_finite() || self.picture.aspect <= 0.0 {
            ui.build.error = Some(UiError::InvalidWidget(
                response.id.clone(),
                "image dimensions",
            ));
            return response;
        }
        if let Some(data) = self.data {
            ui.image_id(data);
        }
        let style = Style {
            width: Length::Px(self.width),
            height: Length::Px(self.height),
            shrink: 0.0,
            ..Default::default()
        };
        ui.install(&response.id, style, Visual::Image(self.picture), None);
        response
    }
}
impl Ui<'_> {
    #[track_caller]
    pub fn image(&mut self, data: &ImageData) -> Response {
        self.add(Image::new(data))
    }

    /// Register CPU pixels for use by a canvas in this frame. Call on every
    /// declaration. Reusing the same data avoids additional GPU uploads.
    pub fn image_id(&mut self, data: &ImageData) -> ImageId {
        self.build
            .images
            .entry(data.id)
            .or_insert_with(|| Texture::Image(data.clone()));
        data.id
    }
}
