//! Reproject scrolled geometry while the preceding snapshot stays live.
use std::{hint::black_box, time::Instant};
use zest_core::{
    Scene,
    geometry::{Point, Size},
};
use zest_layout::{LayoutTree, Length, Style};

fn run(groups: usize, samples: usize, toggle_clip: bool) -> Result<(), Box<dyn std::error::Error>> {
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
    let child = &scene.children(first).ok_or("missing children")?[0];
    let mut times = Vec::with_capacity(samples);
    let mut previous = None;
    for pass in 0..=samples + 8 {
        let offset = 7.5 + f64::from(pass % 2 == 1) * 16.;
        let clips = !toggle_clip || pass % 2 == 1;
        tree.sync(&scene, |id| {
            if id == first {
                Style {
                    height: Length::Px(80.0),
                    shrink: 0.0,
                    clip_children: clips,
                    scroll_offset: Point::new(0., offset),
                    ..Style::default()
                }
            } else {
                Style {
                    height: Length::Px(24.0),
                    shrink: 0.0,
                    ..Style::default()
                }
            }
        })?;
        let start = Instant::now();
        let layout = tree.compute(black_box(Size::new(800., 640.)))?;
        let elapsed = start.elapsed();
        if pass > 0 {
            assert!(!layout.stats.performed);
            assert_eq!(layout.stats.measured_leaves, 0);
        }
        assert_eq!(layout.snapshot.boxes().len(), groups * 17);
        assert_eq!(
            layout
                .snapshot
                .scroll(first)
                .ok_or("missing scroller")?
                .max_offset
                .y,
            if clips { 304. } else { 0. }
        );
        assert_eq!(
            layout
                .snapshot
                .bounds(child)
                .ok_or("missing child")?
                .origin
                .y,
            if clips { -offset } else { 0. }
        );
        black_box(previous.replace(layout.snapshot));
        if pass > 8 {
            times.push(elapsed);
        }
    }
    times.sort_unstable();
    let us = |p: usize| times[(p * samples).div_ceil(100) - 1].as_secs_f64() * 1e6;
    println!(
        "projection nodes={} toggle_clip={toggle_clip} p50={:.1}us p95={:.1}us",
        tree.len(),
        us(50),
        us(95)
    );
    Ok(())
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let smoke = std::env::args().any(|arg| arg == "--smoke" || arg == "--test");
    for groups in [16, 256] {
        for toggle_clip in [false, true] {
            run(groups, if smoke { 4 } else { 250 }, toggle_clip)?;
        }
    }
    Ok(())
}
