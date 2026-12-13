//! Procedural library. Only the index, user edits and pins occupy model memory.
use std::{
    collections::{BTreeSet, HashMap},
    convert::Infallible,
};
use zest::{extras::Transaction, prelude::*};

pub const COUNT: u32 = 100_000;
pub const COLORS: [(&str, Color); 8] = [
    ("Lagoon", Color::rgb(0x23d4bd)),
    ("Saffron", Color::rgb(0xf5a449)),
    ("Iris", Color::rgb(0xa38afb)),
    ("Rose", Color::rgb(0xf5678d)),
    ("Cobalt", Color::rgb(0x578cff)),
    ("Lime", Color::rgb(0xadd86b)),
    ("Pearl", Color::rgb(0xe2e9ed)),
    ("Slate", Color::rgb(0x74819a)),
];
pub const FINISHES: [&str; 4] = ["Satin", "Fluted", "Scalloped", "Woven"];

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Recipe {
    pub swatch: usize,
    pub finish: usize,
    pub bands: f32,
    pub twist: f32,
    pub roughness: f32,
    pub exposure: f32,
}
impl Recipe {
    pub fn base(id: u32) -> Self {
        let seed = id.wrapping_mul(2_654_435_761);
        Self {
            swatch: (id - 1) as usize % COLORS.len(),
            finish: ((id + 3 * (id / 8)) as usize) % FINISHES.len(),
            bands: (12 + seed % 25) as f32,
            twist: ((seed >> 9) % 70) as f32 / 10.0,
            roughness: (12 + (seed >> 16) % 57) as f32 / 100.0,
            exposure: 1.35,
        }
    }
    pub fn color(self) -> Color {
        COLORS[self.swatch].1
    }
    pub fn name(self) -> String {
        format!("{} {}", COLORS[self.swatch].0, FINISHES[self.finish])
    }
    pub fn wesl(self, id: u32) -> String {
        let [r, g, b, _] = self.color().linear();
        format!(
            "// {}   #{id:06}\nconst pigment = vec4<f32>({r:.6}, {g:.6}, {b:.6}, {:.2});\nconst relief = vec4<f32>({:.1}, {:.1}, {:.1}, {:.2});\n",
            self.name(),
            self.roughness,
            self.bands,
            self.twist,
            self.finish as f32,
            self.exposure
        )
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Entry {
    pub recipe: Recipe,
    pub pinned: bool,
}

pub struct Book {
    pub current: u32,
    pub overrides: HashMap<u32, Recipe>,
    pub pins: BTreeSet<u32>,
}
impl Default for Book {
    fn default() -> Self {
        Self {
            current: 1,
            overrides: HashMap::default(),
            pins: BTreeSet::new(),
        }
    }
}
impl Book {
    pub fn recipe(&self, id: u32) -> Recipe {
        self.overrides
            .get(&id)
            .copied()
            .unwrap_or_else(|| Recipe::base(id))
    }
    pub fn entry(&self, id: u32) -> Entry {
        Entry {
            recipe: self.recipe(id),
            pinned: self.pins.contains(&id),
        }
    }
    pub fn current(&self) -> Entry {
        self.entry(self.current)
    }
    pub fn put(&mut self, id: u32, entry: Entry) {
        self.current = id;
        if entry.recipe == Recipe::base(id) {
            self.overrides.remove(&id);
        } else {
            self.overrides.insert(id, entry.recipe);
        }
        if entry.pinned {
            self.pins.insert(id);
        } else {
            self.pins.remove(&id);
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Change {
    pub id: u32,
    pub before: Entry,
    pub after: Entry,
}
impl Transaction<Book> for Change {
    type Error = Infallible;
    fn apply(&mut self, book: &mut Book) -> Result<(), Self::Error> {
        book.put(self.id, self.after);
        Ok(())
    }
    fn revert(&mut self, book: &mut Book) -> Result<(), Self::Error> {
        book.put(self.id, self.before);
        Ok(())
    }
}
