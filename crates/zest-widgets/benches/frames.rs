//! End-to-end CPU cost from input through an owned paint list. No GPU or window.
use std::{
    hint::black_box,
    time::{Duration, Instant},
};
use zest_core::semantics::SemanticQuery;
use zest_widgets::prelude::*;

#[derive(Clone, Copy, Debug)]
enum Scenario {
    Redraw,
    Animate,
    Edit,
    Scroll,
    Jump,
}

fn run(scenario: Scenario, warmup: usize, samples: usize, cache: bool) {
    use Scenario::*;
    let mut ctx = Context::new();
    if !cache {
        ctx.set_glyph_cache_budget(0);
    }
    let mut initial = ctx.glyph_cache_stats();
    let mut input = FrameInput::new(800., 700.);
    input.scale = ScaleFactor::new(1.25).unwrap();
    let mut gain = 0.7;
    let mut enabled = true;
    let mut note = TextBuffer::new("Привет · مرحبا · Zest");
    let mut list = ListLayout::fixed(100_000, 30.).unwrap();
    let mut times = Vec::with_capacity(samples);
    let (mut shaped, mut rasterized, mut max_bytes) = (0, 0, 0);

    for i in 0..=warmup + samples {
        input.time = Duration::from_millis(i as u64 * 16);
        let scroll = match scenario {
            Jump => 10 + i * 709 % 99_900,
            Scroll => 10 + i,
            _ => 10,
        };
        let mut visible = None;
        let mut accepted = true;
        let start = Instant::now();
        if matches!(scenario, Edit) && i > 0 {
            accepted = ctx.handle_event(if i % 2 == 1 {
                Event::Text("й".into())
            } else {
                Event::key(Key::Backspace, true)
            });
        }
        let frame = ctx
            .frame(input, |ui| {
                ui.heading("Mixer");
                ui.text_edit(&mut note, "Note");
                ui.checkbox(&mut enabled, "Monitor");
                ui.slider(&mut gain, 0.0..=1.0);
                let target = if matches!(scenario, Animate) && i / 12 % 2 == 1 {
                    1.
                } else {
                    0.
                };
                let value = ui.animate("level", target, Transition::SPRING);
                ui.progress(value.clamp(0., 1.));
                if matches!(scenario, Scroll | Jump) {
                    list.scroll_to(scroll);
                    visible = Some(list.show(
                        ui,
                        "channels",
                        420.,
                        |row| row,
                        |ui, row| {
                            ui.add(Label::new(format!("Канал {row:05}")).single_line());
                        },
                    ));
                }
            })
            .unwrap();
        black_box(&frame);
        let elapsed = start.elapsed();

        // Keep correctness checks, initial focus and snapshot destruction outside
        // the measurement. A skipped frame or an empty list cannot win.
        if i == 0 {
            if matches!(scenario, Edit) {
                let field = ctx
                    .semantics()
                    .find_target(SemanticQuery::new().named("Note"))
                    .unwrap();
                assert!(ctx.focus(&field));
            }
            continue;
        }
        let s = frame.stats;
        assert!(s.primitives > 0 && s.texture_bytes > 0);
        match scenario {
            Animate | Redraw => {
                assert!(!s.layout.performed);
                assert_eq!((s.shaped, s.rasterized), (0, 0));
                assert_eq!((s.scene.created, s.scene.removed), (0, 0));
                if matches!(scenario, Redraw) {
                    assert!(frame.repaint_after.is_none());
                } else if i >= 12 {
                    assert!(frame.repaint_after.is_some());
                }
            }
            Edit => {
                assert!(accepted && frame.ime_cursor.is_some());
                assert_eq!(note.text().ends_with('й'), i % 2 == 1);
                assert_eq!((s.shaped, s.rasterized), (1, 1));
                assert!(!s.layout.performed);
            }
            Scroll | Jump => {
                let range = visible.unwrap();
                assert_eq!(range.offset, scroll as f64 * 30.);
                assert_eq!(range.rows, scroll - 2..scroll + 16);
                assert!(ctx.scene().stats().nodes <= 48);
                let expected = if matches!(scenario, Scroll) {
                    (1, 1)
                } else {
                    (18, 14)
                };
                assert_eq!((s.shaped, s.rasterized), expected);
            }
        }
        if i == warmup {
            initial = ctx.glyph_cache_stats();
        } else if i > warmup {
            times.push(elapsed);
            shaped += s.shaped;
            rasterized += s.rasterized;
            max_bytes = max_bytes.max(s.texture_bytes);
        }
    }
    times.sort_unstable();
    let ms = |rank: usize| times[(rank * samples).div_ceil(100) - 1].as_secs_f64() * 1000.;
    let stats = ctx.glyph_cache_stats();
    assert!(stats.bytes <= stats.budget);
    if !cache {
        assert_eq!((stats.bytes, stats.entries, stats.hits), (0, 0, 0));
    }
    println!(
        "{scenario:?}  p50={:.3}ms p95={:.3}ms p99={:.3}ms  shapes={} rasters={} peak_frame_pixels={}KiB mask_hits={} mask_misses={} mask_cache={}KiB",
        ms(50),
        ms(95),
        ms(99),
        shaped / samples,
        rasterized / samples,
        max_bytes.div_ceil(1024),
        stats.hits - initial.hits,
        stats.misses - initial.misses,
        stats.bytes.div_ceil(1024)
    );
}

fn main() {
    let mut smoke = false;
    let mut cache = true;
    for arg in std::env::args().skip(1) {
        match arg.as_str() {
            "--smoke" | "--test" => smoke = true,
            "--no-glyph-cache" => cache = false,
            "--bench" => {}
            _ => panic!("unknown option {arg}"),
        }
    }
    let (warmup, samples) = if smoke { (2, 14) } else { (24, 200) };
    println!(
        "Widget frames on {}-{}, 800x700 @ 125%, {warmup} warmup, {samples} samples, mask cache={cache}",
        std::env::consts::OS,
        std::env::consts::ARCH
    );
    for scenario in [
        Scenario::Redraw,
        Scenario::Animate,
        Scenario::Edit,
        Scenario::Scroll,
        Scenario::Jump,
    ] {
        run(scenario, warmup, samples, cache);
    }
}
