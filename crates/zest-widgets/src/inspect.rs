use crate::prelude::*;

pub(crate) type EditedStrings =
    std::collections::HashMap<zest_core::ScopedKey, (WidgetId, TextBuffer)>;

/// Declare editable fields for an application value.
///
/// Derive this trait on named or tuple structs. A field's name or tuple
/// index identifies its controls. Changing its label leaves that key intact.
/// Skipped fields need no implementation of this trait.
///
/// ```
/// use zest_widgets::prelude::*;
///
/// #[derive(Inspect)]
/// struct Preferences {
///     #[inspect(name = "Show labels")]
///     labels: bool,
///     #[inspect(skip)]
///     preview: Option<Vec<u8>>,
/// }
///
/// fn settings(ui: &mut Ui<'_>, prefs: &mut Preferences) {
///     if ui.inspect(prefs) {
///         prefs.preview = None;
///     }
/// }
/// # let _ = settings;
/// ```
pub trait Inspect {
    /// Declare controls for one labeled field. Return whether the edit changed its value.
    fn inspect_field(&mut self, ui: &mut Ui<'_>, label: &str) -> bool;
}
impl Ui<'_> {
    /// Inspect an application value and report whether any field changed.
    #[track_caller]
    pub fn inspect(&mut self, value: &mut impl Inspect) -> bool {
        self.push_id_ref(&crate::ui::call_site(), |ui| value.inspect_field(ui, ""))
    }
}
impl Inspect for bool {
    fn inspect_field(&mut self, ui: &mut Ui<'_>, label: &str) -> bool {
        ui.checkbox(self, label).changed()
    }
}
impl Inspect for String {
    fn inspect_field(&mut self, ui: &mut Ui<'_>, label: &str) -> bool {
        let key = ui.tree.scoped_key("inspect-string".to_owned());
        // Keep selection, IME and undo across frames. An external replacement
        // starts a new history instead of replaying edits from another value.
        let mut buffer = ui
            .build
            .edited_strings
            .remove(&key)
            .map(|(_, buffer)| buffer)
            .filter(|buffer| buffer.text() == self)
            .unwrap_or_else(|| TextBuffer::new(self.as_str()));
        ui.label(label);
        let response = ui.text_edit(&mut buffer, label);
        let changed = response.changed();
        if changed {
            buffer.text().clone_into(self);
        }
        ui.build.edited_strings.insert(key, (response.id, buffer));
        changed
    }
}
impl Inspect for TextBuffer {
    fn inspect_field(&mut self, ui: &mut Ui<'_>, label: &str) -> bool {
        ui.label(label);
        ui.text_edit(self, label).changed()
    }
}
impl Inspect for Color {
    fn inspect_field(&mut self, ui: &mut Ui<'_>, label: &str) -> bool {
        let mut changed = false;
        ui.row(|ui| {
            ui.panel(
                Panel::column()
                    .width(24.)
                    .height(24.)
                    .background(*self)
                    .radius(4.),
                |_| {},
            );
            ui.label(label);
        });
        for (name, c) in ["R", "G", "B", "A"].into_iter().zip(&mut self.0) {
            ui.push_id(name, |ui| {
                ui.row(|ui| {
                    ui.label(format!("{name}  {c}"));
                    let mut v = f32::from(*c);
                    if ui
                        .add(
                            Slider::new(&mut v, 0.0..=255.0)
                                .step(1.)
                                .named(format!("{label} {name}")),
                        )
                        .changed()
                    {
                        *c = v.round() as u8;
                        changed = true;
                    }
                })
            });
        }
        changed
    }
}
macro_rules! integer {
    ($($ty:ty),+ $(,)?) => {
        $(
            impl Inspect for $ty {
                fn inspect_field(&mut self, ui: &mut Ui<'_>, label: &str) -> bool {
                    let before = *self;
                    ui.row(|ui| {
                        ui.label(label);
                        if ui.add_keyed("minus", Button::new("−").named(format!("Decrease {label}"))).clicked() {
                            *self = self.saturating_sub(1);
                        }
                        ui.add_keyed("number", Label::new(self.to_string()));
                        if ui.add_keyed("plus", Button::new("+").named(format!("Increase {label}"))).clicked() {
                            *self = self.saturating_add(1);
                        }
                    });
                    *self != before
                }
            }
        )+
    };
}
integer!(
    u8, u16, u32, u64, u128, usize, i8, i16, i32, i64, i128, isize
);

macro_rules! float {
    ($t:ty) => {
        impl Inspect for $t {
            fn inspect_field(&mut self, ui: &mut Ui<'_>, label: &str) -> bool {
                let before = *self;
                ui.row(|ui| {
                    ui.label(format!("{label}  {:.3}", *self));
                    if ui
                        .add_keyed("minus", Button::new("−").named(format!("Decrease {label}")))
                        .clicked()
                    {
                        *self -= 0.01;
                    }
                    let mut v = *self as f32;
                    let min = v.floor().min(0.);
                    let max = v.ceil().max(1.);
                    if v.is_finite()
                        && ui
                            .add(Slider::new(&mut v, min..=max).named(label))
                            .changed()
                    {
                        *self = v as $t;
                    }
                    if ui
                        .add_keyed("plus", Button::new("+").named(format!("Increase {label}")))
                        .clicked()
                    {
                        *self += 0.01;
                    }
                });
                self.to_bits() != before.to_bits()
            }
        }
    };
}
float!(f32);
float!(f64);
