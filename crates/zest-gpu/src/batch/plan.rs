//! Build an acyclic list of texture dependencies while packing instances.
//! Each target is either a prefix for blur or a completed, tightly cropped
//! layer. A target may only sample textures produced earlier in the list.
use super::{Draw, INSTANCE_BYTES, ImageId, RenderError, Source, error};

pub(crate) struct Pass {
    pub draws: Vec<Draw>,
    pub marker: Option<u32>,
    pub size: [u32; 2],
}

pub(crate) struct Target {
    pub pass: usize,
    pub end: usize,
    pub backdrop: bool,
}

pub(crate) struct Plan {
    /// The first pass is the output surface. The rest have layer markers.
    pub passes: Vec<Pass>,
    pub targets: Vec<Target>,
}

impl Plan {
    pub(crate) fn draw_calls(&self) -> u32 {
        self.targets
            .iter()
            .fold(self.passes[0].draws.len() as u32, |total, target| {
                total.saturating_add(target.end as u32)
            })
    }

    pub(crate) fn layer_pixels(&self) -> u64 {
        self.targets
            .iter()
            .filter(|target| !target.backdrop)
            .map(|target| {
                let [w, h] = self.passes[target.pass].size;
                u64::from(w) * u64::from(h)
            })
            .sum()
    }
}

pub(super) struct Planner {
    plan: Plan,
    active: usize,
    stack: Vec<Open>,
    len: usize,
}

struct Open {
    parent: usize,
    end: usize,
    first_target: usize,
    bounds: Bounds,
    blur: bool,
}

// Accumulate transformed vertices in normalized device coordinates. Delay
// rounding until the layer closes so nesting never adds padding per level.
struct Bounds {
    min: [f32; 2],
    max: [f32; 2],
}

impl Bounds {
    fn empty() -> Self {
        Self {
            min: [1.; 2],
            max: [-1.; 2],
        }
    }

    fn include(&mut self, [x, y]: [f32; 2]) {
        self.min = [self.min[0].min(x), self.min[1].min(y)];
        self.max = [self.max[0].max(x), self.max[1].max(y)];
    }

    fn crop(&self, [width, height]: [u32; 2], blur: bool) -> Option<[u32; 4]> {
        let x = |n: f32| (1. + f64::from(n.clamp(-1., 1.))) * f64::from(width) * 0.5;
        let y = |n: f32| (1. - f64::from(n.clamp(-1., 1.))) * f64::from(height) * 0.5;
        let (x0, y0) = (x(self.min[0]), y(self.max[1]));
        let (x1, y1) = (x(self.max[0]), y(self.min[1]));
        if x1 <= x0 || y1 <= y0 {
            return None;
        }
        // A clamped blur sampler needs a transparent texel at a crop edge.
        let pad = u32::from(blur);
        let left = (x0.floor() as u32).saturating_sub(pad);
        let top = (y0.floor() as u32).saturating_sub(pad);
        let right = (x1.ceil() as u32).saturating_add(pad).min(width);
        let bottom = (y1.ceil() as u32).saturating_add(pad).min(height);
        Some([left, top, right - left, bottom - top])
    }
}

impl Planner {
    pub(super) fn new(len: usize, size: [u32; 2]) -> Self {
        Self {
            plan: Plan {
                passes: vec![Pass {
                    draws: Vec::new(),
                    marker: None,
                    size,
                }],
                targets: Vec::new(),
            },
            active: 0,
            stack: Vec::new(),
            len,
        }
    }

    pub(super) fn open(&mut self, index: usize, count: usize) -> Result<(), RenderError> {
        let limit = self.stack.last().map_or(self.len, |open| open.end);
        let end = (index + 1)
            .checked_add(count)
            .filter(|&end| count > 0 && end <= limit)
            .ok_or_else(|| error("layer", "invalid nested command range"))?;
        self.stack.push(Open {
            parent: self.active,
            end,
            first_target: self.plan.targets.len(),
            bounds: Bounds::empty(),
            blur: false,
        });
        self.active = self.plan.passes.len();
        self.plan.passes.push(Pass {
            draws: Vec::new(),
            marker: Some(index as u32),
            size: [0; 2],
        });
        Ok(())
    }

    pub(super) fn geometry(
        &mut self,
        [x, y, r, b]: [f32; 4],
        [dx, dy]: [f32; 2],
        triangle: Option<[f32; 2]>,
    ) {
        if let Some(open) = self.stack.last_mut() {
            open.bounds.include([x, y]);
            open.bounds.include([r, b]);
            if let Some(third) = triangle {
                open.bounds.include(third);
            } else {
                open.bounds.include([r + dx, y + dy]);
                open.bounds.include([x - dx, b - dy]);
            }
        }
    }

    fn resolve(&mut self, backdrop: bool) -> Source {
        let index = self.plan.targets.len();
        self.plan.targets.push(Target {
            pass: self.active,
            end: self.plan.passes[self.active].draws.len(),
            backdrop,
        });
        Source::Target(index)
    }

    pub(super) fn draw(
        &mut self,
        index: usize,
        image: Option<ImageId>,
        backdrop: bool,
        bytes: &mut [u8],
    ) {
        let source = if backdrop {
            if let Some(open) = self.stack.last_mut() {
                open.blur = true;
            }
            self.resolve(true)
        } else {
            Source::Texture(image)
        };
        let draws = &mut self.plan.passes[self.active].draws;
        if let Some(last) = draws.last_mut()
            && let Source::Texture(previous) = &mut last.source
            && !backdrop
            && last.first + last.count == index as u32
            && (image.is_none() || previous.is_none() || *previous == image)
        {
            *previous = previous.or(image);
            last.count += 1;
        } else {
            draws.push(Draw {
                source,
                first: index as u32,
                count: 1,
            });
        }
        while self.stack.last().is_some_and(|open| open.end == index + 1) {
            self.close(bytes);
        }
    }

    fn close(&mut self, bytes: &mut [u8]) {
        let open = self.stack.pop().unwrap();
        let [width, height] = self.plan.passes[0].size;
        let Some([left, top, w, h]) = open.bounds.crop([width, height], open.blur) else {
            self.plan.targets.truncate(open.first_target);
            self.active = open.parent;
            return;
        };
        if let Some(parent) = self.stack.last_mut() {
            parent.bounds.include(open.bounds.min);
            parent.bounds.include(open.bounds.max);
        }
        let pass = &mut self.plan.passes[self.active];
        pass.size = [w, h];
        let marker = pass.marker.unwrap();
        let start = marker as usize * INSTANCE_BYTES;
        let x = |n| (2. * f64::from(n) / f64::from(width) - 1.) as f32;
        let y = |n| (1. - 2. * f64::from(n) / f64::from(height)) as f32;
        // The composite quad doubles as the viewport descriptor for its
        // children. The second vertex stream reads shape and extra at stride 0.
        let mut write = |offset: usize, values: [f32; 4]| {
            bytes[start + offset..start + offset + 16]
                .copy_from_slice(values.map(f32::to_ne_bytes).as_flattened());
        };
        write(0, [x(left), y(top), x(left + w), y(top + h)]);
        write(48, [w as f32, h as f32, 0., -11.]);
        write(64, [left as f32, top as f32, width as f32, height as f32]);
        let source = self.resolve(false);
        self.active = open.parent;
        self.plan.passes[self.active].draws.push(Draw {
            source,
            first: marker,
            count: 1,
        });
    }

    pub(super) fn finish(self) -> Plan {
        debug_assert!(self.stack.is_empty());
        self.plan
    }
}
