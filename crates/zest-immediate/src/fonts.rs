use super::*;
use ab_glyph::{Font as _, FontArc, ScaleFont};
use std::{cell::RefCell, collections::HashMap, rc::Rc};

thread_local! {
 static CURRENT: RefCell<Option<(Rc<Font>,f32)>>=const{RefCell::new(None)};
}

pub(crate) fn activate(font: Rc<Font>, size: f32) {
    CURRENT.with(|v| v.replace(Some((font, size))));
}
/// Измеряет текст шрифтом, активным на текущем потоке. До первого кадра возвращает
/// нулевой размер. Положительный `wrap` задаёт ширину переноса в логических пикселях.
pub fn measure(text: &str, wrap: f32) -> V {
    CURRENT.with(|v| {
        v.borrow().as_ref().map_or([0.; 2], |(font, size)| {
            font.calc_text_size(*size, f32::MAX, wrap, text)
        })
    })
}

/// Встроенная гарнитура для интерфейса и внешних систем отрисовки текста.
pub static DEFAULT_FONT_BYTES: &[u8] = include_bytes!("../../../assets/fonts/NotoSans.ttf");

/// Набор гарнитур с кэшем метрик. Последней используется встроенная гарнитура.
pub struct Font {
    faces: Vec<FontArc>,
    widths: RefCell<HashMap<char, (usize, f32)>>,
    rtl_labels: RefCell<HashMap<String, Rc<str>>>,
}
impl Default for Font {
    fn default() -> Self {
        let base = FontArc::try_from_slice(DEFAULT_FONT_BYTES)
            .expect("Некорректный встроенный шрифт ZEST");
        Self {
            faces: vec![base],
            widths: RefCell::default(),
            rtl_labels: RefCell::default(),
        }
    }
}
impl Font {
    /// Добавляет гарнитуру перед встроенной. Ошибка чтения или разбора файла даёт `false`.
    pub fn load(&mut self, path: &str) -> bool {
        let Some(face) = std::fs::read(path)
            .ok()
            .and_then(|bytes| FontArc::try_from_vec(bytes).ok())
        else {
            return false;
        };
        self.add_face(face);
        true
    }
    pub(crate) fn load_bytes(&mut self, bytes: &'static [u8]) -> bool {
        let Ok(face) = FontArc::try_from_slice(bytes) else {
            return false;
        };
        self.add_face(face);
        true
    }
    fn add_face(&mut self, face: FontArc) {
        self.faces.insert(self.faces.len() - 1, face);
        self.widths.get_mut().clear();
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
    /// Возвращает ширину и высоту текста. Положительный `wrap` задаёт перенос по символам,
    /// `max` ограничивает только возвращаемую ширину. Пустой текст занимает строку.
    pub fn calc_text_size(&self, size: f32, max: f32, wrap: f32, text: impl AsRef<str>) -> V {
        let [x, y] = self.layout(text.as_ref(), size, wrap, |_, _| {});
        [x.min(max), y]
    }
    // Меняется только последовательность глифов. Строки ввода и поиска остаются логическими.
    fn visual_label(&self, text: &str) -> Option<Rc<str>> {
        if text.is_ascii() || !text.chars().any(|c| matches!(c, '\u{0600}'..='\u{06ff}')) {
            return None;
        }
        if let Some(label) = self.rtl_labels.borrow().get(text) {
            return Some(label.clone());
        }
        let shaped = arabic::reshape(text, arabic::Direction::Logical);
        let mut result = String::with_capacity(shaped.len());
        for (index, line) in shaped.split('\n').enumerate() {
            if index > 0 {
                result.push('\n');
            }
            let bidi = unicode_bidi::ParagraphBidiInfo::new(line, None);
            result.push_str(&bidi.reorder_line(0..line.len()));
        }
        let label: Rc<str> = Rc::from(result);
        if text.len() <= 1024 {
            let mut cache = self.rtl_labels.borrow_mut();
            if cache.len() >= 512 {
                cache.clear();
            }
            cache.insert(text.to_owned(), label.clone());
        }
        Some(label)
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
        let label = self.visual_label(text);
        for c in label.as_deref().unwrap_or(text).chars() {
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
/// Метрики и область растрового глифа в атласе.
#[derive(Clone, Copy)]
pub struct Glyph {
    /// Нормализованные координаты верхнего левого угла глифа.
    pub uv0: V,
    /// Нормализованные координаты нижнего правого угла глифа.
    pub uv1: V,
    /// Ширина и высота растра в пикселях атласа.
    pub size: V,
    /// Смещение растра от позиции символа в пикселях.
    pub offset: V,
    /// Горизонтальный шаг до следующего символа в пикселях.
    pub advance_x: f32,
}
/// Квадратный атлас масок глифов. Каждому пикселю соответствует один байт покрытия.
pub struct Atlas {
    /// Строки маски слева направо, начиная с верхней. Значение 255 означает полное покрытие.
    pub pixels: Vec<u8>,
    /// Размещённые глифы по паре из символа и размера шрифта в пикселях.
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
    /// Ширина и высота атласа в пикселях.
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
    /// Возвращает шрифт текущего интерфейса.
    pub fn current_font(&self) -> &Font {
        &self.font
    }
    /// Текущий размер шрифта в логических пикселях.
    pub fn current_font_size(&self) -> f32 {
        self.size.get()
    }
    /// На время вызова меняет размер шрифта интерфейса и размер для [measure].
    pub fn with_font_and_size<R>(&self, size: f32, f: impl FnOnce() -> R) -> R {
        let old = self.size.replace(size);
        activate(self.font.clone(), size);
        let result = f();
        self.size.set(old);
        activate(self.font.clone(), old);
        result
    }
    /// Высота одной строки текста без интервала.
    pub fn text_line_height(&self) -> f32 {
        self.size.get()
    }
    /// Высота строки с вертикальным интервалом между элементами.
    pub fn text_line_height_with_spacing(&self) -> f32 {
        self.size.get() + self.style.borrow().item_spacing[1]
    }
    /// Высота однострочного элемента с верхним и нижним внутренними отступами.
    pub fn frame_height(&self) -> f32 {
        self.size.get() + 2. * self.style.borrow().frame_padding[1]
    }
}
