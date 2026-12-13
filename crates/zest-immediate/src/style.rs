use super::*;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StyleColor {
    Border,
    BorderShadow,
    Button,
    ButtonActive,
    ButtonHovered,
    CheckMark,
    ChildBg,
    FrameBg,
    FrameBgActive,
    FrameBgHovered,
    Header,
    HeaderActive,
    HeaderHovered,
    MenuBarBg,
    ModalWindowDimBg,
    NavCursor,
    NavWindowingDimBg,
    NavWindowingHighlight,
    PlotHistogram,
    PlotLines,
    PopupBg,
    ResizeGrip,
    ResizeGripActive,
    ResizeGripHovered,
    ScrollbarBg,
    ScrollbarGrab,
    ScrollbarGrabActive,
    ScrollbarGrabHovered,
    Separator,
    SeparatorActive,
    SeparatorHovered,
    SliderGrab,
    SliderGrabActive,
    SliderGrabHovered,
    Tab,
    TabDimmed,
    TabDimmedSelected,
    TabHovered,
    TabSelected,
    TabSelectedOverline,
    TableBorderLight,
    TableBorderStrong,
    TableHeaderBg,
    TableRowBg,
    TableRowBgAlt,
    Text,
    TextDisabled,
    TextSelectedBg,
    TitleBg,
    TitleBgActive,
    TitleBgCollapsed,
    WindowBg,
}
#[derive(Clone, Copy, Debug)]
pub enum StyleVar {
    Alpha(f32),
    ChildBorderSize(f32),
    ChildRounding(f32),
    FrameBorderSize(f32),
    FramePadding(V),
    FrameRounding(f32),
    ItemSpacing(V),
    PopupBorderSize(f32),
    PopupRounding(f32),
    WindowBorderSize(f32),
    WindowPadding(V),
    WindowRounding(f32),
    ScrollbarRounding(f32),
    GrabRounding(f32),
    TabRounding(f32),
    ItemInnerSpacing(V),
    ScrollbarSize(f32),
    GrabMinSize(f32),
    TabBorderSize(f32),
}
#[derive(Clone, Debug)]
pub struct Style {
    colors: [Color; StyleColor::WindowBg as usize + 1],
    pub alpha: f32,
    pub disabled_alpha: f32,
    pub hover_delay_short: f32,
    pub child_border_size: f32,
    pub child_rounding: f32,
    pub frame_border_size: f32,
    pub frame_padding: V,
    pub frame_rounding: f32,
    pub item_spacing: V,
    pub popup_border_size: f32,
    pub popup_rounding: f32,
    pub window_border_size: f32,
    pub window_padding: V,
    pub window_rounding: f32,
    pub scrollbar_rounding: f32,
    pub grab_rounding: f32,
    pub tab_rounding: f32,
    pub item_inner_spacing: V,
    pub scrollbar_size: f32,
    pub grab_min_size: f32,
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
    pub fn set_color(&mut self, k: StyleColor, v: Color) {
        self.colors[k as usize] = v;
    }
    pub fn color(&self, k: StyleColor) -> Color {
        self.colors[k as usize]
    }
    pub fn set_alpha(&mut self, v: f32) {
        self.alpha = v;
    }
    pub fn alpha(&self) -> f32 {
        self.alpha
    }
    pub fn set_child_border_size(&mut self, v: f32) {
        self.child_border_size = v;
    }
    pub fn child_border_size(&self) -> f32 {
        self.child_border_size
    }
    pub fn set_child_rounding(&mut self, v: f32) {
        self.child_rounding = v;
    }
    pub fn child_rounding(&self) -> f32 {
        self.child_rounding
    }
    pub fn set_frame_border_size(&mut self, v: f32) {
        self.frame_border_size = v;
    }
    pub fn frame_border_size(&self) -> f32 {
        self.frame_border_size
    }
    pub fn set_frame_padding(&mut self, v: V) {
        self.frame_padding = v;
    }
    pub fn frame_padding(&self) -> V {
        self.frame_padding
    }
    pub fn set_frame_rounding(&mut self, v: f32) {
        self.frame_rounding = v;
    }
    pub fn frame_rounding(&self) -> f32 {
        self.frame_rounding
    }
    pub fn set_item_spacing(&mut self, v: V) {
        self.item_spacing = v;
    }
    pub fn item_spacing(&self) -> V {
        self.item_spacing
    }
    pub fn set_popup_border_size(&mut self, v: f32) {
        self.popup_border_size = v;
    }
    pub fn popup_border_size(&self) -> f32 {
        self.popup_border_size
    }
    pub fn set_popup_rounding(&mut self, v: f32) {
        self.popup_rounding = v;
    }
    pub fn popup_rounding(&self) -> f32 {
        self.popup_rounding
    }
    pub fn set_window_border_size(&mut self, v: f32) {
        self.window_border_size = v;
    }
    pub fn window_border_size(&self) -> f32 {
        self.window_border_size
    }
    pub fn set_window_padding(&mut self, v: V) {
        self.window_padding = v;
    }
    pub fn window_padding(&self) -> V {
        self.window_padding
    }
    pub fn set_window_rounding(&mut self, v: f32) {
        self.window_rounding = v;
    }
    pub fn window_rounding(&self) -> f32 {
        self.window_rounding
    }
    pub fn set_scrollbar_rounding(&mut self, v: f32) {
        self.scrollbar_rounding = v;
    }
    pub fn scrollbar_rounding(&self) -> f32 {
        self.scrollbar_rounding
    }
    pub fn set_grab_rounding(&mut self, v: f32) {
        self.grab_rounding = v;
    }
    pub fn grab_rounding(&self) -> f32 {
        self.grab_rounding
    }
    pub fn set_tab_rounding(&mut self, v: f32) {
        self.tab_rounding = v;
    }
    pub fn tab_rounding(&self) -> f32 {
        self.tab_rounding
    }
    pub fn set_item_inner_spacing(&mut self, v: V) {
        self.item_inner_spacing = v;
    }
    pub fn item_inner_spacing(&self) -> V {
        self.item_inner_spacing
    }
    pub fn set_scrollbar_size(&mut self, v: f32) {
        self.scrollbar_size = v;
    }
    pub fn scrollbar_size(&self) -> f32 {
        self.scrollbar_size
    }
    pub fn set_grab_min_size(&mut self, v: f32) {
        self.grab_min_size = v;
    }
    pub fn grab_min_size(&self) -> f32 {
        self.grab_min_size
    }
    pub fn set_tab_border_size(&mut self, v: f32) {
        self.tab_border_size = v;
    }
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
pub struct ColorStackToken<'a>(&'a Ui, StyleColor, Color);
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
    pub fn push_style_color(&self, k: StyleColor, v: Color) -> ColorStackToken<'_> {
        let old = self.color(k);
        self.style.borrow_mut().set_color(k, v);
        ColorStackToken(self, k, old)
    }
    pub fn push_style_var(&self, v: StyleVar) -> StyleStackToken<'_> {
        StyleStackToken(self, self.style.borrow_mut().swap(v))
    }
    pub fn clone_style(&self) -> Style {
        self.style.borrow().clone()
    }
    pub(crate) fn color(&self, k: StyleColor) -> Color {
        self.style.borrow().color(k)
    }
}
