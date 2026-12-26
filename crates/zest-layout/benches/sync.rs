//! Isolate retained layout synchronization from scene declaration and geometry.
use std::{hint::black_box, time::Instant};
use zest_core::{Scene, geometry::Point};
use zest_layout::{LayoutTree, Length, Style, SyncStats};

fn run(groups: usize, samples: usize, scroll: bool) -> Result<(), Box<dyn std::error::Error>> {
    let mut scene = Scene::default();
    scene.update(|ui| {
        for group in 0..groups {
            ui.container(group.to_string(), |ui| {
                for row in 0..16 {
                    ui.button(row.to_string(), "Reading");
                }
            });
        }
    })?;
    let mut tree = LayoutTree::default();
    let first = &scene.roots()[0];
    let mut times = Vec::with_capacity(samples);
    for pass in 0..=samples + 8 {
        let offset = f64::from(scroll && pass % 2 == 1);
        let start = Instant::now();
        let mut visited = 0;
        let stats = tree.sync(black_box(&scene), |id| {
            visited += 1;
            if id == first {
                Style {
                    clip_children: true,
                    scroll_offset: Point::new(0.0, offset),
                    ..Style::default()
                }
            } else {
                Style {
                    height: Length::Px(24.0),
                    ..Style::default()
                }
            }
        })?;
        let elapsed = start.elapsed();
        assert_eq!(visited, groups * 17);
        if pass > 0 {
            assert_eq!(
                stats,
                SyncStats {
                    restyled: usize::from(scroll),
                    ..SyncStats::default()
                }
            );
        }
        if pass > 8 {
            times.push(elapsed);
        }
    }
    times.sort_unstable();
    let us = |p: usize| times[(p * samples).div_ceil(100) - 1].as_secs_f64() * 1e6;
    println!(
        "sync nodes={} scroll={scroll} p50={:.1}us p95={:.1}us",
        tree.len(),
        us(50),
        us(95)
    );
    Ok(())
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let smoke = std::env::args().any(|arg| arg == "--smoke" || arg == "--test");
    for groups in [16, 256] {
        for scroll in [false, true] {
            run(groups, if smoke { 4 } else { 250 }, scroll)?;
        }
    }
    Ok(())
}
