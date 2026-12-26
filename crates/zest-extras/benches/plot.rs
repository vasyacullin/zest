//! Measure a complete CPU frame at a fixed viewport, including canvas paint.
use std::{hint::black_box, sync::Arc, time::Instant};
use zest_extras::Plot;
use zest_widgets::prelude::*;

fn run(n: usize, bars: bool, samples: usize) -> Result<(), UiError> {
    let values: Arc<[f64]> = (0..n)
        .map(|i| (i as f64 * 0.007).sin() + if i % 997 == 0 { 2. } else { 0. })
        .collect();
    let start = Instant::now();
    let mut plot = Plot::new(black_box(values));
    let indexed = start.elapsed();
    if bars {
        plot = plot.bars();
    }
    let mut ctx = Context::new();
    let mut times = Vec::with_capacity(samples);
    let mut primitives = 0;
    for i in 0..samples + 4 {
        let input = FrameInput::new(720., 320.);
        let start = Instant::now();
        let frame = ctx.frame(input, |ui| {
            plot.show(ui, "Samples", 240.);
        })?;
        let elapsed = start.elapsed();
        primitives = black_box(frame.stats.primitives);
        assert!((1..=4 * 720 + 4).contains(&primitives));
        if i >= 4 {
            times.push(elapsed);
        }
    }
    times.sort_unstable();
    let us = |p: usize| times[(p * samples).div_ceil(100) - 1].as_secs_f64() * 1e6;
    println!(
        "plot n={n} bars={bars} setup={:.1}us primitives={primitives} p50={:.1}us p95={:.1}us",
        indexed.as_secs_f64() * 1e6,
        us(50),
        us(95)
    );
    Ok(())
}

fn main() -> Result<(), UiError> {
    let smoke = std::env::args().any(|arg| arg == "--smoke" || arg == "--test");
    for n in [300, 108_000, 1_000_000] {
        for bars in [false, true] {
            run(n, bars, if smoke { 4 } else { 120 })?;
        }
    }
    Ok(())
}
