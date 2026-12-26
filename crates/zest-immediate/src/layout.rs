use super::*;
use std::{hash::Hash, ops::Range};

#[derive(Default, Clone, Copy)]
pub(crate) struct Item {
    pub id: u64,
    pub a: V,
    pub b: V,
    pub hovered: bool,
    pub clicked: bool,
    pub released: bool,
}

/// Временная область интерфейса. При выходе из области видимости восстанавливает
/// предыдущую компоновку или состояние. Храните значение до последнего дочернего
/// виджета и закрывайте вложенные области в обратном порядке.
pub struct Scope<'a> {
    pub(crate) ui: &'a Ui,
    pub(crate) kind: ScopeKind,
}
pub(crate) enum ScopeKind {
    Id,
    Disabled(bool),
    Width,
    Wrap,
    Group(V, V),
    Menu,
    TabRow,
    Tab(V),
    Window,
}
impl Drop for Scope<'_> {
    fn drop(&mut self) {
        use ScopeKind::*;
        let ui = self.ui;
        match self.kind {
            Id => {
                ui.state.borrow_mut().ids.pop();
            }
            Disabled(d) => ui.state.borrow_mut().disabled -= usize::from(d),
            Width => {
                ui.state.borrow_mut().widths.pop();
            }
            Wrap => {
                ui.state.borrow_mut().wraps.pop();
            }
            Group(a, prev) => {
                let mut s = ui.state.borrow_mut();
                let b = s.window().extent;
                s.current().extent = [prev[0].max(b[0]), prev[1].max(b[1])];
                s.last.a = a;
                s.last.b = b;
            }
            Menu => ui.end_menu_group(),
            Window => ui.end_window(),
            TabRow => ui.end_tabs(),
            Tab(pos) => ui.end_tab(pos),
        }
    }
}
impl Ui {
    pub(crate) fn scope(&self, kind: ScopeKind) -> Scope<'_> {
        Scope { ui: self, kind }
    }
    /// Добавляет ключ в путь идентификаторов. Удобно для повторяющихся подписей в списке.
    pub fn push_id(&self, key: impl Hash) -> Scope<'_> {
        let mut s = self.state.borrow_mut();
        let id = s.id(key);
        s.ids.push(id);
        self.scope(ScopeKind::Id)
    }
    /// Задаёт ширину элементов в этой области. Отрицательное значение оставляет отступ справа.
    pub fn push_item_width(&self, v: f32) -> Scope<'_> {
        self.state.borrow_mut().widths.push(v);
        self.scope(ScopeKind::Width)
    }
    /// Задаёт ширину следующего элемента, который запрашивает ширину, например ползунка.
    pub fn set_next_item_width(&self, v: f32) {
        self.state.borrow_mut().width = Some(v);
    }
    pub(crate) fn width(&self) -> f32 {
        let avail = self.content_region_avail()[0];
        let mut s = self.state.borrow_mut();
        let w = s
            .width
            .take()
            .or(s.widths.last().copied())
            .unwrap_or(avail * 0.65);
        if w < 0. {
            (avail + w).max(1.)
        } else {
            w.max(1.)
        }
    }
    /// Переносит текст у заданной локальной координаты X. При неположительном значении
    /// используется оставшаяся ширина области.
    pub fn push_text_wrap_pos(&self, v: f32) -> Scope<'_> {
        self.state.borrow_mut().wraps.push(v);
        self.scope(ScopeKind::Wrap)
    }
    /// Блокирует взаимодействие с элементами области, если условие истинно.
    pub fn begin_disabled_with_cond(&self, c: bool) -> Scope<'_> {
        self.state.borrow_mut().disabled += usize::from(c);
        self.scope(ScopeKind::Disabled(c))
    }
    /// Блокирует взаимодействие с элементами до закрытия области.
    pub fn begin_disabled(&self) -> Scope<'_> {
        self.begin_disabled_with_cond(true)
    }
    /// Объединяет границы следующих элементов. После закрытия группы её прямоугольник
    /// доступен через [Self::item_rect_min] и [Self::item_rect_max].
    pub fn begin_group(&self) -> Scope<'_> {
        let mut s = self.state.borrow_mut();
        let p = s.current();
        let old = p.extent;
        p.extent = p.pos;
        self.scope(ScopeKind::Group(p.pos, old))
    }
    /// Объявляет группу, закрывает её и возвращает результат замыкания.
    pub fn group<R>(&self, f: impl FnOnce() -> R) -> R {
        let _group = self.begin_group();
        f()
    }
    /// Экранная позиция верхнего левого угла текущего окна в логических пикселях.
    pub fn window_pos(&self) -> V {
        self.state.borrow().window().origin
    }
    /// Размеры текущего окна в логических пикселях.
    pub fn window_size(&self) -> V {
        self.state.borrow().window().size
    }
    /// Перемещает начало текущего окна вместе с курсором компоновки.
    pub fn set_window_pos(&self, v: V) {
        let mut s = self.state.borrow_mut();
        let p = s.current();
        p.pos = add(p.pos, sub(v, p.origin));
        p.origin = v;
    }
    /// Экранная позиция следующего элемента в логических пикселях.
    pub fn cursor_screen_pos(&self) -> V {
        self.state.borrow().window().pos
    }
    /// Позиция следующего элемента относительно начала прокручиваемого содержимого.
    pub fn cursor_pos(&self) -> V {
        let s = self.state.borrow();
        let p = s.window();
        sub(p.pos, p.base())
    }
    /// Горизонтальная позиция курсора компоновки в локальных координатах.
    pub fn cursor_pos_x(&self) -> f32 {
        self.cursor_pos()[0]
    }
    /// Переносит курсор компоновки по горизонтали в локальных координатах.
    pub fn set_cursor_pos_x(&self, v: f32) {
        let mut s = self.state.borrow_mut();
        let p = s.current();
        p.pos[0] = p.base()[0] + v;
    }
    /// Задаёт экранную позицию следующего элемента и начинает строку на этой высоте.
    pub fn set_cursor_screen_pos(&self, v: V) {
        let mut s = self.state.borrow_mut();
        let p = s.current();
        p.pos = v;
        p.line_end = v[1];
    }
    /// Задаёт позицию следующего элемента относительно начала содержимого окна.
    pub fn set_cursor_pos(&self, v: V) {
        let base = self.state.borrow().window().base();
        self.set_cursor_screen_pos(add(base, v));
    }
    /// Оставшиеся ширина и высота от курсора до внутренних границ области.
    pub fn content_region_avail(&self) -> V {
        let s = self.state.borrow();
        let p = s.window();
        sub(sub(add([p.base()[0], p.origin[1]], p.size), p.pad), p.pos).map(|v| v.max(0.))
    }
    /// Продолжает строку от локальной координаты `x`. При нулевом `x` оставляет зазор
    /// `gap` после предыдущего элемента. Отрицательный зазор берётся из темы.
    pub fn same_line_with_spacing(&self, x: f32, gap: f32) {
        let mut s = self.state.borrow_mut();
        let last = s.last;
        let p = s.current();
        let gap = if gap < 0. {
            self.style.borrow().item_spacing[0]
        } else {
            gap
        };
        p.pos = [
            if x == 0. {
                last.b[0] + gap
            } else {
                p.base()[0] + x
            },
            last.a[1],
        ];
    }
    /// Помещает следующий элемент справа от предыдущего с обычным интервалом.
    pub fn same_line(&self) {
        self.same_line_with_spacing(0., -1.);
    }
    /// Продолжает строку с заданной локальной позиции по горизонтали.
    pub fn same_line_with_pos(&self, x: f32) {
        self.same_line_with_spacing(x, -1.);
    }
    /// Увеличивает горизонтальный отступ и сдвигает курсор на `px`.
    pub fn indent_by(&self, px: f32) {
        let mut s = self.state.borrow_mut();
        let p = s.current();
        p.indent += px;
        p.pos[0] += px;
    }
    /// Уменьшает отступ и возвращает курсор на `px` по горизонтали.
    pub fn unindent_by(&self, px: f32) {
        self.indent_by(-px);
    }
    /// Увеличивает отступ на высоту стандартного элемента управления.
    pub fn indent(&self) {
        self.indent_by(self.frame_height());
    }
    /// Уменьшает отступ на высоту стандартного элемента управления.
    pub fn unindent(&self) {
        self.indent_by(-self.frame_height());
    }
    /// Добавляет вертикальный интервал из темы.
    pub fn spacing(&self) {
        self.dummy([0.; 2]);
    }
    /// Резервирует одну пустую строку текста.
    pub fn new_line(&self) {
        self.dummy([0., self.text_line_height()]);
    }
    /// Рисует горизонтальную линию на всю оставшуюся ширину.
    pub fn separator(&self) {
        let item = self.item(None, [self.content_region_avail()[0], 1.]);
        self.get_window_draw_list()
            .add_rect(item.a, item.b, self.color(StyleColor::Separator))
            .filled(true)
            .build();
    }
    /// Вертикальное смещение текущего окна в логических пикселях.
    pub fn scroll_y(&self) -> f32 {
        self.state.borrow().window().scroll
    }
    /// Максимальное известное вертикальное смещение текущего окна.
    pub fn scroll_max_y(&self) -> f32 {
        self.state.borrow().window().max
    }
    /// Запрашивает вертикальное смещение окна в логических пикселях.
    pub fn set_scroll_y(&self, v: f32) {
        self.state.borrow_mut().current().next_scroll = Some(v.max(0.));
    }
    /// Прокручивает окно к нижней границе последнего элемента. Значение `0.5`
    /// помещает её посередине окна, если позволяет диапазон прокрутки.
    pub fn set_scroll_here_y(&self, ratio: f32) {
        self.set_scroll_y(
            self.item_rect_max()[1] - self.window_pos()[1] + self.scroll_y()
                - ratio * self.window_size()[1],
        );
    }
    /// Верхний левый угол последнего элемента в экранных координатах.
    pub fn item_rect_min(&self) -> V {
        self.state.borrow().last.a
    }
    /// Нижний правый угол последнего элемента в экранных координатах.
    pub fn item_rect_max(&self) -> V {
        self.state.borrow().last.b
    }
    /// Находится ли указатель над доступной для взаимодействия частью последнего элемента.
    pub fn is_item_hovered(&self) -> bool {
        self.state.borrow().last.hovered
    }
    /// Был ли указатель над интерактивным элементом, уже объявленным в этом кадре.
    pub fn is_any_item_hovered(&self) -> bool {
        self.state.borrow().hovered
    }
    /// Есть ли активный элемент или поле с фокусом.
    pub fn is_any_item_active(&self) -> bool {
        let s = self.state.borrow();
        s.active != 0 || s.focus != 0
    }
    /// Активен ли последний элемент или принадлежит ли ему фокус ввода.
    pub fn is_item_active(&self) -> bool {
        let s = self.state.borrow();
        s.last.id != 0 && (s.active == s.last.id || s.focus == s.last.id)
    }
    /// Принадлежит ли последнему элементу фокус поля ввода или меню.
    pub fn is_item_focused(&self) -> bool {
        let s = self.state.borrow();
        s.last.id != 0 && (s.focus == s.last.id || s.menus.focus == Some(s.last.id))
    }
    /// Получил ли последний элемент событие отпускания кнопки или потерял ли он фокус ввода.
    pub fn is_item_deactivated(&self) -> bool {
        let s = self.state.borrow();
        s.last.released
            || s.previous_focus != 0 && s.previous_focus == s.last.id && s.focus != s.last.id
    }
    /// Проверяет завершение редактирования последнего элемента. Положительный результат
    /// сбрасывает признак редактирования для этого элемента.
    pub fn is_item_deactivated_after_edit(&self) -> bool {
        if !self.is_item_deactivated() {
            return false;
        }
        let mut s = self.state.borrow_mut();
        let id = s.last.id;
        s.edited.remove(&id)
    }
    /// Нажата ли левая кнопка мыши над последним элементом в этом кадре.
    pub fn is_item_clicked(&self) -> bool {
        self.is_item_clicked_with_button(MouseButton::Left)
    }
    /// Нажата ли указанная кнопка мыши над последним элементом в этом кадре.
    pub fn is_item_clicked_with_button(&self, b: MouseButton) -> bool {
        self.is_item_hovered() && self.is_mouse_clicked(b)
    }
    /// Пересекает ли заданный экранный прямоугольник видимую область текущего окна.
    pub fn is_rect_visible_ex(&self, a: V, b: V) -> bool {
        self.state
            .borrow()
            .window()
            .clip
            .intersection(&rect(a, b))
            .is_some()
    }
    /// Передаёт клавиатурный фокус следующему полю ввода.
    pub fn set_keyboard_focus_here(&self) {
        self.state.borrow_mut().focus_next = true;
    }
    /// Резервирует место заданного размера без рисования.
    pub fn dummy(&self, size: V) {
        self.item(None, size);
    }
    /// Размещает невидимую область и сообщает об отпускании левой кнопки внутри после нажатия.
    pub fn invisible_button(&self, id: impl AsRef<str>, size: V) -> bool {
        self.item(Some(id.as_ref()), size).clicked
    }
    pub(crate) fn item(&self, key: Option<&str>, size: V) -> Item {
        let a = self.cursor_screen_pos();
        let b = add(a, size);
        let hovered = self.is_window_hovered() && self.is_mouse_hovering_rect(a, b);
        let mut s = self.state.borrow_mut();
        let hovered = hovered
            && s.disabled == 0
            && s.clips
                .last()
                .is_none_or(|clip| clip.contains(point(self.io.mouse)));
        let id = key.map_or(0, |name| {
            let id = s.id(name.split_once("###").map_or(name, |(_, k)| k));
            let count = s.occurrences.entry(id).or_default();
            *count += 1;
            id.wrapping_add(u64::from(*count))
        });
        if hovered {
            self.io.capture.set(true);
            s.hovered |= id != 0;
        }
        if id != 0 && hovered && self.io.left_pressed() {
            s.active = id;
        }
        let released = id != 0 && s.active == id && self.io.released.contains(&MouseButton::Left);
        let item = Item {
            id,
            a,
            b,
            hovered,
            clicked: released && hovered,
            released,
        };
        s.last = item;
        let gap = self.style.borrow().item_spacing[1];
        let p = s.current();
        p.line_end = p.line_end.max(b[1]);
        p.extent = [p.extent[0].max(b[0]), p.extent[1].max(b[1])];
        p.pos = [p.base()[0] + p.pad[0] + p.indent, p.line_end + gap];
        item
    }
}

