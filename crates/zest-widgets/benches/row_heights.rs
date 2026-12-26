//! Measure one expansion or collapse followed by a viewport query.
use std::{hint::black_box, time::Instant};
use zest_widgets::ListLayout;

fn run(count: usize, samples: usize, incremental: bool) -> Result<(), Box<dyn std::error::Error>> {
    let mut heights = vec![26.25_f32; count];
    let mut list = if incremental {
        ListLayout::dynamic(heights.iter().copied())
    } else {
        ListLayout::variable(heights.iter().copied())
    }
    .ok_or("invalid initial heights")?;
    let mut times = Vec::with_capacity(samples);
    let mut expanded = 0usize;
    for pass in 0..8 + samples {
        let row = ((pass / 2) * 1657) % count;
        let height = if pass.is_multiple_of(2) { 75.5 } else { 26.25 };
        let start = Instant::now();
        if incremental {
            assert!(list.set_row_height(black_box(row), height));
        } else {
            heights[row] = height;
            list = ListLayout::variable(black_box(heights.iter().copied()))
                .ok_or("invalid replacement heights")?;
        }
        let top = list.position(row);
        let range = black_box(list.range(top, 480.));
        let elapsed = start.elapsed();
        if pass.is_multiple_of(2) {
            expanded += 1;
        } else {
            expanded -= 1;
        }
        assert_eq!(
            list.position(count),
            count as f64 * 26.25 + expanded as f64 * 49.25
        );
        assert_eq!(list.index_at(top), Some(row));
        assert!(range.rows.contains(&row));
        if pass >= 8 {
            times.push(elapsed);
        }
    }
    times.sort_unstable();
    let us = |p: usize| times[(p * samples).div_ceil(100) - 1].as_secs_f64() * 1e6;
    println!(
        "rows={count} incremental={incremental} p50={:.2}us p95={:.2}us",
        us(50),
        us(95)
    );
    Ok(())
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let smoke = std::env::args().any(|arg| arg == "--smoke" || arg == "--test");
    for count in [10_000, 100_000, 1_000_000] {
        for incremental in [false, true] {
            run(count, if smoke { 4 } else { 100 }, incremental)?;
        }
    }
    Ok(())
}
