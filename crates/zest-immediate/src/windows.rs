use super::*;
use bitflags::bitflags;

bitflags! {
    /// Настройки поведения, заголовка и прокрутки окна.
    #[derive(Default, Clone, Copy, Debug)]
    pub struct WindowFlags: u32 {
        /// Подбирает размер окна под содержимое.
        const ALWAYS_AUTO_RESIZE = 1 << 0;
        /// Разрешает горизонтальную прокрутку широкого содержимого.
        const HORIZONTAL_SCROLLBAR = 1 << 1;
        /// Флаг совместимости. Порядок окон в слое задаётся порядком объявления.
        const NO_BRING_TO_FRONT_ON_FOCUS = 1 << 2;
        /// Флаг совместимости. Заголовок не поддерживает сворачивание окна.
        const NO_COLLAPSE = 1 << 3;
        /// Флаг совместимости. Окна этого API располагаются независимо.
        const NO_DOCKING = 1 << 4;
        /// Флаг совместимости. Появление окна само по себе не переводит фокус в поле.
        const NO_FOCUS_ON_APPEARING = 1 << 5;
        /// Отключает перетаскивание окна за заголовок.
        const NO_MOVE = 1 << 6;
        /// Исключает поля этого окна из обхода клавишей Tab.
        const NO_NAV = 1 << 7;
        /// Отключает изменение размера перетаскиванием нижнего правого угла.
        const NO_RESIZE = 1 << 8;
        /// Флаг совместимости. Состояние окна живёт в контексте без записи на диск.
        const NO_SAVED_SETTINGS = 1 << 9;
        /// Скрывает полосы прокрутки.
        const NO_SCROLLBAR = 1 << 10;
        /// Отключает изменение смещения колёсиком в этом окне.
        const NO_SCROLL_WITH_MOUSE = 1 << 11;
        /// Скрывает заголовок и отключает перемещение за него.
        const NO_TITLE_BAR = 1 << 12;
    }
    /// Настройки проверки положения указателя относительно окна.
    #[derive(Clone, Copy)]
    pub struct WindowHoveredFlags: u8 {
        /// Учитывает наведение внутри области окна при попадании в дочернее окно.
        const CHILD_WINDOWS = 1;
    }
    /// Выбор области поиска всплывающего окна.
    #[derive(Clone, Copy)]
    pub struct PopupQueryFlags: u8 {
        /// Проверяет, открыто ли хотя бы одно всплывающее окно, независимо от ключа.
        const ANY_POPUP = 1;
    }
}

/// Условие применения запрошенной позиции или размера окна.
#[derive(Clone, Copy)]
pub enum Condition {
    /// Применять при каждом объявлении окна.
    Always,
    /// Применять при первом показе и после пропущенного кадра.
    Appearing,
    /// Применять при отсутствии сохранённой геометрии окна в контексте.
    FirstUseEver,
    /// Применять один раз, пока контекст помнит это окно.
    Once,
}

