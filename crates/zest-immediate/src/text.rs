use super::*;
use bitflags::bitflags;
use zest_text::{Movement, Selection, TextBuffer};
bitflags! {
    /// Режим редактирования и результат вызова [TextInput::build].
    #[derive(Clone, Copy, Default)]
    pub struct InputTextFlags: u8 {
        /// Обычный ввод с уведомлением об изменениях.
        const NONE = 0;
        /// Возвращает признак подтверждения клавишей Enter.
        const ENTER_RETURNS_TRUE = 1;
        /// Запрещает изменение текста с клавиатуры.
        const READ_ONLY = 2;
    }
}
/// Настройки поля, которое изменяет строку приложения при вызове [Self::build].
pub struct TextInput<'a> {
    ui: &'a Ui,
    key: String,
    value: &'a mut String,
    flags: InputTextFlags,
    hint: String,
    password: bool,
    decimal: bool,
    select: bool,
    size: Option<V>,
}
/// Настройки редактора вещественного числа с необязательными кнопками шага.
pub struct FloatInput<'a> {
    ui: &'a Ui,
    key: String,
    fmt: String,
    step: f32,
}
impl Ui {
    /// Выводит текст основным цветом темы с текущими параметрами переноса.
    pub fn text(&self, text: impl AsRef<str>) {
        self.text_colored(self.color(StyleColor::Text), text);
    }
    /// Выводит текст приглушённым цветом темы.
    pub fn text_disabled(&self, text: impl AsRef<str>) {
        self.text_colored(self.color(StyleColor::TextDisabled), text);
    }
    /// Выводит текст с переносом по доступной ширине текущего окна.
    pub fn text_wrapped(&self, text: impl AsRef<str>) {
        let _wrap = self.push_text_wrap_pos(0.);
        self.text(text);
    }
    /// Резервирует место под текст и выводит его заданным цветом в видимой области.
    pub fn text_colored(&self, c: impl IntoColor, text: impl AsRef<str>) {
        let c = c.rgba();
        let wrap = self.state.borrow().wraps.last().copied().map_or(0., |x| {
            if x <= 0. {
                self.content_region_avail()[0]
            } else {
                (x - self.cursor_pos_x()).max(1.)
            }
        });
        let size = self.current_font_size();
        let text = text.as_ref();
        let it = self.item(None, self.font.calc_text_size(size, f32::MAX, wrap, text));
        if self.is_rect_visible_ex(it.a, it.b) {
            self.get_window_draw_list()
                .text(&self.font, size, it.a, c, text, wrap);
        }
    }
    /// Создаёт однострочное поле, связанное со строкой до конца вызова [TextInput::build].
    pub fn input_text<'a>(&'a self, key: impl AsRef<str>, value: &'a mut String) -> TextInput<'a> {
        TextInput {
            ui: self,
            key: key.as_ref().into(),
            value,
            flags: InputTextFlags::empty(),
            hint: String::new(),
            password: false,
            decimal: false,
            select: false,
            size: None,
        }
    }
    /// Создаёт многострочное поле заданного размера. Клавиша Enter вставляет перевод строки.
    /// При неположительной ширине поле использует всю доступную ширину.
    pub fn input_text_multiline<'a>(
        &'a self,
        key: impl AsRef<str>,
        value: &'a mut String,
        size: V,
    ) -> TextInput<'a> {
        TextInput {
            size: Some(size),
            ..self.input_text(key, value)
        }
    }
    /// Настраивает поле вещественного числа. По умолчанию выводит три десятичных знака.
    pub fn input_float_config(&self, key: impl AsRef<str>) -> FloatInput<'_> {
        FloatInput {
            ui: self,
            key: key.as_ref().into(),
            fmt: "%.3f".into(),
            step: 0.,
        }
    }
    /// Записывает в `v` корректное конечное число и сообщает об изменении значения.
    pub fn input_float(&self, key: impl AsRef<str>, v: &mut f32) -> bool {
        self.input_float_config(key).build(v)
    }
    /// Редактирует целое число и сообщает об изменении после успешного разбора строки.
    pub fn input_int(&self, key: impl AsRef<str>, v: &mut i32) -> bool {
        let mut s = v.to_string();
        let old = *v;
        if self.input_text(key, &mut s).chars_decimal(true).build()
            && let Ok(new) = s.parse()
        {
            *v = new;
        }
        old != *v
    }
}
impl FloatInput<'_> {
    /// При положительном шаге добавляет кнопки уменьшения и увеличения числа.
    pub fn step(mut self, v: f32) -> Self {
        self.step = v;
        self
    }
    /// Задаёт формат начального текста, например `"%.2f"`. Содержимое поля должно
    /// оставаться числом, чтобы изменения можно было разобрать.
    pub fn format(mut self, f: impl AsRef<str>) -> Self {
        self.fmt = f.as_ref().into();
        self
    }
    /// Размещает поле и сообщает об изменении числа. При вводе принимает точку и запятую.
    pub fn build(self, v: &mut f32) -> bool {
        let mut s = formatted(*v, &self.fmt);
        let old = *v;
        if self
            .ui
            .input_text(&self.key, &mut s)
            .chars_decimal(true)
            .build()
            && let Ok(new) = s.replace(',', ".").parse::<f32>()
            && new.is_finite()
        {
            *v = new;
        }
        if self.step > 0. {
            for (sign, factor) in [("-", -1.), ("+", 1.)] {
                self.ui.same_line();
                let next = *v + self.step * factor;
                if self.ui.button(format!("{sign}##{}", self.key)) && next.is_finite() {
                    *v = next;
                }
            }
        }
        old != *v
    }
}
impl TextInput<'_> {
    /// Заменяет набор флагов поля.
    pub fn flags(mut self, v: InputTextFlags) -> Self {
        self.flags = v;
        self
    }
    /// Выводит подсказку, пока поле пустое.
    pub fn hint(mut self, v: impl AsRef<str>) -> Self {
        self.hint = v.as_ref().into();
        self
    }
    /// Маскирует символы при рисовании и отключает копирование и вырезание.
    /// Исходный текст остаётся в строке приложения и буфере редактора.
    pub fn password(mut self, v: bool) -> Self {
        self.password = v;
        self
    }
    /// При наборе и вставке пропускает цифры ASCII и символы `.,+-eE`.
    /// Корректность числа проверяет вызывающий код.
    pub fn chars_decimal(mut self, v: bool) -> Self {
        self.decimal = v;
        self
    }
    /// Выделяет весь текст при начале редактирования.
    pub fn auto_select_all(mut self, v: bool) -> Self {
        self.select = v;
        self
    }
    /// При включении [Self::build] сообщает о нажатии Enter, включая клавишу цифрового блока.
    pub fn enter_returns_true(mut self, v: bool) -> Self {
        self.flags.set(InputTextFlags::ENTER_RETURNS_TRUE, v);
        self
    }
    /// Редактирует строку и возвращает признак изменения текста.
    /// При [InputTextFlags::ENTER_RETURNS_TRUE] возвращает признак подтверждения через Enter.
    pub fn build(self) -> bool {
        let ui = self.ui;
        let mut size = self.size.unwrap_or_else(|| [ui.width(), ui.frame_height()]);
        if size[0] <= 0. {
            size[0] = ui.content_region_avail()[0];
        }
        let item = ui.item(Some(&self.key), size);
        if item.hovered {
            ui.set_mouse_cursor(Some(MouseCursor::TextInput));
        }
        let mut state = ui.state.borrow_mut();
        let enabled = state.disabled == 0 && (state.popups.is_empty() || state.window().layer >= 2);
        if enabled {
            if state.window().nav {
                state.text_fields.push(item.id);
            }
            if std::mem::take(&mut state.focus_next) || item.hovered && ui.io.left_pressed() {
                state.focus = item.id;
            }
        }
        let active = state.focus == item.id && enabled;
        let dragging = state.active == item.id && ui.is_mouse_dragging(MouseButton::Left);
        let mut changed = false;
        let enter =
            active && (ui.is_key_pressed(Key::Enter) || ui.is_key_pressed(Key::KeypadEnter));
        let (value, selection) = if active {
            ui.io.text.set(true);
            let new = state.edit.as_ref().is_none_or(|(id, _)| *id != item.id);
            if new {
                state.edit = Some((item.id, TextBuffer::new(self.value.as_str())));
            }
            let Some((_, edit)) = state.edit.as_mut() else {
                return false;
            };
            if new && self.select || item.hovered && ui.is_mouse_double_clicked(MouseButton::Left) {
                let _ = edit.select_all();
            } else if item.hovered && ui.io.left_pressed() {
                self.position(edit, item, ui.io.key_shift());
            } else if dragging {
                self.position(edit, item, true);
            }
            self.keyboard(edit, enter);
            if edit.text() != *self.value
                && (!self.decimal || ui.io.input_chars().next().is_some() || self.editing_key())
            {
                self.value.clear();
                self.value.push_str(edit.text());
                changed = true;
            }
            let pair = (edit.text().to_owned(), Some(edit.selection()));
            if changed {
                state.edited.insert(item.id);
            }
            if ui.is_key_pressed(Key::Escape) || enter && self.size.is_none() {
                state.focus = 0;
                state.edit = None;
            }
            pair
        } else {
            (self.value.clone(), None)
        };
        drop(state);
        self.draw(item, &value, selection);
        if self.flags.contains(InputTextFlags::ENTER_RETURNS_TRUE) {
            enter
        } else {
            changed
        }
    }
    fn editing_key(&self) -> bool {
        [Key::Backspace, Key::Delete, Key::V, Key::X, Key::Z, Key::Y]
            .iter()
            .any(|k| self.ui.is_key_pressed(*k))
    }
    fn position(&self, edit: &mut TextBuffer, it: Item, extend: bool) {
        let ui = self.ui;
        let caret = self.offset(edit.text(), edit.selection().head);
        let origin = self.text_origin(it, caret);
        let [x, y] = sub(ui.io.mouse, origin);
        let row = if self.size.is_some() {
            (y / ui.size.get()) as usize
        } else {
            0
        };
        let mut index = 0;
        for (i, line) in edit.text().split('\n').enumerate() {
            if i < row {
                index = (index + line.len() + 1).min(edit.text().len());
                continue;
            }
            let mut width = 0.;
            for c in line.chars() {
                let mut bytes = [0; 4];
                let w = ui.measure(if self.password {
                    "•"
                } else {
                    c.encode_utf8(&mut bytes)
                })[0];
                if width + w * 0.5 > x {
                    break;
                }
                width += w;
                index += c.len_utf8();
            }
            break;
        }
        let anchor = if extend {
            edit.selection().anchor
        } else {
            index
        };
        let _ = edit.set_selection(Selection::new(anchor, index));
    }
    fn keyboard(&self, edit: &mut TextBuffer, enter: bool) {
        let ui = self.ui;
        let ctrl = ui.io.key_ctrl() || ui.io.key_super();
        let key = |k| ui.is_key_pressed(k);
        use Movement::*;
        for (k, m) in [
            (
                Key::LeftArrow,
                if ctrl { PreviousWord } else { PreviousGrapheme },
            ),
            (Key::RightArrow, if ctrl { NextWord } else { NextGrapheme }),
            (Key::Home, DocumentStart),
            (Key::End, DocumentEnd),
        ] {
            if key(k) {
                let _ = edit.move_cursor(m, ui.io.key_shift());
            }
        }
        if ctrl && key(Key::A) {
            let _ = edit.select_all();
        }
        if ctrl
            && !self.password
            && (key(Key::C) || key(Key::X))
            && let Some(cb) = ui.clipboard.borrow_mut().as_mut()
        {
            cb.set(edit.selected_text());
        }
        if self.flags.contains(InputTextFlags::READ_ONLY) {
            return;
        }
        if ctrl && key(Key::X) && !self.password && !edit.selection().is_caret() {
            let _ = edit.insert("");
        }
        if ctrl && key(Key::Z) {
            let _ = edit.undo();
        }
        if ctrl && key(Key::Y) {
            let _ = edit.redo();
        }
        if key(Key::Backspace) {
            let _ = edit.backspace();
        }
        if key(Key::Delete) {
            let _ = edit.delete_forward();
        }
        if enter && self.size.is_some() {
            let _ = edit.insert("\n");
        }
        let paste = ctrl && key(Key::V);
        let text = if paste {
            ui.clipboard
                .borrow_mut()
                .as_mut()
                .and_then(|c| c.get())
                .unwrap_or_default()
        } else {
            ui.io.chars.clone()
        };
        let clean: String = text
            .chars()
            .filter(|c| self.size.is_some() || !c.is_control())
            .filter(|c| !self.decimal || c.is_ascii_digit() || ".,+-eE".contains(*c))
            .collect();
        if !clean.is_empty() {
            let _ = edit.insert(&clean);
        }
    }
    fn display<'t>(&self, value: &'t str) -> std::borrow::Cow<'t, str> {
        if self.password {
            "•".repeat(value.chars().count()).into()
        } else {
            value.into()
        }
    }
    fn offset(&self, value: &str, index: usize) -> V {
        let text = &value[..index];
        let line = text.rsplit('\n').next().unwrap_or_default();
        [
            self.ui.measure(&self.display(line))[0],
            text.matches('\n').count() as f32 * self.ui.size.get(),
        ]
    }
    fn text_origin(&self, it: Item, caret: V) -> V {
        let mut pos = add(it.a, self.ui.style.borrow().frame_padding);
        pos[0] -= (pos[0] + caret[0] + 3. - it.b[0]).max(0.);
        pos[1] -= (pos[1] + caret[1] + self.ui.size.get() - it.b[1]).max(0.);
        pos
    }
    fn highlight(&self, pos: V, value: &str, selection: Selection) {
        let ui = self.ui;
        let dl = ui.get_window_draw_list();
        let range = selection.range();
        let mut from = range.start;
        while from < range.end {
            let end = value[from..range.end]
                .find('\n')
                .map_or(range.end, |n| from + n);
            let a = add(pos, self.offset(value, from));
            let mut b = add(pos, self.offset(value, end));
            b[0] += if end < range.end { 4. } else { 0. };
            b[1] += ui.size.get();
            dl.add_rect(a, b, ui.color(StyleColor::TextSelectedBg))
                .filled(true)
                .build();
            from = end + 1;
        }
    }
    fn draw(&self, it: Item, value: &str, selection: Option<Selection>) {
        let ui = self.ui;
        ui.frame_box(it, StyleColor::FrameBg);
        let dl = ui.get_window_draw_list();
        let caret = selection.map_or([0.; 2], |sel| self.offset(value, sel.head));
        let pos = self.text_origin(it, caret);
        dl.with_clip_rect(it.a, it.b, || {
            if let Some(sel) = selection {
                self.highlight(pos, value, sel);
                let cursor = add(pos, caret);
                dl.add_line(
                    cursor,
                    add(cursor, [0., ui.size.get()]),
                    ui.color(StyleColor::Text),
                )
                .build();
            }
            if value.is_empty() {
                dl.add_text(pos, ui.color(StyleColor::TextDisabled), &self.hint);
            } else {
                dl.add_text(pos, ui.color(StyleColor::Text), self.display(value));
            }
        });
        ui.follow_label(&self.key);
    }
}
