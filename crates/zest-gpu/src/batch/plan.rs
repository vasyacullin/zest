//! Build an acyclic list of texture dependencies while packing instances.
//! Each target is either a prefix for blur or a completed, tightly cropped
//! layer. A target may only sample textures produced earlier in the list.
use super::{Draw, INSTANCE_BYTES, ImageId, RenderError, Source, error};

#[derive(Default)]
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

#[derive(Default)]
pub(crate) struct Plan {
    // Keep unused passes and their draw buffers when a layer disappears.
    // Only the live prefix may be validated, recorded or submitted.
    storage: Vec<Pass>,
    used: usize,
    pub targets: Vec<Target>,
    stack: Vec<Open>,
}

impl Plan {
    /// The first pass is the output surface. The rest have layer markers.
    pub(crate) fn passes(&self) -> &[Pass] {
        &self.storage[..self.used]
    }

    fn start_pass(&mut self, marker: Option<u32>, size: [u32; 2]) -> usize {
        let index = self.used;
        if index == self.storage.len() {
            self.storage.push(Pass::default());
        }
        let pass = &mut self.storage[index];
        pass.draws.clear();
        pass.marker = marker;
        pass.size = size;
        self.used += 1;
        index
    }

    pub(crate) fn draw_calls(&self) -> u32 {
        self.targets
            .iter()
            .fold(self.passes()[0].draws.len() as u32, |total, target| {
                total.saturating_add(target.end as u32)
            })
    }

    pub(crate) fn layer_pixels(&self) -> u64 {
        self.targets
            .iter()
            .filter(|target| !target.backdrop)
            .map(|target| {
                let [w, h] = self.passes()[target.pass].size;
                u64::from(w) * u64::from(h)
            })
            .sum()
    }
}

pub(super) struct Planner<'a> {
    plan: &'a mut Plan,
    active: usize,
    len: usize,
}

struct Open {
    parent: usize,
    marker: u32,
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

impl<'a> Planner<'a> {
    pub(super) fn new(plan: &'a mut Plan, len: usize, size: [u32; 2]) -> Self {
        plan.targets.clear();
        plan.stack.clear();
        plan.used = 0;
        let active = plan.start_pass(None, size);
        Self { plan, active, len }
    }

    pub(super) fn open(&mut self, index: usize, count: usize) -> Result<(), RenderError> {
        let limit = self.plan.stack.last().map_or(self.len, |open| open.end);
        let end = (index + 1)
            .checked_add(count)
            .filter(|&end| count > 0 && end <= limit)
            .ok_or_else(|| error("layer", "invalid nested command range"))?;
        let marker = index as u32;
        self.plan.stack.push(Open {
            parent: self.active,
            marker,
            end,
            first_target: self.plan.targets.len(),
            bounds: Bounds::empty(),
            blur: false,
        });
        self.active = self.plan.start_pass(Some(marker), [0; 2]);
        Ok(())
    }

    pub(super) fn geometry(
        &mut self,
        [x, y, r, b]: [f32; 4],
        [dx, dy]: [f32; 2],
        triangle: Option<[f32; 2]>,
    ) {
        if let Some(open) = self.plan.stack.last_mut() {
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
            end: self.plan.storage[self.active].draws.len(),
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
            if let Some(open) = self.plan.stack.last_mut() {
                open.blur = true;
            }
            self.resolve(true)
        } else {
            Source::Texture(image)
        };
        let draws = &mut self.plan.storage[self.active].draws;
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
        while let Some(open) = self.plan.stack.pop_if(|open| open.end == index + 1) {
            self.close(open, bytes);
        }
    }

    fn close(&mut self, open: Open, bytes: &mut [u8]) {
        let [width, height] = self.plan.storage[0].size;
        let Some([left, top, w, h]) = open.bounds.crop([width, height], open.blur) else {
            self.plan.targets.truncate(open.first_target);
            self.active = open.parent;
            return;
        };
        if let Some(parent) = self.plan.stack.last_mut() {
            parent.bounds.include(open.bounds.min);
            parent.bounds.include(open.bounds.max);
        }
        let pass = &mut self.plan.storage[self.active];
        pass.size = [w, h];
        let marker = open.marker;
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
        self.plan.storage[self.active].draws.push(Draw {
            source,
            first: marker,
            count: 1,
        });
    }

    pub(super) fn finish(self) -> Result<(), RenderError> {
        if !self.plan.stack.is_empty() {
            return Err(error("layer", "incomplete nested command range"));
        }
        Ok(())
    }
}
