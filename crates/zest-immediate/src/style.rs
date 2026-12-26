use super::*;
/// Роли цветов в палитре [Style]. Собственные виджеты могут использовать те же
/// роли для таблиц, графиков и состояний элементов.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StyleColor {
    /// Цвет границ и обводок.
    Border,
    /// Тень границы.
    BorderShadow,
    /// Фон кнопки в покое.
    Button,
    /// Фон нажатой кнопки.
    ButtonActive,
    /// Фон кнопки под указателем.
    ButtonHovered,
    /// Метка установленного флажка.
    CheckMark,
    /// Фон дочерней области.
    ChildBg,
    /// Фон поля или дорожки ползунка в покое.
    FrameBg,
    /// Фон активного поля.
    FrameBgActive,
    /// Фон поля под указателем.
    FrameBgHovered,
    /// Фон заголовка секции или строки выбора.
    Header,
    /// Фон нажатого заголовка или строки.
    HeaderActive,
    /// Фон заголовка или строки под указателем.
    HeaderHovered,
    /// Фон горизонтальной полосы меню.
    MenuBarBg,
    /// Затемнение за модальным окном.
    ModalWindowDimBg,
    /// Индикатор клавиатурной навигации.
    NavCursor,
    /// Затемнение остальных окон при переключении.
    NavWindowingDimBg,
    /// Обводка выбранного при переключении окна.
    NavWindowingHighlight,
    /// Столбцы гистограммы и заполненная часть индикатора выполнения.
    PlotHistogram,
    /// Штрихи линейного графика.
    PlotLines,
    /// Фон всплывающего окна.
    PopupBg,
    /// Захват изменения размера окна в покое.
    ResizeGrip,
    /// Захват при изменении размера окна.
    ResizeGripActive,
    /// Захват изменения размера под указателем.
    ResizeGripHovered,
    /// Дорожка полосы прокрутки.
    ScrollbarBg,
    /// Бегунок полосы прокрутки в покое.
    ScrollbarGrab,
    /// Перетаскиваемый бегунок прокрутки.
    ScrollbarGrabActive,
    /// Бегунок прокрутки под указателем.
    ScrollbarGrabHovered,
    /// Разделитель в покое.
    Separator,
    /// Разделитель при перетаскивании.
    SeparatorActive,
    /// Разделитель под указателем.
    SeparatorHovered,
    /// Бегунок числового ползунка.
    SliderGrab,
    /// Бегунок при изменении значения.
    SliderGrabActive,
    /// Бегунок числового ползунка под указателем.
    SliderGrabHovered,
    /// Фон невыбранной вкладки.
    Tab,
    /// Фон вкладки неактивной панели.
    TabDimmed,
    /// Фон выбранной вкладки неактивной панели.
    TabDimmedSelected,
    /// Фон вкладки под указателем.
    TabHovered,
    /// Фон выбранной вкладки.
    TabSelected,
    /// Верхняя линия выбранной вкладки.
    TabSelectedOverline,
    /// Тонкие линии внутри таблицы.
    TableBorderLight,
    /// Основные границы таблицы.
    TableBorderStrong,
    /// Фон заголовков столбцов.
    TableHeaderBg,
    /// Основной фон строки таблицы.
    TableRowBg,
    /// Альтернативный фон строки при чередовании цветов.
    TableRowBgAlt,
    /// Основной текст.
    Text,
    /// Приглушённый текст и подсказка пустого поля.
    TextDisabled,
    /// Фон выделенного текста.
    TextSelectedBg,
    /// Фон заголовка окна.
    TitleBg,
    /// Фон заголовка активного окна.
    TitleBgActive,
    /// Фон заголовка свёрнутого окна.
    TitleBgCollapsed,
    /// Фон обычного окна.
    WindowBg,
}
/// Временная замена одного параметра [Style] через [Ui::push_style_var].
#[derive(Clone, Copy, Debug)]
pub enum StyleVar {
    /// Заменяет общий множитель непрозрачности от 0 до 1.
    Alpha(f32),
    /// Заменяет толщину рамки дочерней области.
    ChildBorderSize(f32),
    /// Заменяет радиус углов дочерней области.
    ChildRounding(f32),
    /// Заменяет толщину обводки элементов управления.
    FrameBorderSize(f32),
    /// Заменяет внутренние отступы элемента по горизонтали и вертикали.
    FramePadding(V),
    /// Заменяет радиус углов элементов управления.
    FrameRounding(f32),
    /// Заменяет расстояния между соседними элементами по горизонтали и вертикали.
    ItemSpacing(V),
    /// Заменяет толщину границы всплывающего окна.
    PopupBorderSize(f32),
    /// Заменяет радиус углов всплывающего окна.
    PopupRounding(f32),
    /// Заменяет толщину границы обычного окна.
    WindowBorderSize(f32),
    /// Заменяет отступы содержимого окна по горизонтали и вертикали.
    WindowPadding(V),
    /// Заменяет радиус углов обычного окна.
    WindowRounding(f32),
    /// Заменяет радиус углов полосы прокрутки.
    ScrollbarRounding(f32),
    /// Заменяет радиус углов бегунка ползунка.
    GrabRounding(f32),
    /// Заменяет радиус углов вкладки.
    TabRounding(f32),
    /// Заменяет интервалы внутри составного элемента, например между флажком и подписью.
    ItemInnerSpacing(V),
    /// Заменяет толщину полосы прокрутки.
    ScrollbarSize(f32),
    /// Заменяет минимальный размер бегунка.
    GrabMinSize(f32),
    /// Заменяет толщину обводки вкладок.
    TabBorderSize(f32),
}
/// Тема встраиваемого интерфейса. Размеры и отступы измеряются в логических
/// пикселях. Значения по осям записываются в порядке `[x, y]`.
#[derive(Clone, Debug)]
pub struct Style {
    colors: [Color; StyleColor::WindowBg as usize + 1],
    /// Общий множитель непрозрачности от 0 до 1.
    pub alpha: f32,
    /// Дополнительный множитель непрозрачности отключённых элементов.
    pub disabled_alpha: f32,
    /// Время ожидания подсказки в секундах.
    pub hover_delay_short: f32,
    /// Толщина рамки дочерней области.
    pub child_border_size: f32,
    /// Радиус углов дочерней области.
    pub child_rounding: f32,
    /// Толщина обводки элементов управления.
    pub frame_border_size: f32,
    /// Внутренние отступы элемента по горизонтали и вертикали.
    pub frame_padding: V,
    /// Радиус углов элементов управления.
    pub frame_rounding: f32,
    /// Расстояния между соседними элементами по горизонтали и вертикали.
    pub item_spacing: V,
    /// Толщина границы всплывающего окна.
    pub popup_border_size: f32,
    /// Радиус углов всплывающего окна.
    pub popup_rounding: f32,
    /// Толщина границы обычного окна.
    pub window_border_size: f32,
    /// Отступы содержимого окна по горизонтали и вертикали.
    pub window_padding: V,
    /// Радиус углов обычного окна.
    pub window_rounding: f32,
    /// Радиус углов полосы прокрутки.
    pub scrollbar_rounding: f32,
    /// Радиус углов бегунка ползунка.
    pub grab_rounding: f32,
    /// Радиус углов вкладки.
    pub tab_rounding: f32,
    /// Интервалы внутри составного элемента, например между флажком и подписью.
    pub item_inner_spacing: V,
    /// Толщина полосы прокрутки.
    pub scrollbar_size: f32,
    /// Минимальный размер бегунка.
    pub grab_min_size: f32,
    /// Толщина обводки вкладок.
    pub tab_border_size: f32,
}
impl Default for Style {
    fn default() -> Self {
        let mut style = Self {
            colors: [[0.15, 0.16, 0.19, 1.0]; StyleColor::WindowBg as usize + 1],
            alpha: 1.,
            disabled_alpha: 0.5,
            hover_delay_short: 0.,
            child_border_size: 0.,
            child_rounding: 0.,
            frame_border_size: 0.,
            frame_padding: [4., 4.],
            frame_rounding: 0.,
            item_spacing: [4., 4.],
            popup_border_size: 0.,
            popup_rounding: 0.,
            window_border_size: 0.,
            window_padding: [4., 4.],
            window_rounding: 0.,
            scrollbar_rounding: 0.,
            grab_rounding: 0.,
            tab_rounding: 0.,
            item_inner_spacing: [4., 4.],
            scrollbar_size: 10.,
            grab_min_size: 0.,
            tab_border_size: 0.,
        };
        style.apply_colors();
        style
    }
}
impl Style {
    fn apply_colors(&mut self) {
        use StyleColor::*;
        let mut group = |keys: &[StyleColor], value: Color| {
            for &key in keys {
                self.set_color(key, value);
            }
        };
        group(&[Text], [0.96, 0.97, 1., 1.]);
        group(&[TextDisabled], [0.61, 0.65, 0.72, 1.]);
        group(&[ChildBg, BorderShadow, TableRowBg], [0.; 4]);
        group(&[WindowBg, ScrollbarBg], [0.075, 0.082, 0.105, 1.]);
        group(&[Button, FrameBg, Header, Tab], [0.19, 0.21, 0.26, 1.]);
        group(
            &[
                Border,
                Separator,
                ScrollbarGrab,
                ButtonHovered,
                HeaderHovered,
                FrameBgHovered,
                TabHovered,
            ],
            [0.31, 0.36, 0.42, 1.],
        );
        group(
            &[
                ButtonActive,
                HeaderActive,
                FrameBgActive,
                TabSelected,
                TextSelectedBg,
            ],
            [0.12, 0.35, 0.52, 1.],
        );
        group(
            &[
                CheckMark,
                NavCursor,
                SliderGrab,
                SliderGrabActive,
                TabSelectedOverline,
            ],
            [0.27, 0.75, 0.98, 1.],
        );
    }
    /// Задаёт цвет роли в формате RGBA с компонентами от 0 до 1.
    pub fn set_color(&mut self, k: StyleColor, v: Color) {
        self.colors[k as usize] = v;
    }
    /// Возвращает цвет роли без применения общего множителя непрозрачности.
    pub fn color(&self, k: StyleColor) -> Color {
        self.colors[k as usize]
    }
    /// Задаёт общий множитель непрозрачности от 0 до 1.
    pub fn set_alpha(&mut self, v: f32) {
        self.alpha = v;
    }
    /// Возвращает общий множитель непрозрачности от 0 до 1.
    pub fn alpha(&self) -> f32 {
        self.alpha
    }
    /// Задаёт толщину рамки дочерней области.
    pub fn set_child_border_size(&mut self, v: f32) {
        self.child_border_size = v;
    }
    /// Возвращает толщину рамки дочерней области.
    pub fn child_border_size(&self) -> f32 {
        self.child_border_size
    }
    /// Задаёт радиус углов дочерней области.
    pub fn set_child_rounding(&mut self, v: f32) {
        self.child_rounding = v;
    }
    /// Возвращает радиус углов дочерней области.
    pub fn child_rounding(&self) -> f32 {
        self.child_rounding
    }
    /// Задаёт толщину обводки элементов управления.
    pub fn set_frame_border_size(&mut self, v: f32) {
        self.frame_border_size = v;
    }
    /// Возвращает толщину обводки элементов управления.
    pub fn frame_border_size(&self) -> f32 {
        self.frame_border_size
    }
    /// Задаёт внутренние отступы элемента по горизонтали и вертикали.
    pub fn set_frame_padding(&mut self, v: V) {
        self.frame_padding = v;
    }
    /// Возвращает внутренние отступы элемента по горизонтали и вертикали.
    pub fn frame_padding(&self) -> V {
        self.frame_padding
    }
    /// Задаёт радиус углов элементов управления.
    pub fn set_frame_rounding(&mut self, v: f32) {
        self.frame_rounding = v;
    }
    /// Возвращает радиус углов элементов управления.
    pub fn frame_rounding(&self) -> f32 {
        self.frame_rounding
    }
    /// Задаёт расстояния между соседними элементами по горизонтали и вертикали.
    pub fn set_item_spacing(&mut self, v: V) {
        self.item_spacing = v;
    }
    /// Возвращает расстояния между соседними элементами по горизонтали и вертикали.
    pub fn item_spacing(&self) -> V {
        self.item_spacing
    }
    /// Задаёт толщину границы всплывающего окна.
    pub fn set_popup_border_size(&mut self, v: f32) {
        self.popup_border_size = v;
    }
    /// Возвращает толщину границы всплывающего окна.
    pub fn popup_border_size(&self) -> f32 {
        self.popup_border_size
    }
    /// Задаёт радиус углов всплывающего окна.
    pub fn set_popup_rounding(&mut self, v: f32) {
        self.popup_rounding = v;
    }
    /// Возвращает радиус углов всплывающего окна.
    pub fn popup_rounding(&self) -> f32 {
        self.popup_rounding
    }
    /// Задаёт толщину границы обычного окна.
    pub fn set_window_border_size(&mut self, v: f32) {
        self.window_border_size = v;
    }
    /// Возвращает толщину границы обычного окна.
    pub fn window_border_size(&self) -> f32 {
        self.window_border_size
    }
    /// Задаёт отступы содержимого окна по горизонтали и вертикали.
    pub fn set_window_padding(&mut self, v: V) {
        self.window_padding = v;
    }
    /// Возвращает отступы содержимого окна по горизонтали и вертикали.
    pub fn window_padding(&self) -> V {
        self.window_padding
    }
    /// Задаёт радиус углов обычного окна.
    pub fn set_window_rounding(&mut self, v: f32) {
        self.window_rounding = v;
    }
    /// Возвращает радиус углов обычного окна.
    pub fn window_rounding(&self) -> f32 {
        self.window_rounding
    }
    /// Задаёт радиус углов полосы прокрутки.
    pub fn set_scrollbar_rounding(&mut self, v: f32) {
        self.scrollbar_rounding = v;
    }
    /// Возвращает радиус углов полосы прокрутки.
    pub fn scrollbar_rounding(&self) -> f32 {
        self.scrollbar_rounding
    }
    /// Задаёт радиус углов бегунка ползунка.
    pub fn set_grab_rounding(&mut self, v: f32) {
        self.grab_rounding = v;
    }
    /// Возвращает радиус углов бегунка ползунка.
    pub fn grab_rounding(&self) -> f32 {
        self.grab_rounding
    }
    /// Задаёт радиус углов вкладки.
    pub fn set_tab_rounding(&mut self, v: f32) {
        self.tab_rounding = v;
    }
    /// Возвращает радиус углов вкладки.
    pub fn tab_rounding(&self) -> f32 {
        self.tab_rounding
    }
    /// Задаёт интервалы внутри составного элемента, например между флажком и подписью.
    pub fn set_item_inner_spacing(&mut self, v: V) {
        self.item_inner_spacing = v;
    }
    /// Возвращает интервалы внутри составного элемента, например между флажком и подписью.
    pub fn item_inner_spacing(&self) -> V {
        self.item_inner_spacing
    }
    /// Задаёт толщину полосы прокрутки.
    pub fn set_scrollbar_size(&mut self, v: f32) {
        self.scrollbar_size = v;
    }
    /// Возвращает толщину полосы прокрутки.
    pub fn scrollbar_size(&self) -> f32 {
        self.scrollbar_size
    }
    /// Задаёт минимальный размер бегунка.
    pub fn set_grab_min_size(&mut self, v: f32) {
        self.grab_min_size = v;
    }
    /// Возвращает минимальный размер бегунка.
    pub fn grab_min_size(&self) -> f32 {
        self.grab_min_size
    }
    /// Задаёт толщину обводки вкладок.
    pub fn set_tab_border_size(&mut self, v: f32) {
        self.tab_border_size = v;
    }
    /// Возвращает толщину обводки вкладок.
    pub fn tab_border_size(&self) -> f32 {
        self.tab_border_size
    }
    fn swap(&mut self, v: StyleVar) -> StyleVar {
        use StyleVar::*;
        match v {
            Alpha(v) => Alpha(std::mem::replace(&mut self.alpha, v)),
            ChildBorderSize(v) => {
                ChildBorderSize(std::mem::replace(&mut self.child_border_size, v))
            }
            ChildRounding(v) => ChildRounding(std::mem::replace(&mut self.child_rounding, v)),
            FrameBorderSize(v) => {
                FrameBorderSize(std::mem::replace(&mut self.frame_border_size, v))
            }
            FramePadding(v) => FramePadding(std::mem::replace(&mut self.frame_padding, v)),
            FrameRounding(v) => FrameRounding(std::mem::replace(&mut self.frame_rounding, v)),
            ItemSpacing(v) => ItemSpacing(std::mem::replace(&mut self.item_spacing, v)),
            PopupBorderSize(v) => {
                PopupBorderSize(std::mem::replace(&mut self.popup_border_size, v))
            }
            PopupRounding(v) => PopupRounding(std::mem::replace(&mut self.popup_rounding, v)),
            WindowBorderSize(v) => {
                WindowBorderSize(std::mem::replace(&mut self.window_border_size, v))
            }
            WindowPadding(v) => WindowPadding(std::mem::replace(&mut self.window_padding, v)),
            WindowRounding(v) => WindowRounding(std::mem::replace(&mut self.window_rounding, v)),
            ScrollbarRounding(v) => {
                ScrollbarRounding(std::mem::replace(&mut self.scrollbar_rounding, v))
            }
            GrabRounding(v) => GrabRounding(std::mem::replace(&mut self.grab_rounding, v)),
            TabRounding(v) => TabRounding(std::mem::replace(&mut self.tab_rounding, v)),
            ItemInnerSpacing(v) => {
                ItemInnerSpacing(std::mem::replace(&mut self.item_inner_spacing, v))
            }
            ScrollbarSize(v) => ScrollbarSize(std::mem::replace(&mut self.scrollbar_size, v)),
            GrabMinSize(v) => GrabMinSize(std::mem::replace(&mut self.grab_min_size, v)),
            TabBorderSize(v) => TabBorderSize(std::mem::replace(&mut self.tab_border_size, v)),
        }
    }
}
/// При выходе из области видимости восстанавливает предыдущий цвет.
/// Вложенные замены закрывайте в обратном порядке.
pub struct ColorStackToken<'a>(&'a Ui, StyleColor, Color);
/// При выходе из области видимости восстанавливает предыдущий параметр темы.
/// Вложенные замены закрывайте в обратном порядке.
pub struct StyleStackToken<'a>(&'a Ui, StyleVar);
impl Drop for ColorStackToken<'_> {
    fn drop(&mut self) {
        self.0.style.borrow_mut().set_color(self.1, self.2);
    }
}
impl Drop for StyleStackToken<'_> {
    fn drop(&mut self) {
        self.0.style.borrow_mut().swap(self.1);
    }
}
impl Ui {
    /// Меняет цвет до освобождения возвращённого значения.
    pub fn push_style_color(&self, k: StyleColor, v: Color) -> ColorStackToken<'_> {
        let old = self.color(k);
        self.style.borrow_mut().set_color(k, v);
        ColorStackToken(self, k, old)
    }
    /// Меняет параметр темы до освобождения возвращённого значения.
    ///
    /// ```
    /// use zest_immediate::{Context, StyleVar};
    ///
    /// let mut context = Context::create();
    /// let ui = context.frame();
    /// let normal = ui.clone_style().alpha();
    /// {
    ///     let _fade = ui.push_style_var(StyleVar::Alpha(0.5));
    ///     assert_eq!(ui.clone_style().alpha(), 0.5);
    /// }
    /// assert_eq!(ui.clone_style().alpha(), normal);
    /// context.render();
    /// ```
    pub fn push_style_var(&self, v: StyleVar) -> StyleStackToken<'_> {
        StyleStackToken(self, self.style.borrow_mut().swap(v))
    }
    /// Копирует текущую тему с учётом всех действующих временных замен.
    pub fn clone_style(&self) -> Style {
        self.style.borrow().clone()
    }
    pub(crate) fn color(&self, k: StyleColor) -> Color {
        self.style.borrow().color(k)
    }
}
