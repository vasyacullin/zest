use super::*;
use std::fmt::Display;
/// Настройки индикатора выполнения для [Ui::progress_bar].
pub struct Progress<'a> {
    pub(crate) ui: &'a Ui,
    pub(crate) v: f32,
    pub(crate) size: V,
}
impl Progress<'_> {
    /// Задаёт ширину и высоту индикатора.
    pub fn size(mut self, v: V) -> Self {
        self.size = v;
        self
    }
    /// Занимает место в раскладке и рисует индикатор, ограничивая долю диапазоном от 0 до 1.
    pub fn build(self) {
        let it = self.ui.item(None, self.size);
        self.ui.frame_box(it, StyleColor::FrameBg);
        self.ui
            .get_window_draw_list()
            .add_rect(
                it.a,
                [it.a[0] + self.size[0] * self.v.clamp(0., 1.), it.b[1]],
                self.ui.color(StyleColor::PlotHistogram),
            )
            .filled(true)
            .build();
    }
}
/// Число, которое ползунок может отображать и изменять.
/// Для `i32` обратное преобразование округляет до ближайшего целого.
pub trait Scalar: Copy + Display + PartialEq {
    /// Преобразует значение в число для расчёта позиции на шкале.
    fn screen(self) -> f32;
    /// Восстанавливает значение из числа на шкале.
    fn from_screen(v: f32) -> Self;
}
impl Scalar for f32 {
    fn screen(self) -> f32 {
        self
    }
    fn from_screen(v: f32) -> Self {
        v
    }
}
impl Scalar for i32 {
    fn screen(self) -> f32 {
        self as f32
    }
    fn from_screen(v: f32) -> Self {
        v.round() as i32
    }
}
/// Настройки числового ползунка, создаваемые через [Ui::slider_config].
pub struct Slider<'a, T> {
    pub(crate) ui: &'a Ui,
    pub(crate) key: String,
    pub(crate) min: T,
    pub(crate) max: T,
    pub(crate) flags: SliderFlags,
    pub(crate) format: String,
}
impl<T: Scalar> Slider<'_, T> {
    /// Заменяет набор флагов шкалы.
    pub fn flags(mut self, f: SliderFlags) -> Self {
        self.flags = f;
        self
    }
    /// Задаёт формат значения. Например, `"%.2f кг"` показывает два знака после запятой.
    /// Для целых чисел используйте `%d`. В суффиксе `%%` выводит один знак процента.
    pub fn display_format(mut self, f: impl AsRef<str>) -> Self {
        self.format = f.as_ref().into();
        self
    }
    /// Рисует ползунок, записывает новое значение в `v` и сообщает об изменении.
    pub fn build(self, v: &mut T) -> bool {
        let ui = self.ui;
        let it = ui.item(Some(&self.key), [ui.width(), ui.frame_height()]);
        ui.frame_box(it, StyleColor::FrameBg);
        let old = *v;
        let (a, b) = (self.min.screen(), self.max.screen());
        let log = self.flags.contains(SliderFlags::LOGARITHMIC) && a > 0. && b > a;
        if ui.is_item_active() {
            let f = ui.fraction(it);
            *v = T::from_screen(if log {
                a * (b / a).powf(f)
            } else {
                a + (b - a) * f
            });
            ui.state.borrow_mut().edited.insert(it.id);
        }
        let ratio = if log {
            (v.screen() / a).ln() / (b / a).ln()
        } else {
            (v.screen() - a) / (b - a).max(f32::EPSILON)
        };
        let width = ui.style.borrow().grab_min_size.max(6.);
        let x = it.a[0] + (it.b[0] - it.a[0] - width) * ratio.clamp(0., 1.);
        ui.get_window_draw_list()
            .add_rect(
                [x, it.a[1]],
                [x + width, it.b[1]],
                ui.color(StyleColor::SliderGrab),
            )
            .rounding(ui.style.borrow().grab_rounding)
            .filled(true)
            .build();
        ui.caption(it, &formatted(*v, &self.format), true);
        ui.follow_label(&self.key);
        old != *v
    }
}
pub(crate) fn formatted<T: Scalar>(value: T, fmt: &str) -> String {
    let Some((prefix, rest)) = fmt.split_once('%') else {
        return value.to_string();
    };
    let Some(i) = rest.find(['f', 'd', 'g', 'i']) else {
        return value.to_string();
    };
    let n = rest[..i]
        .trim_start_matches('.')
        .parse::<usize>()
        .unwrap_or(3)
        .min(12);
    let v = if rest.as_bytes()[i] == b'f' {
        format!("{:.*}", n, value.screen())
    } else {
        value.to_string()
    };
    format!("{prefix}{v}{}", rest[i + 1..].replace("%%", "%"))
}
