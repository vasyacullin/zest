//! Time a complete focus traversal of clipped groups inside a scrollable root.
use std::{hint::black_box, time::Instant};
use zest_core::{FocusDirection, Scene, geometry::Size};
use zest_layout::{LayoutTree, Length, Style};

fn run(groups: usize, samples: usize) -> Result<(), Box<dyn std::error::Error>> {
    let mut scene = Scene::default();
    scene.update(|ui| {
        ui.container("viewport", |ui| {
            for group in 0..groups {
                ui.container(group.to_string(), |ui| {
                    for row in 0..16 {
                        ui.button(row.to_string(), "Reading");
                    }
                });
            }
        });
    })?;
    let mut tree = LayoutTree::default();
    tree.sync(&scene, |id| {
        let clip = id.kind().is_container();
        Style {
            width: Length::Px(240.0),
            height: Length::Px(if id == &scene.roots()[0] {
                480.0
            } else if clip {
                96.0
            } else {
                24.0
            }),
            shrink: 0.0,
            clip_children: clip,
            ..Style::default()
        }
    })?;
    let frame = tree.compute(Size::new(240.0, 480.0))?.snapshot;
    let mut times = Vec::with_capacity(samples);
    for pass in 0..samples + 8 {
        let direction = if pass % 2 == 0 {
            FocusDirection::Forward
        } else {
            FocusDirection::Backward
        };
        let mut reachable = 0;
        let start = Instant::now();
        let changed = scene.focus_next(direction, |id| {
            let candidate = frame.can_reveal(black_box(id));
            reachable += usize::from(candidate);
            candidate
        });
        let elapsed = start.elapsed();
        assert!(changed);
        assert_eq!(reachable, groups * 16);
        if pass >= 8 {
            times.push(elapsed);
        }
    }
    times.sort_unstable();
    let us = |p: usize| times[(p * samples).div_ceil(100) - 1].as_secs_f64() * 1e6;
    println!(
        "focus controls={} p50={:.1}us p95={:.1}us",
        groups * 16,
        us(50),
        us(95)
    );
    Ok(())
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let smoke = std::env::args().any(|arg| arg == "--smoke" || arg == "--test");
    for groups in [16, 256] {
        run(groups, if smoke { 4 } else { 250 })?;
    }
    Ok(())
}
