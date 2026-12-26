//! Time layout queries on one immutable shape, with and without width reuse.
use std::{hint::black_box, time::Instant};
use zest_text::raster::{MeasureWidth, RasterError, Rasterizer, ShapeOptions, ShapedText};

fn run(name: &str, shape: &ShapedText, resize: bool, samples: usize) -> Result<(), RasterError> {
    let mut times = Vec::with_capacity(samples);
    // Amortize timer resolution for hits. Each resize pass needs a fresh reflow.
    let repeats = if resize { 1 } else { 32 };
    for pass in 0..samples + 8 {
        let offset = if resize { pass as f32 * 0.25 } else { 0.0 };
        let widths = [
            MeasureWidth::MinContent,
            MeasureWidth::MaxContent,
            MeasureWidth::Definite(350.0 + offset),
            MeasureWidth::Definite(480.0 + offset),
        ];
        let start = Instant::now();
        for _ in 0..repeats {
            for width in widths {
                black_box(shape.measure(black_box(width))?);
            }
        }
        let elapsed = start.elapsed();
        if pass >= 8 {
            times.push(elapsed);
        }
    }
    times.sort_unstable();
    let ns =
        |p: usize| times[(p * samples).div_ceil(100) - 1].as_secs_f64() * 1e9 / f64::from(repeats);
    println!(
        "{name} bytes={} resize={resize} p50={:.1}ns p95={:.1}ns",
        shape.text().len(),
        ns(50),
        ns(95)
    );
    Ok(())
}

fn main() -> Result<(), RasterError> {
    let smoke = std::env::args().any(|arg| matches!(arg.as_str(), "--smoke" | "--test"));
    let mut raster = Rasterizer::new();
    raster.register_font(include_bytes!("../../../assets/fonts/NotoSans.ttf").to_vec())?;
    raster.register_font(include_bytes!("../../../assets/fonts/NotoSansArabic.ttf").to_vec())?;
    for (name, text) in [
        ("label", "Adjust width".to_owned()),
        (
            "paragraph",
            "A very long text. Привет! أهلا بالعالم. ".repeat(80),
        ),
        (
            "report",
            "Пример dashboard report – أهلا بالعالم #3. ".repeat(768),
        ),
    ] {
        let shape = raster.shape(
            &text,
            &["Noto Sans", "Noto Sans Arabic"],
            ShapeOptions::default(),
        )?;
        for resize in [false, true] {
            run(name, &shape, resize, if smoke { 4 } else { 128 })?;
        }
    }
    Ok(())
}
