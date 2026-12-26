use crate::ImageData;
use resvg::{tiny_skia, usvg};
use std::{
    io::{self, Cursor},
    path::Path,
};

const MAX_SIDE: u32 = 16384;
const MAX_PIXELS: u64 = 32 * 1024 * 1024;

fn invalid(err: impl ToString) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, err.to_string())
}
fn check(w: u32, h: u32) -> io::Result<()> {
    if w == 0 || h == 0 || w.max(h) > MAX_SIDE || u64::from(w) * u64::from(h) > MAX_PIXELS {
        return Err(invalid("image dimensions outside Zest limits"));
    }
    Ok(())
}

impl ImageData {
    /// Decode a PNG, JPEG, WebP or UTF-8 SVG without depending on a filename.
    pub fn decode(bytes: &[u8]) -> io::Result<Self> {
        if bytes
            .strip_prefix(b"\xef\xbb\xbf")
            .unwrap_or(bytes)
            .iter()
            .find(|b| !b.is_ascii_whitespace())
            == Some(&b'<')
        {
            return Self::from_svg(bytes, 1.);
        }
        let mut reader = image::ImageReader::new(Cursor::new(bytes)).with_guessed_format()?;
        let mut limits = image::Limits::default();
        limits.max_image_width = Some(MAX_SIDE);
        limits.max_image_height = Some(MAX_SIDE);
        limits.max_alloc = Some(MAX_PIXELS * 8);
        reader.limits(limits);
        let decoder = reader.into_decoder().map_err(invalid)?;
        let (w, h) = image::ImageDecoder::dimensions(&decoder);
        check(w, h)?;
        let data = image::DynamicImage::from_decoder(decoder)
            .map_err(invalid)?
            .into_rgba8();
        Self::from_rgba8(w, h, data.into_raw()).map_err(invalid)
    }
    /// Read a file into memory and pass its bytes to [Self::decode].
    pub fn load(path: impl AsRef<Path>) -> io::Result<Self> {
        Self::decode(&std::fs::read(path)?)
    }
    /// Rasterize vectors at the desired device scale. External file references are disabled.
    pub fn from_svg(bytes: &[u8], scale: f32) -> io::Result<Self> {
        if !scale.is_finite() || scale <= 0. {
            return Err(invalid("invalid SVG scale"));
        }
        static FONTS: std::sync::OnceLock<std::sync::Arc<usvg::fontdb::Database>> =
            std::sync::OnceLock::new();
        let mut options = usvg::Options {
            font_family: "Noto Sans".into(),
            fontdb: FONTS
                .get_or_init(|| {
                    let mut db = usvg::fontdb::Database::new();
                    db.load_font_data(
                        include_bytes!("../../../assets/fonts/NotoSans.ttf").to_vec(),
                    );
                    db.load_font_data(
                        include_bytes!("../../../assets/fonts/NotoSansArabic.ttf").to_vec(),
                    );
                    db.set_sans_serif_family("Noto Sans");
                    db.set_serif_family("Noto Sans");
                    db.into()
                })
                .clone(),
            ..Default::default()
        };
        options.image_href_resolver.resolve_string = Box::new(|_, _| None);
        let svg = usvg::Tree::from_data(bytes, &options).map_err(invalid)?;
        let w = (svg.size().width() * scale).ceil() as u32;
        let h = (svg.size().height() * scale).ceil() as u32;
        check(w, h)?;
        let mut pixmap = tiny_skia::Pixmap::new(w, h).ok_or_else(|| invalid("invalid SVG size"))?;
        resvg::render(
            &svg,
            tiny_skia::Transform::from_scale(scale, scale),
            &mut pixmap.as_mut(),
        );
        let mut pixels = pixmap.take();
        for p in pixels.as_chunks_mut::<4>().0 {
            let a = u32::from(p[3]);
            if a > 0 && a < 255 {
                for c in &mut p[..3] {
                    *c = ((u32::from(*c) * 255 + a / 2) / a).min(255) as u8;
                }
            }
        }
        Self::from_rgba8(w, h, pixels).map_err(invalid)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn round_trip_and_alpha() {
        for format in [
            image::ImageFormat::Png,
            image::ImageFormat::WebP,
            image::ImageFormat::Jpeg,
        ] {
            let mut bytes = Cursor::new(Vec::new());
            image::RgbImage::from_pixel(4, 3, image::Rgb([255, 0, 0]))
                .write_to(&mut bytes, format)
                .unwrap();
            let img = ImageData::decode(bytes.get_ref()).unwrap();
            assert_eq!((img.width(), img.height()), (4, 3));
            assert!(img.rgba8()[0] >= 250);
        }
        let svg=br#"<svg xmlns="http://www.w3.org/2000/svg" width="4" height="3"><rect width="4" height="3" fill="red" opacity="0.5"/></svg>"#;
        let img = ImageData::from_svg(svg, 2.).unwrap();
        assert_eq!((img.width(), img.height()), (8, 6));
        assert_eq!(&img.rgba8()[..4], &[255, 0, 0, 128]);
        assert!(ImageData::from_svg(svg, 1e8).is_err());
        assert!(ImageData::decode(b"broken").is_err());
        let label = r#"<svg xmlns="http://www.w3.org/2000/svg" width="64" height="32"><text x="1" y="20">Тест</text></svg>"#;
        assert!(
            ImageData::decode(label.as_bytes())
                .unwrap()
                .rgba8()
                .iter()
                .any(|&v| v > 0)
        );
    }
}
