use super::*;
use ab_glyph::{Font as _, FontArc, ScaleFont};
use std::{cell::RefCell, collections::HashMap, rc::Rc};

thread_local! {
 static CURRENT: RefCell<Option<(Rc<Font>,f32)>>=const{RefCell::new(None)};
}

pub(crate) fn activate(font: Rc<Font>, size: f32) {
    CURRENT.with(|v| v.replace(Some((font, size))));
}
pub fn measure(text: &str, wrap: f32) -> V {
    CURRENT.with(|v| {
        v.borrow().as_ref().map_or([0.; 2], |(font, size)| {
            font.calc_text_size(*size, f32::MAX, wrap, text)
        })
    })
}

pub struct Font {
    faces: Vec<FontArc>,
    widths: RefCell<HashMap<char, (usize, f32)>>,
}
impl Default for Font {
    fn default() -> Self {
        let base = FontArc::try_from_slice(include_bytes!("../../../assets/fonts/NotoSans.ttf"))
            .expect("Некорректный встроенный шрифт ZEST");
        Self {
            faces: vec![base],
            widths: RefCell::default(),
        }
    }
}
impl Font {
    pub fn load(&mut self, path: &str) -> bool {
        let Some(face) = std::fs::read(path)
            .ok()
            .and_then(|bytes| FontArc::try_from_vec(bytes).ok())
        else {
            return false;
        };
        self.faces.insert(self.faces.len() - 1, face);
        self.widths.get_mut().clear();
        true
    }
    fn metrics(&self, c: char) -> (usize, f32) {
        if let Some(&value) = self.widths.borrow().get(&c) {
            return value;
        }
        let i = self
            .faces
            .iter()
            .position(|f| f.glyph_id(c).0 != 0)
            .unwrap_or(0);
        let font = self.faces[i].as_scaled(1.);
        let value = (i, font.h_advance(font.glyph_id(c)));
        self.widths.borrow_mut().insert(c, value);
        value
    }
    pub fn calc_text_size(&self, size: f32, max: f32, wrap: f32, text: impl AsRef<str>) -> V {
        let [x, y] = self.layout(text.as_ref(), size, wrap, |_, _| {});
        [x.min(max), y]
    }
    pub(crate) fn layout(
        &self,
        text: &str,
        size: f32,
        wrap: f32,
        mut emit: impl FnMut(char, V),
    ) -> V {
        let mut pos = [0., 0.];
        let mut w = 0f32;
        for c in text.chars() {
            if c == '\r' {
                continue;
            }
            let width = if c == '\t' {
                size * 2.
            } else {
                self.metrics(c).1 * size
            };
            if c == '\n' || (wrap > 0. && pos[0] > 0. && pos[0] + width > wrap) {
                pos = [0., pos[1] + size];
            }
            if c == '\n' {
                continue;
            }
            if !c.is_whitespace() {
                emit(c, pos);
            }
            pos[0] += width;
            w = w.max(pos[0]);
        }
        [w, pos[1] + size]
    }
}
pub(crate) const SIDE: u32 = 2048;
#[derive(Clone, Copy)]
pub struct Glyph {
    pub uv0: V,
    pub uv1: V,
    pub size: V,
    pub offset: V,
    pub advance_x: f32,
}
pub struct Atlas {
    pub pixels: Vec<u8>,
    pub glyphs: HashMap<(char, u32), Glyph>,
    pub(crate) dirty: Option<(u32, u32)>,
    x: u32,
    y: u32,
    bottom: u32,
}
impl Default for Atlas {
    fn default() -> Self {
        Self {
            pixels: vec![0; (SIDE * SIDE) as usize],
            glyphs: HashMap::new(),
            dirty: None,
            x: 1,
            y: 1,
            bottom: 1,
        }
    }
}
impl Atlas {
    pub fn side(&self) -> u32 {
        SIDE
    }
    pub(crate) fn full(&self) -> bool {
        self.bottom > SIDE - 260
    }
    pub(crate) fn glyph(&mut self, font: &Font, c: char, px: u32) -> Option<Glyph> {
        if let Some(g) = self.glyphs.get(&(c, px)) {
            return Some(*g);
        }
        let (face, advance) = font.metrics(c);
        let f = font.faces[face].as_scaled(px as f32);
        let mut glyph = f.scaled_glyph(c);
        glyph.position.y = f.ascent().round();
        let outline = f.outline_glyph(glyph);
        let b = outline
            .as_ref()
            .map(|o| o.px_bounds())
            .unwrap_or(ab_glyph::Rect {
                min: ab_glyph::point(0., 0.),
                max: ab_glyph::point(0., 0.),
            });
        let (w, h) = (b.width() as u32, b.height() as u32);
        let [x, y] = self.allocate(w, h)?;
        if let Some(o) = outline {
            o.draw(|u, v, a| {
                self.pixels[((y + v) * SIDE + x + u) as usize] = (a * 255.).round() as u8
            });
        }
        let uv = |x: u32, y: u32| [x as f32 / SIDE as f32, y as f32 / SIDE as f32];
        let info = Glyph {
            uv0: uv(x, y),
            uv1: uv(x + w, y + h),
            size: [b.width(), b.height()],
            offset: [b.min.x, b.min.y],
            advance_x: advance * px as f32,
        };
        self.glyphs.insert((c, px), info);
        Some(info)
    }
    fn allocate(&mut self, w: u32, h: u32) -> Option<[u32; 2]> {
        if self.x + w + 1 > SIDE {
            self.x = 1;
            self.y = self.bottom;
        }
        if self.y + h + 1 > SIDE || self.x + w + 1 > SIDE {
            return None;
        }
        let start = [self.x, self.y];
        self.x += w + 2;
        self.bottom = self.bottom.max(self.y + h + 2).min(SIDE);
        self.dirty = Some((self.dirty.map_or(self.y, |d| d.0), self.bottom));
        Some(start)
    }
}
impl Ui {
    pub fn current_font(&self) -> &Font {
        &self.font
    }
    pub fn current_font_size(&self) -> f32 {
        self.size.get()
    }
    pub fn with_font_and_size<R>(&self, size: f32, f: impl FnOnce() -> R) -> R {
        let old = self.size.replace(size);
        activate(self.font.clone(), size);
        let result = f();
        self.size.set(old);
        activate(self.font.clone(), old);
        result
    }
    pub fn text_line_height(&self) -> f32 {
        self.size.get()
    }
    pub fn text_line_height_with_spacing(&self) -> f32 {
        self.size.get() + self.style.borrow().item_spacing[1]
    }
    pub fn frame_height(&self) -> f32 {
        self.size.get() + 2. * self.style.borrow().frame_padding[1]
    }
}
