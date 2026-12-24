//! Identical scene data, frame sequence and output checks for all four adapters.
use std::fmt::Debug;
use std::time::Instant;

pub const WIDTH: f32 = 800.;
pub const HEIGHT: f32 = 600.;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Case {
    Canvas,
    Dense,
    Buttons,
    Reflow,
    Scroll,
}

pub const CASES: [(&str, Case); 5] = [
    ("canvas-1200", Case::Canvas),
    ("canvas-4800", Case::Dense),
    ("buttons-240", Case::Buttons),
    ("reflow-240", Case::Reflow),
    ("scroll-240", Case::Scroll),
];

#[derive(Clone, Copy, Debug)]
pub struct Scene {
    pub case: Case,
    pub frame: usize,
}

pub struct Cell {
    pub id: usize,
    pub bounds: [f32; 4],
    pub rgb: u32,
}

impl Scene {
    pub fn is_canvas(self) -> bool {
        matches!(self.case, Case::Canvas | Case::Dense)
    }

    pub fn rows(self) -> usize {
        match self.case {
            Case::Canvas => 30,
            Case::Dense => 60,
            _ => 12,
        }
    }

    pub fn columns(self) -> usize {
        match self.case {
            Case::Canvas => 40,
            Case::Dense => 80,
            _ => 20,
        }
    }

    pub fn row_id(self, row: usize) -> usize {
        if self.case == Case::Scroll {
            row + self.frame
        } else {
            row
        }
    }

    pub fn cells(self, row: usize) -> impl Iterator<Item = Cell> {
        let columns = self.columns();
        let w = WIDTH / columns as f32;
        let h = HEIGHT / self.rows() as f32;
        let delta = match self.case {
            Case::Reflow if self.frame.is_multiple_of(2) => 8.,
            Case::Reflow => -8.,
            _ => 0.,
        };
        let first = self.row_id(row) * columns;
        (0..columns).map(move |col| {
            let id = first + col;
            let x = col as f32 * w;
            let (x, width) = if col.is_multiple_of(2) {
                (x, w + delta)
            } else {
                (x + delta, w - delta)
            };
            // In the scrolling case persistent rows keep the same colors.
            let phase = if self.case == Case::Scroll {
                0
            } else {
                self.frame
            };
            let rgb = (id as u32)
                .wrapping_mul(0x52973b)
                .wrapping_add((phase as u32).wrapping_mul(0x11310b))
                & 0xffffff;
            Cell {
                id,
                bounds: [x, row as f32 * h, width, h],
                rgb,
            }
        })
    }

    pub fn all(self) -> impl Iterator<Item = Cell> {
        (0..self.rows()).flat_map(move |row| self.cells(row))
    }

    /// Compare CPU output outside the timed region. Sorting permits batching
    /// non-overlapping rectangles in different orders.
    pub fn verify<C: PartialEq + Debug>(
        self,
        output: impl IntoIterator<Item = ([f32; 4], C)>,
        color: impl Fn(u32) -> C,
    ) {
        let mut rects: Vec<_> = output.into_iter().collect();
        assert_eq!(rects.len(), self.rows() * self.columns(), "{self:?}");
        rects.sort_unstable_by(|(a, _), (b, _)| a[1].total_cmp(&b[1]).then(a[0].total_cmp(&b[0])));
        for (expected, (rect, paint)) in self.all().zip(rects) {
            assert_eq!(rect, expected.bounds, "{self:?} cell {}", expected.id);
            assert_eq!(paint, color(expected.rgb), "{self:?} cell {}", expected.id);
        }
    }
}

pub trait Adapter {
    fn new(case: Case) -> Self;
    fn frame(&mut self, scene: Scene, check: bool);
}

pub fn run<A: Adapter>() {
    let mut smoke = false;
    let mut only = None;
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--smoke" => smoke = true,
            "--case" => only = Some(args.next().expect("missing case name")),
            _ => panic!("unknown argument {arg}"),
        }
    }
    assert!(
        smoke || !cfg!(debug_assertions),
        "use --release for measurements"
    );
    let (warmup, samples) = if smoke { (2, 4) } else { (80, 500) };
    let mut ran = false;
    for (name, case) in CASES {
        if only.as_deref().is_some_and(|arg| arg != name) {
            continue;
        }
        ran = true;
        let mut adapter = A::new(case);
        let mut times = Vec::with_capacity(samples);
        for frame in 0..warmup {
            adapter.frame(Scene { case, frame }, smoke || frame < 2);
        }
        for frame in warmup..warmup + samples {
            let scene = Scene { case, frame };
            let start = Instant::now();
            adapter.frame(scene, smoke);
            times.push(start.elapsed().as_nanos());
        }
        adapter.frame(
            Scene {
                case,
                frame: warmup + samples,
            },
            true,
        );
        print!("{name},{warmup}");
        for ns in times {
            print!(",{ns}");
        }
        println!();
    }
    assert!(ran, "unknown case {only:?}");
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn scenes_tile_the_viewport_and_use_unique_keys() {
        for (_, case) in CASES {
            for frame in [0, 1, 2, 579] {
                let scene = Scene { case, frame };
                let mut ids = HashSet::new();
                let mut y = 0.;
                for row in 0..scene.rows() {
                    let mut x = 0.;
                    let mut bottom = 0.;
                    for cell in scene.cells(row) {
                        assert!(ids.insert(cell.id));
                        let [left, top, w, h] = cell.bounds;
                        assert_eq!([left, top], [x, y]);
                        x += w;
                        bottom = top + h;
                    }
                    assert_eq!(x, WIDTH);
                    y = bottom;
                }
                assert_eq!(y, HEIGHT);
            }
        }
    }
}
