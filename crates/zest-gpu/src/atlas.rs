//! Small text bitmaps share bounded RGBA pages. Slots are append-only because
//! a host may replay an old render bundle long after its frame was replaced.
//! Dropping a page only releases our reference, wgpu keeps old bundles valid.
use crate::*;
use zest_core::geometry::Rect;
use zest_paint::{Image, Uv};
use zest_widgets::{ImageFilter, Texture};
mod rgba;

pub(crate) const SIDE: u32 = 512;
pub(crate) const PAGE_BYTES: u64 = SIDE as u64 * SIDE as u64 * 4;

/// The current UI's automatic text atlas, excluding standalone textures and
/// pages retained only by the queue or by previously recorded host bundles.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TextAtlasStats {
    /// Number of pages currently managed by the atlas.
    pub pages: usize,
    /// Number of live text bitmaps packed into these pages.
    pub entries: usize,
    /// Bytes occupied by live RGBA bitmaps, excluding unused space.
    pub live_bytes: u64,
    /// Bytes in whole pages, including unused space and retired slots.
    pub allocated_bytes: u64,
    /// Maximum page storage in bytes, rounded down to whole pages.
    pub budget: u64,
}

pub(crate) enum Binding {
    Image {
        id: ImageId,
        premultiplied: bool,
    },
    Slot {
        page: ImageId,
        origin: [u32; 2],
        size: [u32; 2],
    },
}

impl Binding {
    pub fn resolve(&self, image: &mut Image) {
        match *self {
            Self::Image { id, premultiplied } => {
                image.id = id;
                image.premultiplied = premultiplied;
            }
            Self::Slot {
                page,
                origin: [x, y],
                size: [width, height],
            } => {
                image.id = page;
                let unit = 1.0 / f64::from(SIDE);
                let u = f64::from(width) * unit;
                let v = f64::from(height) * unit;
                let r = image.uv;
                let left = f64::from(x) * unit;
                let top = f64::from(y) * unit;
                let start = left + r.origin.x * u;
                let upper = top + r.origin.y * v;
                // Clipping may terminate exactly at a tile's far edge.
                image.uv = Rect::<Uv>::from_xywh(
                    start,
                    upper,
                    (r.size.width * u).min(left + u - start),
                    (r.size.height * v).min(top + v - upper),
                );
            }
        }
    }
}

struct Shelf {
    y: u32,
    height: u32,
    end: u32,
}
#[derive(Default)]
struct Shelves {
    rows: Vec<Shelf>,
    bottom: u32,
}

impl Shelves {
    fn allocate(&mut self, [w, h]: [u32; 2]) -> Option<[u32; 2]> {
        if w == 0 || h == 0 || w > SIDE || h > SIDE {
            return None;
        }
        if let Some(row) = self
            .rows
            .iter_mut()
            .filter(|r| r.height >= h && r.end + w <= SIDE)
            .min_by_key(|r| r.height - h)
        {
            let x = row.end;
            row.end += w;
            return Some([x, row.y]);
        }
        if self.bottom + h > SIDE {
            return None;
        }
        let y = self.bottom;
        self.bottom += h;
        self.rows.push(Shelf {
            y,
            height: h,
            end: w,
        });
        Some([0, y])
    }
}

struct Page {
    id: ImageId,
    texture: wgpu::Texture,
    shelves: Shelves,
    live: u64,
    written: u64,
    entries: usize,
}

pub(crate) struct TextAtlas {
    pages: Vec<Page>,
    max_pages: u64,
}

