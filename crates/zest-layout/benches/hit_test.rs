//! CPU time for repeated pointer queries near the start and end of a clipped list.
use std::{hint::black_box, time::Instant};
use zest_core::{
    Scene,
    geometry::{Point, Size},
};
use zest_layout::{LayoutTree, Length, Style};

fn run(rows: usize, samples: usize) -> Result<(), Box<dyn std::error::Error>> {
    const VISIBLE: usize = 16;
    const QUERIES: usize = 128;
    let mut scene = Scene::default();
    scene.update(|ui| {
        ui.container_ref("list", |ui| {
            for i in 0..rows {
                ui.button(i.to_string(), "Reading");
            }
        });
    })?;
    let root = &scene.roots()[0];
    let children = scene.children(root).ok_or("missing rows")?;
    let mut tree = LayoutTree::default();
    let mut times = Vec::with_capacity(samples);
    for (case, first) in [("first", 0), ("last", rows - VISIBLE)] {
        tree.sync(&scene, |id| {
            let list = id == root;
            Style {
                width: Length::Px(240.),
                height: Length::Px(if list { VISIBLE as f32 * 24. } else { 24. }),
                shrink: 0.,
                clip_children: list,
                scroll_offset: Point::new(0., if list { first as f64 * 24. } else { 0. }),
                ..Style::default()
            }
        })?;
        let layout = tree
            .compute(Size::new(240., VISIBLE as f64 * 24.))?
            .snapshot;
        let point = |row| Point::new(20., row as f64 * 24. + 1.);
        let accepts = |id: &zest_core::WidgetId| id != root;
        for row in 0..VISIBLE {
            assert_eq!(
                layout.hit_test(point(row), accepts),
                Some(&children[first + row])
            );
        }
        times.clear();
        for pass in 0..samples + 4 {
            let start = Instant::now();
            for query in 0..QUERIES {
                black_box(layout.hit_test(black_box(point(query % VISIBLE)), accepts));
            }
            let elapsed = start.elapsed();
            if pass >= 4 {
                times.push(elapsed);
            }
        }
        times.sort_unstable();
        let ns =
            |p: usize| times[(p * samples).div_ceil(100) - 1].as_secs_f64() * 1e9 / QUERIES as f64;
        println!(
            "hit rows={rows} page={case} p50={:.1}ns p95={:.1}ns",
            ns(50),
            ns(95)
        );
    }
    Ok(())
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let smoke = std::env::args().any(|arg| matches!(arg.as_str(), "--test" | "--smoke"));
    for rows in [32, 256, 4096] {
        run(rows, if smoke { 4 } else { 64 })?;
    }
    Ok(())
}
