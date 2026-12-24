use super::*;
use std::{
    cell::{Cell, RefCell},
    collections::{HashMap, HashSet},
    hash::{DefaultHasher, Hash, Hasher},
    rc::Rc,
};
use web_time::Instant;
use zest_text::TextBuffer;

pub trait ClipboardBackend {
    fn get(&mut self) -> Option<String>;
    fn set(&mut self, value: &str);
}
pub struct Context {
    pub(crate) ui: Ui,
    last: Instant,
}
pub struct Ui {
    pub(crate) io: Io,
    pub(crate) state: RefCell<State>,
    pub(crate) draw: RefCell<DrawData>,
    pub(crate) style: RefCell<Style>,
    pub(crate) font: Rc<Font>,
    pub(crate) size: Cell<f32>,
    pub(crate) cursor: Cell<Option<MouseCursor>>,
    pub(crate) nearest: Cell<bool>,
    pub(crate) clipboard: RefCell<Option<Box<dyn ClipboardBackend>>>,
    start: Instant,
}
impl Context {
    pub fn create() -> Self {
        Self {
            last: Instant::now(),
            ui: Ui {
                io: Io::initial(),
                state: RefCell::default(),
                draw: RefCell::default(),
                style: RefCell::default(),
                font: Rc::default(),
                size: Cell::new(16.),
                cursor: Cell::default(),
                nearest: Cell::default(),
                clipboard: RefCell::default(),
                start: Instant::now(),
            },
        }
    }
    pub fn io_mut(&mut self) -> &mut Io {
        &mut self.ui.io
    }
    pub fn style_mut(&mut self) -> &mut Style {
        self.ui.style.get_mut()
    }
    pub fn set_clipboard_backend(&mut self, b: impl ClipboardBackend + 'static) {
        self.ui.clipboard.replace(Some(Box::new(b)));
    }
    pub fn load_font(&mut self, path: &str) -> bool {
        Rc::get_mut(&mut self.ui.font).is_some_and(|f| f.load(path))
    }
    /// Добавляет встроенный шрифт без обращения к файловой системе.
    pub fn load_font_bytes(&mut self, bytes: &'static [u8]) -> bool {
        Rc::get_mut(&mut self.ui.font).is_some_and(|font| font.load_bytes(bytes))
    }
    pub fn font_atlas(&self, size: f32) -> Atlas {
        let mut atlas = Atlas::default();
        for c in (32..=255).chain(0x400..=0x52f).filter_map(char::from_u32) {
            atlas.glyph(&self.ui.font, c, size.round().clamp(1., 256.) as u32);
        }
        atlas
    }
    pub fn frame(&mut self) -> &Ui {
        let now = Instant::now();
        let ui = &mut self.ui;
        ui.io.dt = (now - self.last).as_secs_f32().max(0.000001);
        self.last = now;
        ui.io.begin();
        let data = ui.draw.get_mut();
        data.display = ui.io.display;
        data.scale = ui.io.scale;
        for layer in &mut data.layers {
            layer.clear();
        }
        if data.atlas.full() {
            data.atlas = Atlas::default();
        }
        activate(ui.font.clone(), ui.size.get());
        ui.state.get_mut().begin(&mut ui.io);
        ui.begin_menus();
        ui
    }
    pub fn render(&mut self) -> &mut DrawData {
        let state = self.ui.state.get_mut();
        state.menus.finish(&mut state.popups);
        if !self.ui.io.buttons.contains(&MouseButton::Left) {
            state.active = 0;
        }
        if !self.ui.io.text.get() {
            state.edit = None;
            state.focus = 0;
        }
        self.ui.io.end();
        self.ui.draw.get_mut()
    }
}
#[derive(Default)]
pub(crate) struct State {
    pub windows: Vec<Panel>,
    pub saved: HashMap<u64, Stored>,
    pub clips: Vec<Bounds>,
    pub ids: Vec<u64>,
    pub disabled: usize,
    pub last: Item,
    pub active: u64,
    pub focus: u64,
    pub focus_next: bool,
    pub text_fields: Vec<u64>,
    pub hovered: bool,
    pub stationary: f32,
    pub width: Option<f32>,
    pub widths: Vec<f32>,
    pub wraps: Vec<f32>,
    pub edit: Option<(u64, TextBuffer)>,
    pub frame: usize,
    pub toggles: HashMap<u64, bool>,
    pub popups: Vec<crate::popup::Popup>,
    pub menus: crate::menu::Menus,
    pub tabs: Vec<TabRow>,
    pub selected: HashMap<u64, u64>,
    pub stack: Vec<HitRegion>,
    pub blocked_click: bool,
    pub bar_drag: Option<(u64, usize)>,
    pub target: Option<u64>,
    pub scroll_target: Option<u64>,
    pub occurrences: HashMap<u64, u32>,
    pub edited: HashSet<u64>,
    pub previous_focus: u64,
    pub dragging: Option<(u64, V, bool)>,
}
impl State {
    pub fn window(&self) -> &Panel {
        self.windows
            .last()
            .expect("Корневое окно ZEST должно существовать")
    }
    pub fn current(&mut self) -> &mut Panel {
        self.windows
            .last_mut()
            .expect("Корневое окно ZEST должно существовать")
    }
    pub fn id(&self, key: impl Hash) -> u64 {
        let mut h = DefaultHasher::new();
        self.window().id.hash(&mut h);
        self.ids.hash(&mut h);
        key.hash(&mut h);
        h.finish()
    }
    fn hit_test(&mut self, io: &mut Io) {
        // Слой важнее порядка вызова, иначе список под меню перехватит выбор строки.
        let mouse = point(io.mouse);
        let top = self
            .stack
            .iter()
            .filter(|r| r.clip.contains(mouse))
            .max_by_key(|r| r.layer);
        self.target = top.map(|r| r.id);
        self.scroll_target = top.and_then(|r| r.scroll);
        self.blocked_click = false;
        if !io.buttons.contains(&MouseButton::Left) {
            self.bar_drag = None;
        }
        if io.left_pressed() {
            self.focus = 0;
            let depth = top.map_or(0, |r| r.popup_depth);
            if depth < self.popups.len() && !self.menus.owns_hit(&self.popups, self.target, mouse) {
                self.popups.truncate(depth);
                self.blocked_click = true;
                io.consume_click();
            } else if let Some((id, axis)) = top.and_then(|r| Some((r.id, r.bar?))) {
                self.bar_drag = Some((id, axis));
                io.consume_click();
            }
        }
        self.stack.clear();
    }
    fn begin(&mut self, io: &mut Io) {
        self.frame = self.frame.wrapping_add(1);
        self.stationary = if io.mouse_delta() == [0.; 2] && !io.left_pressed() {
            self.stationary + io.dt
        } else {
            0.
        };
        self.windows.clear();
        self.windows.push(Panel::root(io.display));
        self.previous_focus = self.focus;
        if io.tab_pressed()
            && let Some(index) = self.text_fields.iter().position(|&id| id == self.focus)
        {
            let count = self.text_fields.len();
            let delta = if io.key_shift() { count - 1 } else { 1 };
            self.focus = self.text_fields[(index + delta) % count];
        }
        self.text_fields.clear();
        self.occurrences.clear();
        self.hovered = false;
        self.last = Item::default();
        self.hit_test(io);
        if !io.buttons.contains(&MouseButton::Left) {
            self.dragging = None;
        }
        if self.frame.is_multiple_of(120) {
            self.saved
                .retain(|_, s| self.frame.wrapping_sub(s.seen) < 600);
        }
    }
}
impl Ui {
    pub fn time(&self) -> f64 {
        self.start.elapsed().as_secs_f64()
    }
    pub fn frame_count(&self) -> usize {
        self.state.borrow().frame
    }
    pub(crate) fn id(&self, key: &str) -> u64 {
        self.state
            .borrow()
            .id(key.split_once("###").map_or(key, |(_, id)| id))
    }
}