impl TextAtlas {
    pub(crate) fn ids(&self) -> impl Iterator<Item = ImageId> + '_ {
        self.pages.iter().map(|p| p.id)
    }
    pub fn new(bytes: u64) -> Self {
        Self {
            pages: Vec::new(),
            max_pages: bytes / PAGE_BYTES,
        }
    }

    pub fn stats(&self) -> TextAtlasStats {
        TextAtlasStats {
            pages: self.pages.len(),
            entries: self.pages.iter().map(|p| p.entries).sum(),
            live_bytes: self.pages.iter().map(|p| p.live).sum(),
            allocated_bytes: self.pages.len() as u64 * PAGE_BYTES,
            budget: self.max_pages * PAGE_BYTES,
        }
    }

    pub fn remove(&mut self, gpu: &mut Renderer, old: Binding) -> Result<(), RenderError> {
        match old {
            Binding::Image { id, .. } => {
                gpu.remove_image(id)?;
            }
            Binding::Slot {
                page, size: [w, h], ..
            } => {
                let p = self
                    .pages
                    .iter_mut()
                    .find(|p| p.id == page)
                    .expect("live atlas page");
                p.live -= u64::from(w * h) * 4;
                p.entries -= 1;
            }
        }
        Ok(())
    }

    // Under budget pressure discard fragmented pages. The next sync uploads
    // surviving labels into fresh slots. Fully empty pages are reclaimed after
    // insertion so even a single changing counter can reuse its current page.
    pub fn compact(
        &mut self,
        gpu: &mut Renderer,
        bindings: &mut std::collections::HashMap<ImageId, Binding>,
    ) -> Result<(), RenderError> {
        if (self.pages.len() as u64) < self.max_pages {
            return Ok(());
        }
        for page in self
            .pages
            .extract_if(.., |p| p.written - p.live > PAGE_BYTES / 2)
        {
            bindings.retain(|_, b| !matches!(b, Binding::Slot { page: id, .. } if *id == page.id));
            gpu.remove_image(page.id)?;
        }
        Ok(())
    }

    pub fn collect(&mut self, gpu: &mut Renderer) -> Result<(), RenderError> {
        for page in self.pages.extract_if(.., |p| p.entries == 0) {
            gpu.remove_image(page.id)?;
        }
        Ok(())
    }

    pub fn insert(&mut self, gpu: &mut Renderer, bitmap: &Texture) -> Result<Binding, RenderError> {
        let w = bitmap.width();
        let h = bitmap.height();
        if matches!(bitmap, Texture::Text(_))
            && self.max_pages > 0
            && (1..=SIDE).contains(&w)
            && (1..=SIDE / 4).contains(&h)
            && let Some((p, origin)) = self.allocate(gpu, [w, h])?
        {
            gpu.inner
                .write_pixels(&p.texture, origin, [w, h], bitmap.rgba8());
            p.live += bitmap.rgba8().len() as u64;
            p.written += bitmap.rgba8().len() as u64;
            p.entries += 1;
            return Ok(Binding::Slot {
                page: p.id,
                origin,
                size: [w, h],
            });
        }
        let linear = matches!(bitmap, Texture::Image(data) if data.filter() == ImageFilter::Linear);
        let id = if linear {
            let bytes = rgba::premultiply(bitmap.rgba8());
            gpu.inner
                .queue_rgba8(w, h, &bytes, wgpu::FilterMode::Linear)?
        } else {
            gpu.inner
                .queue_rgba8(w, h, bitmap.rgba8(), wgpu::FilterMode::Nearest)?
        };
        Ok(Binding::Image {
            id,
            premultiplied: linear,
        })
    }

    fn allocate(
        &mut self,
        gpu: &mut Renderer,
        size: [u32; 2],
    ) -> Result<Option<(&mut Page, [u32; 2])>, RenderError> {
        let free = self
            .pages
            .iter_mut()
            .enumerate()
            .find_map(|(i, p)| p.shelves.allocate(size).map(|pos| (i, pos)));
        if let Some((i, pos)) = free {
            return Ok(Some((&mut self.pages[i], pos)));
        }
        self.collect(gpu)?;
        if self.pages.len() as u64 >= self.max_pages {
            return Ok(None);
        }
        let (texture, id) = gpu.inner.atlas_page(SIDE)?;
        let mut shelves = Shelves::default();
        let pos = shelves.allocate(size).expect("bounded nonempty text");
        self.pages.push(Page {
            id,
            texture,
            shelves,
            live: 0,
            written: 0,
            entries: 0,
        });
        Ok(Some((self.pages.last_mut().unwrap(), pos)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn varied_slots_never_overlap_even_after_a_failed_fit() {
        let mut shelves = Shelves::default();
        let mut mapped = vec![false; (SIDE * SIDE) as usize];
        let mut pixels = 0;
        for i in 0..1000 {
            let w = 1 + (i * 173) % 180;
            let h = 1 + (i * 29) % 41;
            if let Some([x, y]) = shelves.allocate([w, h]) {
                assert!(x + w <= SIDE && y + h <= SIDE);
                for row in y..y + h {
                    for col in x..x + w {
                        assert!(!std::mem::replace(
                            &mut mapped[(row * SIDE + col) as usize],
                            true
                        ));
                        pixels += 1;
                    }
                }
            }
        }
        assert!(pixels > SIDE * SIDE / 2);
        assert!(shelves.allocate([SIDE + 1, 5]).is_none());
        assert!(shelves.allocate([1, 0]).is_none());
    }
}
