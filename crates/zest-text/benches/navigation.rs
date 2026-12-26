//! Time local grapheme movement and selection validation near the end of a document.
use std::{hint::black_box, time::Instant};
use zest_text::{EditError, Movement, Selection, TextBuffer};

fn run(name: &str, text: String, samples: usize) -> Result<(), EditError> {
    let mut buffer = TextBuffer::new(text);
    let end = buffer.text().len();
    let mut times = Vec::with_capacity(samples);
    const STEPS: usize = 32;
    for pass in 0..samples + 8 {
        let start = Instant::now();
        for _ in 0..STEPS {
            black_box(buffer.move_cursor(Movement::PreviousGrapheme, false)?);
            black_box(buffer.move_cursor(Movement::NextGrapheme, false)?);
            black_box(buffer.set_selection(Selection::caret(0))?);
            black_box(buffer.set_selection(Selection::caret(end))?);
        }
        let elapsed = start.elapsed();
        assert_eq!(buffer.selection(), Selection::caret(end));
        if pass >= 8 {
            times.push(elapsed);
        }
    }
    times.sort_unstable();
    let ns = |p: usize| times[(p * samples).div_ceil(100) - 1].as_secs_f64() * 1e9 / STEPS as f64;
    println!(
        "navigation {name} bytes={end} p50={:.1}ns p95={:.1}ns",
        ns(50),
        ns(95)
    );
    Ok(())
}

fn main() -> Result<(), EditError> {
    let smoke = std::env::args().any(|arg| arg == "--smoke" || arg == "--test");
    let samples = if smoke { 4 } else { 250 };
    for (name, sample) in [
        ("ascii", "API response 001"),
        ("mixed", "📊 Revenue · إجمالي 本日 · e\u{301} · 🧑🏽‍🚀"),
        ("crlf", "Line of text\r\n"),
    ] {
        for size in [64, 65_536] {
            run(name, sample.repeat(size / sample.len()), samples)?;
        }
    }
    Ok(())
}