#[derive(Clone, Copy, Default)]
pub(crate) struct Stored {
    pub origin: V,
    pub size: V,
    pub max: f32,
    pub scroll_x: f32,
    pub max_x: f32,
    pub scroll: f32,
    pub seen: usize,
}
pub(crate) struct HitRegion {
    pub id: u64,
    pub clip: Bounds,
    pub layer: usize,
    pub popup_depth: usize,
    pub scroll: Option<u64>,
    pub bar: Option<usize>,
}
pub(crate) struct Panel {
    pub id: u64,
    pub origin: V,
    pub size: V,
    pub pos: V,
    pub extent: V,
    pub pad: V,
    pub indent: f32,
    pub line_end: f32,
    pub clip: Bounds,
    pub scroll: f32,
    pub max: f32,
    pub scroll_x: f32,
    pub max_x: f32,
    pub next_scroll: Option<f32>,
    pub layer: usize,
    pub child: bool,
    pub popup: bool,
    pub auto: bool,
    pub appearing: bool,
    pub bars: bool,
    pub horizontal: bool,
    pub nav: bool,
    pub clips: Vec<Bounds>,
    pub parent_item: Item,
}
impl Panel {
    pub fn root(size: V) -> Self {
        Self {
            id: 0,
            origin: [0.; 2],
            size,
            pos: [0.; 2],
            extent: [0.; 2],
            pad: [0.; 2],
            indent: 0.,
            line_end: 0.,
            clip: rect([0.; 2], size),
            scroll: 0.,
            max: 0.,
            next_scroll: None,
            layer: 1,
            child: false,
            popup: false,
            auto: false,
            appearing: false,
            bars: false,
            horizontal: false,
            nav: true,
            scroll_x: 0.,
            max_x: 0.,
            clips: Vec::new(),
            parent_item: Item::default(),
        }
    }
    pub fn base(&self) -> V {
        sub(self.origin, [self.scroll_x, self.scroll])
    }
}
/// Настройки окна. Создайте его через [Ui::window], затем вызовите [Self::build] или [Self::begin].
///
/// ```
/// use zest_immediate::{Condition, Context};
///
/// let mut ctx = Context::create();
/// ctx.io_mut().set_display_size([640., 400.]);
/// let ui = ctx.frame();
/// let mut open = true;
/// let size = ui.window("Монитор###monitor")
///     .size([360., 220.], Condition::FirstUseEver)
///     .opened(&mut open)
///     .build(|| ui.window_size());
/// assert_eq!(size, Some([360., 220.]));
/// ctx.render();
/// ```
pub struct Window<'a> {
    ui: &'a Ui,
    name: String,
    flags: WindowFlags,
    origin: Option<(V, Condition)>,
    size: Option<(V, Condition)>,
    open: Option<&'a mut bool>,
    child: bool,
    pub(crate) popup: bool,
    border: bool,
    focus: bool,
    pub(crate) tooltip: bool,
}
/// Вложенная область с собственной прокруткой и отсечением по границам родителя.
pub struct Child<'a>(Window<'a>);
impl Child<'_> {
    /// Задаёт размеры в логических пикселях. Ноль занимает свободное место,
    /// отрицательное значение оставляет отступ от края.
    pub fn size(mut self, v: V) -> Self {
        self.0.size = Some((v, Condition::Always));
        self
    }
    /// Включает рамку и внутренние отступы темы.
    pub fn border(mut self, v: bool) -> Self {
        self.0.border = v;
        self
    }
    /// Заменяет флаги поведения вложенной области.
    pub fn flags(mut self, f: WindowFlags) -> Self {
        self.0.flags = f;
        self
    }
    /// Открывает область и вызывает замыкание, если она видима. Передавайте тот же [Ui],
    /// в котором создали область через [Ui::child_window].
    pub fn build<R>(self, ui: &Ui, f: impl FnOnce() -> R) -> Option<R> {
        let _scope = self.0.begin()?;
        if ui.state.borrow().window().clip.is_empty() {
            return None;
        }
        Some(f())
    }
}
impl<'a> Window<'a> {
    /// Задаёт ширину и высоту окна и условие применения этих размеров.
    pub fn size(mut self, v: V, c: Condition) -> Self {
        self.size = Some((v, c));
        self
    }
    /// Задаёт экранную позицию верхнего левого угла окна и условие перемещения.
    pub fn position(mut self, v: V, c: Condition) -> Self {
        self.origin = Some((v, c));
        self
    }
    /// Заменяет набор [WindowFlags] для этого окна.
    pub fn flags(mut self, f: WindowFlags) -> Self {
        self.flags = f;
        self
    }
    /// Связывает видимость окна с переменной. Кнопка закрытия в заголовке сбрасывает её.
    pub fn opened(mut self, v: &'a mut bool) -> Self {
        self.open = Some(v);
        self
    }
    /// При значении `true` помещает окно в слой над обычными окнами.
    pub fn focused(mut self, v: bool) -> Self {
        self.focus = v;
        self
    }
    /// Выполняет замыкание в открытом окне. Возвращает `None`, если оно закрыто.
    pub fn build<R>(self, f: impl FnOnce() -> R) -> Option<R> {
        let _scope = self.begin()?;
        Some(f())
    }
    /// Открывает область окна на время жизни возвращённого значения.
    /// Не создаёт область для закрытого окна или неактивного всплывающего окна.
    pub fn begin(mut self) -> Option<Scope<'a>> {
        let ui = self.ui;
        if self.open.as_deref() == Some(&false) {
            return None;
        }
        let id = if self.child {
            ui.id(&self.name)
        } else {
            window_id(&self.name)
        };
        let old = ui
            .state
            .borrow()
            .saved
            .get(&id)
            .copied()
            .unwrap_or_default();
        let appearing = old.seen == 0 || old.seen != ui.frame_count().wrapping_sub(1);
        let mut panel = self.layout(id, old, appearing)?;
        if panel.layer >= 4 {
            let mut draw = ui.draw.borrow_mut();
            if draw.layers.len() <= panel.layer {
                draw.layers.resize_with(panel.layer + 1, Vec::new);
            }
        }
        self.interact(&mut panel);
        let a = panel.origin;
        let b = add(a, panel.size);
        let screen = rect([0.; 2], ui.io.display);
        let mut s = ui.state.borrow_mut();
        let limit = if self.child { s.window().clip } else { screen };
        panel.clip = limit
            .intersection(&rect(a, b))
            .unwrap_or_else(|| rect(a, a));
        if !self.tooltip {
            let popup_depth =
                s.windows.iter().filter(|w| w.popup).count() + usize::from(self.popup);
            let scroll = if (panel.max > 0. || panel.max_x > 0.)
                && !self.flags.contains(WindowFlags::NO_SCROLL_WITH_MOUSE)
            {
                Some(id)
            } else if self.child {
                s.windows
                    .iter()
                    .rev()
                    .find(|w| w.max > 0. || w.max_x > 0.)
                    .map(|w| w.id)
            } else {
                None
            };
            s.stack.push(HitRegion {
                id,
                clip: panel.clip,
                layer: panel.layer,
                popup_depth,
                scroll,
                bar: None,
            });
        }
        if !self.child {
            // Всплывающее окно не должно менять позицию следующего элемента родителя.
            panel.parent_item = std::mem::take(&mut s.last);
            panel.clips = std::mem::take(&mut s.clips);
        }
        panel.pos = add(panel.base(), panel.pad);
        panel.extent = panel.pos;
        panel.line_end = panel.pos[1];
        s.windows.push(panel);
        drop(s);
        self.decorate(a, b);
        Some(ui.scope(ScopeKind::Window))
    }
    fn layout(&self, id: u64, old: Stored, appearing: bool) -> Option<Panel> {
        let ui = self.ui;
        let s = ui.state.borrow();
        let choose = |value: Option<(V, Condition)>, saved: V, initial: V| match value {
            Some((v, Condition::Always)) => v,
            Some((v, Condition::Appearing)) if appearing => v,
            Some((v, _)) if old.seen == 0 => v,
            _ if old.seen == 0 => initial,
            _ => saved,
        };
        let mut origin = choose(self.origin, old.origin, [42., 48.]);
        let mut size = choose(self.size, old.size, [320., 220.]);
        let mut panel = Panel::root(size);
        if self.popup {
            origin = s.popups.iter().find(|p| p.id == id)?.origin;
        }
        if self.child {
            origin = s.window().pos;
            size = self.size.map_or([0.; 2], |v| v.0);
            let avail = ui.content_region_avail();
            for i in 0..2 {
                if size[i] <= 0. {
                    size[i] = (avail[i] + size[i]).max(1.);
                }
            }
        }
        panel.auto =
            self.flags.contains(WindowFlags::ALWAYS_AUTO_RESIZE) || self.popup || self.tooltip;
        if self.popup || self.tooltip {
            for i in 0..2 {
                origin[i] = origin[i].min(ui.io.display[i] - size[i]).max(0.);
            }
        }
        panel.id = id;
        panel.origin = origin;
        panel.size = size;
        panel.appearing = appearing;
        panel.pad = if self.child && !self.border {
            [0.; 2]
        } else {
            ui.style.borrow().window_padding
        };
        panel.layer = if self.tooltip {
            3
        } else if self.popup && s.windows.iter().any(|w| w.popup) {
            // Keep nested windows above later commands in their parent.
            3 + s.windows.iter().filter(|w| w.popup).count()
        } else if self.popup || self.focus {
            2
        } else if self.child {
            s.window().layer
        } else {
            1
        };
        panel.child = self.child;
        panel.popup = self.popup;
        panel.nav = !self.flags.contains(WindowFlags::NO_NAV);
        panel.horizontal = self.flags.contains(WindowFlags::HORIZONTAL_SCROLLBAR);
        if panel.horizontal {
            panel.scroll_x = old.scroll_x;
            panel.max_x = old.max_x;
        }
        panel.scroll = old.scroll;
        panel.max = old.max;
        panel.bars = !self.flags.contains(WindowFlags::NO_SCROLLBAR);
        Some(panel)
    }
    fn interact(&self, p: &mut Panel) {
        let ui = self.ui;
        let mut s = ui.state.borrow_mut();
        let m = ui.io.mouse;
        if s.scroll_target == Some(p.id) && !self.flags.contains(WindowFlags::NO_SCROLL_WITH_MOUSE)
        {
            p.wheel(ui);
        }
        if s.target == Some(p.id)
            && s.bar_drag.is_none()
            && !s.blocked_click
            && ui.io.left_pressed()
            && !p.child
            && !p.popup
        {
            let d = sub(add(p.origin, p.size), m);
            if d[0] < 12. && d[1] < 12. && !self.flags.contains(WindowFlags::NO_RESIZE) {
                s.dragging = Some((p.id, d, true));
            } else if m[1] < p.origin[1] + ui.frame_height()
                && !self
                    .flags
                    .intersects(WindowFlags::NO_MOVE | WindowFlags::NO_TITLE_BAR)
            {
                s.dragging = Some((p.id, sub(m, p.origin), false));
            }
        }
        if let Some((id, d, resize)) = s.dragging
            && id == p.id
        {
            if resize {
                p.size = sub(add(m, d), p.origin).map(|v| v.max(50.));
            } else {
                p.origin = sub(m, d);
            }
        }
    }
    fn decorate(&mut self, a: V, b: V) {
        let ui = self.ui;
        let dl = ui.get_window_draw_list();
        let st = ui.style.borrow();
        let (bg, r, w) = if self.child {
            (StyleColor::ChildBg, st.child_rounding, st.child_border_size)
        } else if self.popup || self.tooltip {
            (StyleColor::PopupBg, st.popup_rounding, st.popup_border_size)
        } else {
            (
                StyleColor::WindowBg,
                st.window_rounding,
                st.window_border_size,
            )
        };
        dl.add_rect(a, b, ui.color(bg))
            .rounding(r)
            .filled(true)
            .build();
        if self.border && w > 0. {
            dl.add_rect(a, b, ui.color(StyleColor::Border))
                .rounding(r)
                .thickness(w)
                .build();
        }
        if self.child || self.tooltip || self.flags.contains(WindowFlags::NO_TITLE_BAR) {
            return;
        }
        let h = ui.frame_height();
        dl.add_rect(a, [b[0], a[1] + h], ui.color(StyleColor::TitleBgActive))
            .filled(true)
            .build();
        dl.add_text(
            add(a, st.frame_padding),
            ui.color(StyleColor::Text),
            label(&self.name),
        );
        if let Some(open) = self.open.as_mut() {
            let x = [b[0] - h, a[1]];
            ui.set_cursor_screen_pos(x);
            if ui.invisible_button("##close", [h; 2]) {
                **open = false;
            }
            let c = ui.color(StyleColor::Text);
            dl.add_line(add(x, [6., 6.]), add(x, [h - 6., h - 6.]), c)
                .build();
            dl.add_line(add(x, [6., h - 6.]), add(x, [h - 6., 6.]), c)
                .build();
        }
        ui.set_cursor_pos(add(st.window_padding, [0., h]));
    }
}
pub(crate) fn window_id(name: &str) -> u64 {
    use std::hash::{DefaultHasher, Hash, Hasher};
    let mut hash = DefaultHasher::new();
    name.split_once("###")
        .map_or(name, |(_, k)| k)
        .hash(&mut hash);
    hash.finish()
}
impl Ui {
    /// Настраивает окно по ключу. Текст до `##` образует видимый заголовок.
    /// Суффикс `###` позволяет менять заголовок без потери состояния.
    pub fn window(&self, key: impl AsRef<str>) -> Window<'_> {
        Window {
            ui: self,
            name: key.as_ref().to_owned(),
            flags: WindowFlags::empty(),
            origin: None,
            size: None,
            open: None,
            child: false,
            popup: false,
            border: true,
            focus: false,
            tooltip: false,
        }
    }
    /// Настраивает вложенное окно от текущей позиции курсора компоновки.
    pub fn child_window(&self, key: impl AsRef<str>) -> Child<'_> {
        let mut w = self.window(key);
        w.child = true;
        w.border = false;
        Child(w)
    }
    /// Находится ли указатель над текущим окном с учётом перекрытия и перехвата ввода.
    pub fn is_window_hovered(&self) -> bool {
        self.is_window_hovered_with_flags(WindowHoveredFlags::empty())
    }
    /// Проверяет наведение с учётом выбранного режима [WindowHoveredFlags].
    pub fn is_window_hovered_with_flags(&self, flags: WindowHoveredFlags) -> bool {
        let s = self.state.borrow();
        let p = s.window();
        if s.blocked_click || s.bar_drag.is_some() || !p.clip.contains(point(self.io.mouse)) {
            return false;
        }
        if !s.popups.is_empty() && p.layer < 2 {
            return false;
        }
        s.target
            .is_none_or(|t| t == p.id || flags.contains(WindowHoveredFlags::CHILD_WINDOWS))
    }
    /// Активно ли окно приложения при наведении на текущее окно или наличии фокуса ввода.
    pub fn is_window_focused(&self) -> bool {
        self.io.focused && (self.is_window_hovered() || self.state.borrow().focus != 0)
    }
    /// Объявлено ли окно впервые или после отсутствия в предыдущем кадре.
    pub fn is_window_appearing(&self) -> bool {
        self.state.borrow().window().appearing
    }
}
