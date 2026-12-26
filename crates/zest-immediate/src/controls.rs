use super::*;
use bitflags::bitflags;
bitflags! {
    /// Выбор способа преобразования положения в значение ползунка.
    #[derive(Clone, Copy, Default)]
    pub struct SliderFlags: u8 {
        /// Использует логарифмическую шкалу при положительном возрастающем диапазоне.
        const LOGARITHMIC = 1;
    }
}
pub(crate) struct TabRow {
    key: u64,
    next: V,
    bottom: f32,
    start: V,
}
/// Настройки строки выбора. Вызовите [Self::build], чтобы разместить её.
pub struct Selectable<'a> {
    ui: &'a Ui,
    key: String,
    selected: bool,
    size: V,
}
impl Selectable<'_> {
    /// Задаёт подсветку уже выбранной строки.
    pub fn selected(mut self, v: bool) -> Self {
        self.selected = v;
        self
    }
    /// Задаёт ширину и высоту строки. Неположительные компоненты выбираются автоматически.
    pub fn size(mut self, v: V) -> Self {
        self.size = v;
        self
    }
    /// Рисует строку и возвращает признак щелчка. Выбор в открытом всплывающем окне закрывает его.
    pub fn build(self) -> bool {
        let ui = self.ui;
        let mut size = self.size;
        if size[0] <= 0. {
            size[0] = ui.content_region_avail()[0].max(ui.measure(label(&self.key))[0] + 12.);
        }
        if size[1] <= 0. {
            size[1] = ui.text_line_height() + 2.;
        }
        let item = ui.item(Some(&self.key), size);
        if item.hovered || self.selected {
            ui.frame_box(item, StyleColor::Header);
        }
        ui.caption(item, label(&self.key), false);
        if item.clicked && ui.state.borrow().window().popup {
            ui.close_current_popup();
        }
        item.clicked
    }
}
impl Ui {
    pub(crate) fn measure(&self, s: &str) -> V {
        self.font.calc_text_size(self.size.get(), f32::MAX, 0., s)
    }
    pub(crate) fn frame_box(&self, it: Item, base: StyleColor) {
        use StyleColor::*;
        let active = self.is_item_active();
        let color = match (base, active, it.hovered) {
            (Button, true, _) => ButtonActive,
            (Button, _, true) => ButtonHovered,
            (FrameBg, true, _) => FrameBgActive,
            (FrameBg, _, true) => FrameBgHovered,
            (Header, true, _) => HeaderActive,
            (Header, _, true) => HeaderHovered,
            _ => base,
        };
        let st = self.style.borrow();
        let dl = self.get_window_draw_list();
        dl.add_rect(it.a, it.b, self.color(color))
            .rounding(st.frame_rounding)
            .filled(true)
            .build();
        if st.frame_border_size > 0. {
            dl.add_rect(it.a, it.b, self.color(Border))
                .rounding(st.frame_rounding)
                .thickness(st.frame_border_size)
                .build();
        }
    }
    pub(crate) fn caption(&self, it: Item, text: &str, center: bool) {
        let [w, h] = sub(it.b, it.a);
        let [tw, th] = self.measure(text);
        let x = if center {
            (w - tw) * 0.5
        } else {
            self.style.borrow().frame_padding[0]
        };
        let dl = self.get_window_draw_list();
        dl.with_clip_rect(it.a, it.b, || {
            dl.add_text(
                add(it.a, [x.max(0.), (h - th) * 0.5]),
                self.color(StyleColor::Text),
                text,
            )
        });
    }
    /// Размещает кнопку и сообщает о щелчке. Нулевой размер по оси подбирается по тексту,
    /// отрицательный задаёт отступ от края свободной области.
    pub fn button_with_size(&self, key: impl AsRef<str>, mut size: V) -> bool {
        let key = key.as_ref();
        let text = label(key);
        let text_size = self.measure(text);
        let pad = self.style.borrow().frame_padding;
        for i in 0..2 {
            if size[i] == 0. {
                size[i] = text_size[i] + pad[i] * 2.;
            } else if size[i] < 0. {
                size[i] = (self.content_region_avail()[i] + size[i]).max(1.);
            }
        }
        let it = self.item(Some(key), size);
        self.frame_box(it, StyleColor::Button);
        self.caption(it, text, true);
        it.clicked
    }
    /// Рисует кнопку по размеру подписи с внутренними отступами и сообщает о щелчке.
    pub fn button(&self, key: impl AsRef<str>) -> bool {
        self.button_with_size(key, [0.; 2])
    }
    /// Рисует кнопку высотой в строку текста и сообщает о щелчке.
    pub fn small_button(&self, key: impl AsRef<str>) -> bool {
        self.button_with_size(key, [0., self.text_line_height()])
    }
    /// Меняет значение флажка при щелчке и сообщает, было ли оно изменено.
    pub fn checkbox(&self, key: impl AsRef<str>, checked: &mut bool) -> bool {
        let key = key.as_ref();
        let h = self.frame_height();
        let title = label(key);
        let gap = if title.is_empty() {
            0.
        } else {
            self.style.borrow().item_inner_spacing[0]
        };
        let it = self.item(Some(key), [h + gap + self.measure(title)[0], h]);
        if it.clicked {
            *checked = !*checked;
        }
        self.frame_box(
            Item {
                b: add(it.a, [h; 2]),
                ..it
            },
            StyleColor::FrameBg,
        );
        let dl = self.get_window_draw_list();
        if *checked {
            let c = self.color(StyleColor::CheckMark);
            let p = add(it.a, [h * 0.4, h * 0.72]);
            dl.add_line(add(it.a, [h * 0.2, h * 0.48]), p, c)
                .thickness(2.)
                .build();
            dl.add_line(p, add(it.a, [h * 0.8, h * 0.25]), c)
                .thickness(2.)
                .build();
        }
        dl.add_text(
            add(it.a, [h + gap, (h - self.size.get()) * 0.5]),
            self.color(StyleColor::Text),
            title,
        );
        it.clicked
    }
    /// Рисует вариант с заданным признаком выбора и сообщает о щелчке.
    /// Приложение хранит выбранный вариант и обновляет его по результату вызова.
    pub fn radio_button_bool(&self, k: impl AsRef<str>, mut selected: bool) -> bool {
        self.checkbox(k, &mut selected)
    }
    /// Размещает всю текстуру в прямоугольнике указанного размера.
    pub fn image(&self, id: TextureId, size: V) {
        let it = self.item(None, size);
        self.get_window_draw_list()
            .add_image(id, it.a, it.b, [0.; 2], [1.; 2], [1.; 4]);
    }
    /// Размещает кнопку с изображением на всю площадь и сообщает о щелчке.
    pub fn image_button(&self, k: impl AsRef<str>, id: TextureId, size: V) -> bool {
        let it = self.item(Some(k.as_ref()), size);
        self.frame_box(it, StyleColor::Button);
        self.get_window_draw_list()
            .add_image(id, it.a, it.b, [0.; 2], [1.; 2], [1.; 4]);
        it.clicked
    }
    /// Начинает настройку строки с заданной подписью и ключом.
    pub fn selectable_config(&self, key: impl AsRef<str>) -> Selectable<'_> {
        Selectable {
            ui: self,
            key: key.as_ref().into(),
            selected: false,
            size: [0.; 2],
        }
    }
    /// Рисует строку без постоянной подсветки и сообщает о щелчке.
    pub fn selectable(&self, key: impl AsRef<str>) -> bool {
        self.selectable_config(key).build()
    }
    /// Показывает поле со значением `preview`. При раскрытии возвращает область для вариантов.
    /// Удерживайте её до конца объявления содержимого списка.
    pub fn begin_combo(&self, key: impl AsRef<str>, preview: impl AsRef<str>) -> Option<Scope<'_>> {
        let key = key.as_ref();
        let k = format!("##combo{}", self.id(key));
        let w = self.width();
        let it = self.item(Some(key), [w, self.frame_height()]);
        self.frame_box(it, StyleColor::FrameBg);
        self.caption(it, preview.as_ref(), false);
        let [x, y] = sub(it.b, [12., self.frame_height() / 2.]);
        self.get_window_draw_list()
            .add_triangle(
                [x - 4., y - 2.],
                [x + 4., y - 2.],
                [x, y + 3.],
                self.color(StyleColor::Text),
            )
            .filled(true)
            .build();
        if it.clicked {
            self.open_popup(&k);
            if let Some(popup) = self.state.borrow_mut().popups.last_mut() {
                popup.origin = [it.a[0], it.b[1]];
            }
        }
        self.follow_label(key);
        self.begin_popup(k)
    }
    /// Выбирает индекс строки и сообщает об изменении. Для индекса за пределами
    /// списка поле до выбора остаётся пустым.
    pub fn combo_simple_string<T: AsRef<str>>(
        &self,
        key: impl AsRef<str>,
        idx: &mut usize,
        items: &[T],
    ) -> bool {
        let Some(_scope) = self.begin_combo(key, items.get(*idx).map_or("", AsRef::as_ref)) else {
            return false;
        };
        for (i, v) in items.iter().enumerate() {
            if self.selectable_config(v).selected(i == *idx).build() {
                let changed = *idx != i;
                *idx = i;
                return changed;
            }
        }
        false
    }
    /// Возвращает текущее состояние раскрытия секции. Начальное состояние читается один раз для ключа.
    pub fn collapsing_header(&self, key: impl AsRef<str>, initially_open: bool) -> bool {
        let key = key.as_ref();
        let id = self.id(key);
        let open = *self
            .state
            .borrow_mut()
            .toggles
            .entry(id)
            .or_insert(initially_open);
        let it = self.item(
            Some(key),
            [self.content_region_avail()[0], self.frame_height()],
        );
        self.frame_box(it, StyleColor::Header);
        self.caption(
            it,
            &format!("{}  {}", if open { "-" } else { "+" }, label(key)),
            false,
        );
        if it.clicked {
            self.state.borrow_mut().toggles.insert(id, !open);
        }
        open != it.clicked
    }
    /// Открывает панель вкладок. Удерживайте область до последнего вызова [Self::tab_item].
    pub fn tab_bar(&self, key: impl AsRef<str>) -> Option<Scope<'_>> {
        let key = self.id(key.as_ref());
        let start = self.cursor_screen_pos();
        self.state.borrow_mut().tabs.push(TabRow {
            key,
            next: start,
            start,
            bottom: start[1] + self.frame_height(),
        });
        Some(self.scope(ScopeKind::TabRow))
    }
    /// Рисует заголовок в текущей панели вкладок и возвращает область содержимого активной вкладки.
    pub fn tab_item(&self, name: impl AsRef<str>) -> Option<Scope<'_>> {
        let name = name.as_ref();
        let id = self.id(name);
        let (bar, p, start) = {
            let s = self.state.borrow();
            let row = s.tabs.last()?;
            (row.key, row.next, row.start)
        };
        let active = *self.state.borrow_mut().selected.entry(bar).or_insert(id) == id;
        self.set_cursor_screen_pos(p);
        let _color = self.push_style_color(
            StyleColor::Button,
            self.color(if active {
                StyleColor::TabSelected
            } else {
                StyleColor::Tab
            }),
        );
        let click = self.button(name);
        let next = [self.item_rect_max()[0] + 2., p[1]];
        self.state.borrow_mut().tabs.last_mut()?.next = next;
        if click {
            self.state.borrow_mut().selected.insert(bar, id);
        }
        if !active {
            return None;
        }
        self.set_cursor_screen_pos(add(start, [0., self.frame_height() + 4.]));
        self.state.borrow_mut().ids.push(id);
        Some(self.scope(ScopeKind::Tab(next)))
    }
    pub(crate) fn end_tab(&self, pos: V) {
        let end = self.cursor_screen_pos()[1];
        {
            let mut s = self.state.borrow_mut();
            s.ids.pop();
            if let Some(row) = s.tabs.last_mut() {
                row.bottom = end;
            }
        }
        self.set_cursor_screen_pos(pos);
    }
    pub(crate) fn end_tabs(&self) {
        let tab = self.state.borrow_mut().tabs.pop();
        if let Some(t) = tab {
            self.set_cursor_screen_pos([t.start[0], t.bottom + 4.]);
        }
    }
    pub(crate) fn follow_label(&self, key: &str) {
        if !label(key).is_empty() {
            let last = self.state.borrow().last;
            self.same_line();
            self.text(label(key));
            self.state.borrow_mut().last = last;
        }
    }
    /// Настраивает индикатор доли выполнения на всю доступную ширину.
    pub fn progress_bar(&self, v: f32) -> Progress<'_> {
        Progress {
            ui: self,
            v,
            size: [self.content_region_avail()[0], self.frame_height()],
        }
    }
    /// Настраивает ползунок в пределах от `min` до `max`.
    pub fn slider_config<T: Scalar>(&self, key: impl AsRef<str>, min: T, max: T) -> Slider<'_, T> {
        Slider {
            ui: self,
            key: key.as_ref().into(),
            min,
            max,
            flags: SliderFlags::empty(),
            format: String::new(),
        }
    }
    /// Рисует числовой ползунок и сообщает об изменении значения.
    pub fn slider<T: Scalar>(&self, key: impl AsRef<str>, min: T, max: T, value: &mut T) -> bool {
        self.slider_config(key, min, max).build(value)
    }
    /// Изменяет целое число в заданном диапазоне и сообщает об изменении.
    pub fn slider_i32(&self, key: impl AsRef<str>, v: &mut i32, min: i32, max: i32) -> bool {
        self.slider(key, min, max, v)
    }
    fn channels(&self, key: &str, rgba: &mut [f32]) -> bool {
        let mut changed = false;
        let width = self.width() / rgba.len() as f32 - self.style.borrow().item_spacing[0];
        for (i, v) in rgba.iter_mut().enumerate() {
            if i != 0 {
                self.same_line();
            }
            self.set_next_item_width(width.max(12.));
            changed |= self
                .slider_config(format!("##{key}{i}"), 0., 1.)
                .display_format("%.2f")
                .build(v);
        }
        self.follow_label(key);
        changed
    }
    /// Редактирует три компонента RGB от 0 до 1 и сообщает об изменении.
    pub fn color_edit3(&self, key: impl AsRef<str>, rgb: &mut [f32; 3]) -> bool {
        self.channels(key.as_ref(), rgb)
    }
    /// Редактирует компоненты RGBA от 0 до 1 и сообщает об изменении.
    pub fn color_edit4(&self, key: impl AsRef<str>, rgb: &mut Color) -> bool {
        self.channels(key.as_ref(), rgb)
    }
    /// Показывает три цветовые шкалы RGB и сообщает об изменении цвета.
    pub fn color_picker3(&self, key: impl AsRef<str>, rgb: &mut [f32; 3]) -> bool {
        let mut changed = false;
        for i in 0..3 {
            let mut a = [rgb[0], rgb[1], rgb[2], 1.];
            let mut b = a;
            a[i] = 0.;
            b[i] = 1.;
            let it = self.item(
                Some(&format!("{}##{i}", key.as_ref())),
                [self.content_region_avail()[0].max(96.), self.frame_height()],
            );
            self.get_window_draw_list()
                .add_rect_filled_multicolor(it.a, it.b, a, b, b, a);
            let x = it.a[0] + (it.b[0] - it.a[0]) * rgb[i];
            self.get_window_draw_list()
                .add_line([x, it.a[1]], [x, it.b[1]], [1.; 4])
                .thickness(2.)
                .build();
            if self.is_item_active() {
                rgb[i] = self.fraction(it);
                changed = true;
            }
        }
        changed
    }
    pub(crate) fn fraction(&self, it: Item) -> f32 {
        ((self.io.mouse[0] - it.a[0]) / (it.b[0] - it.a[0]).max(1.)).clamp(0., 1.)
    }
}
