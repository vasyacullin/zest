//! Two bounded generations of exact Swash mask results. A jump in a long
//! document can evict old glyphs without a per-glyph LRU list or a global lock.
use super::RasterError;
use std::{collections::HashMap, sync::Arc};
use swash::{
    scale::{
        Render, Scaler, Source,
        image::{Content, Image},
    },
    zeno::{Format, Vector},
};

const DEFAULT_BUDGET: usize = 1024 * 1024;
const GENERATION_LIMIT: usize = 2048;

/// Hash table overhead and layout objects are outside this budget. Hit and
/// miss counters include blank outlines and survive a memory trim.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GlyphCacheStats {
    /// Lookups served from either cache generation.
    pub hits: u64,
    /// Lookups that required a mask calculation, including results that bypass storage.
    pub misses: u64,
    /// Number of cached glyph keys in both generations, including blank glyphs.
    pub entries: usize,
    /// Sum of pixel capacities and normalized variation coordinates charged
    /// to the cache. Shared coordinates are conservatively charged per glyph.
    pub bytes: usize,
    /// Configured limit in bytes for the combined generations. Zero disables retention.
    pub budget: usize,
}

#[derive(Clone, PartialEq, Eq, Hash)]
pub(super) struct Face {
    data: u64,
    index: u32,
    size: u32,
    coords: Arc<[i16]>,
}

impl Face {
    pub fn new(data: u64, index: u32, size: f32, coords: &[i16]) -> Self {
        Self {
            data,
            index,
            size: size.to_bits(),
            coords: coords.into(),
        }
    }
}

#[derive(PartialEq, Eq, Hash)]
struct Key {
    face: Face,
    glyph: u16,
    // Only the integer translation is excluded. Keep the exact fractional
    // baseline in each direction to avoid changes in hinting or antialiasing.
    x: u32,
    y: u32,
}

#[derive(Default)]
struct Generation {
    items: HashMap<Key, Option<Arc<Image>>>,
    bytes: usize,
}

pub(super) struct Cache {
    hot: Generation,
    cold: Generation,
    budget: usize,
    hits: u64,
    misses: u64,
}

impl Default for Cache {
    fn default() -> Self {
        Self {
            hot: Generation::default(),
            cold: Generation::default(),
            budget: DEFAULT_BUDGET,
            hits: 0,
            misses: 0,
        }
    }
}

impl Cache {
    pub fn stats(&self) -> GlyphCacheStats {
        GlyphCacheStats {
            hits: self.hits,
            misses: self.misses,
            entries: self.hot.items.len() + self.cold.items.len(),
            bytes: self.hot.bytes + self.cold.bytes,
            budget: self.budget,
        }
    }

    pub fn clear(&mut self) {
        self.hot = Generation::default();
        self.cold = Generation::default();
    }
    pub fn set_budget(&mut self, bytes: usize) {
        if self.budget != bytes {
            self.clear();
            self.budget = bytes;
        }
    }

    pub fn mask(
        &mut self,
        scaler: &mut Scaler<'_>,
        face: &Face,
        glyph: u16,
        x: f32,
        y: f32,
    ) -> Result<Option<Arc<Image>>, RasterError> {
        let key = Key {
            face: face.clone(),
            glyph,
            x: x.to_bits(),
            y: y.to_bits(),
        };
        if let Some(entry) = self
            .hot
            .items
            .get(&key)
            .or_else(|| self.cold.items.get(&key))
        {
            self.hits += 1;
            return Ok(entry.clone());
        }
        self.misses += 1;
        let image = Render::new(&[Source::Outline])
            .format(Format::Alpha)
            .offset(Vector::new(x, y))
            .render(scaler, glyph)
            .map(Arc::new);
        let mut bytes = std::mem::size_of_val(face.coords.as_ref());
        if let Some(image) = &image {
            let p = image.placement;
            let pixels = (p.width as usize)
                .checked_mul(p.height as usize)
                .ok_or(RasterError::LayoutTooLarge)?;
            if image.content != Content::Mask || image.data.len() != pixels {
                return Err(RasterError::InvalidRaster);
            }
            bytes += image.data.capacity();
        }
        let limit = self.budget / 2;
        if limit > 0 && bytes <= limit {
            if self.hot.items.len() == GENERATION_LIMIT || self.hot.bytes + bytes > limit {
                self.cold = std::mem::take(&mut self.hot);
            }
            self.hot.items.insert(key, image.clone());
            self.hot.bytes += bytes;
        }
        Ok(image)
    }
}
