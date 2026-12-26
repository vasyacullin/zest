//! Allocation traffic in warmed CPU declarations and whole widget frames.
//! Keep instrumentation separate from the timing benchmarks.
use stats_alloc::{INSTRUMENTED_SYSTEM, Region, Stats, StatsAlloc};
use std::{alloc::System, hint::black_box};
use zest_core::{Scene, UpdateStats};
use zest_widgets::prelude::*;

#[global_allocator]
static ALLOCATOR: &StatsAlloc<System> = &INSTRUMENTED_SYSTEM;

#[derive(Clone, Copy, Debug)]
enum Case {
    Labels,
    Buttons,
    Panels,
    ClippedButtons,
}

fn report(name: &str, total: Stats, samples: usize) {
    let mean = |amount: usize| amount as f64 / samples as f64;
    println!(
        "{name}: allocations={:.1}, reallocations={:.1}, allocated_bytes={:.1}",
        mean(total.allocations),
        mean(total.reallocations),
        mean(total.bytes_allocated),
    );
}

fn declarations(keys: &[String], samples: usize) -> Result<(), zest_core::ReconcileError> {
    let mut scene = Scene::default();
    let declare = |ui: &mut zest_core::Ui| {
        ui.container_ref("list", |ui| {
            for key in keys {
                black_box(ui.button_ref(key, "Item"));
            }
        });
    };
    scene.update(declare)?;
    scene.update(declare)?;
    let region = Region::new(ALLOCATOR);
    for _ in 0..samples {
        assert_eq!(scene.update(declare)?, UpdateStats::default());
    }
    let total = region.change();
    report("Borrowed declarations", total, samples);
    assert_eq!((total.allocations, total.reallocations), (0, 0));
    Ok(())
}

fn frames(case: Case, keys: &[String], samples: usize) -> Result<(), UiError> {
    let mut ctx = Context::new();
    ctx.root = Panel::column().fill().gap(0.);
    let input = if matches!(case, Case::ClippedButtons) {
        ctx.root = ctx.root.scroll();
        FrameInput::new(430., 530.)
    } else {
        FrameInput::new(430., 16_384.)
    };
    let mut total = Stats::default();
    let mut previous = None;
    const WARMUP: usize = 8;
    for pass in 0..WARMUP + samples {
        let region = Region::new(ALLOCATOR);
        let frame = ctx.frame(input, |ui| {
            for key in keys {
                match case {
                    Case::Labels => {
                        ui.add_keyed_ref(key, Label::new("Filtered records"));
                    }
                    Case::Buttons | Case::ClippedButtons => {
                        ui.add_keyed_ref(key, Button::new("Show details"));
                    }
                    Case::Panels => {
                        let panel = Panel::row()
                            .height(28.)
                            .background(ui.theme().colors.surface);
                        ui.panel_with(key, panel, |_, _| {});
                    }
                }
            }
        })?;
        let delta = region.change();
        if pass >= WARMUP {
            total.allocations += delta.allocations;
            total.reallocations += delta.reallocations;
            total.bytes_allocated += delta.bytes_allocated;
            assert_eq!(frame.layout.boxes().len(), keys.len() + 1);
            assert_eq!(frame.stats.scene, UpdateStats::default());
            assert!(!frame.stats.layout.performed);
            assert_eq!((frame.stats.shaped, frame.stats.rasterized), (0, 0));
            if matches!(case, Case::ClippedButtons) {
                assert!((1..keys.len()).contains(&frame.stats.primitives));
            }
        }
        // A renderer can still be presenting the previous frame while this
        // one is declared. Destroy the old frame outside the measured region.
        black_box(previous.replace(frame));
    }
    report(&format!("{case:?}"), total, samples);
    Ok(())
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let smoke = std::env::args().any(|arg| matches!(arg.as_str(), "--smoke" | "--test"));
    let samples = if smoke { 4 } else { 72 };
    let keys: Vec<_> = (0..256).map(|index| format!("slot-{index}")).collect();
    println!("Mean per pass, {} controls, {samples} samples", keys.len());
    declarations(&keys, samples)?;
    for case in [
        Case::Labels,
        Case::Buttons,
        Case::Panels,
        Case::ClippedButtons,
    ] {
        frames(case, &keys, samples)?;
    }
    Ok(())
}