/// Ограничивает обработку списка фиксированной высоты видимыми строками.
/// Задайте шаг строк с учётом интервала и сохраняйте [VisibleRows] до конца обхода.
///
/// ```
/// use zest_immediate::{Context, ListClipper};
///
/// let mut context = Context::create();
/// context.io_mut().set_display_size([400., 300.]);
/// let ui = context.frame();
/// {
///     let rows = ListClipper::new(100_000).begin(ui);
///     assert!(rows.iter().len() < 100);
///     for i in rows.iter() {
///         ui.text(format!("Строка {i}"));
///     }
/// }
/// context.render();
/// ```
pub struct ListClipper {
    count: usize,
    height: f32,
}
impl ListClipper {
    /// Настраивает отсечение списка из `count` строк.
    pub fn new(count: usize) -> Self {
        Self { count, height: 0. }
    }
    /// Задаёт полный вертикальный шаг строки в логических пикселях.
    /// По умолчанию используется высота строки текста с интервалом.
    pub fn items_height(mut self, h: f32) -> Self {
        self.height = h;
        self
    }
    /// Вычисляет диапазон строк текущего окна и переносит курсор к первой из них.
    pub fn begin(self, ui: &Ui) -> VisibleRows<'_> {
        let height = if self.height > 0. {
            self.height
        } else {
            ui.text_line_height_with_spacing()
        };
        let pos = ui.cursor_screen_pos();
        let y = ui.window_pos()[1] - pos[1];
        let start = (y / height).floor() as usize;
        let end = ((y + ui.window_size()[1]) / height).ceil() as usize;
        ui.set_cursor_screen_pos([pos[0], pos[1] + start.min(self.count) as f32 * height]);
        VisibleRows {
            ui,
            rows: start..end.min(self.count),
            end: [pos[0], pos[1] + self.count as f32 * height],
        }
    }
}
/// Область видимых строк. При закрытии переносит курсор за весь список
/// и учитывает его полную высоту при расчёте прокрутки.
pub struct VisibleRows<'a> {
    ui: &'a Ui,
    rows: Range<usize>,
    end: V,
}
impl VisibleRows<'_> {
    /// Возвращает индексы видимых строк, включая частично видимые.
    pub fn iter(&self) -> Range<usize> {
        self.rows.clone()
    }
}
impl Drop for VisibleRows<'_> {
    fn drop(&mut self) {
        self.ui.set_cursor_screen_pos(self.end);
        self.ui.dummy([0.; 2]);
    }
}
