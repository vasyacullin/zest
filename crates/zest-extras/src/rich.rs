use zest_widgets::prelude::*;

struct Span {
    text: String,
    font: Option<Font>,
    color: Option<Color>,
    href: Option<String>,
}
/// Inline formatted runs. Return link activations to the host for routing.
#[derive(Default)]
#[must_use]
pub struct RichText(Vec<Span>);
impl RichText {
    /// Start an empty sequence of formatted text runs.
    pub fn new() -> Self {
        Self::default()
    }
    /// Append a run with the default label style.
    pub fn text(mut self, text: impl Into<String>) -> Self {
        self.0.push(Span {
            text: text.into(),
            font: None,
            color: None,
            href: None,
        });
        self
    }
    /// Append a run with a specific font and text color.
    pub fn styled(mut self, text: impl Into<String>, font: Font, color: Color) -> Self {
        self.0.push(Span {
            text: text.into(),
            font: Some(font),
            color: Some(color),
            href: None,
        });
        self
    }
    /// Append an interactive run whose destination is returned by [Self::show].
    pub fn link(mut self, text: impl Into<String>, url: impl Into<String>) -> Self {
        self.0.push(Span {
            text: text.into(),
            font: None,
            color: None,
            href: Some(url.into()),
        });
        self
    }
    /// Lay out a wrapping row of runs and return the activated URL, if any.
    /// The host decides how to handle the destination.
    pub fn show(&self, ui: &mut Ui<'_>, key: impl ToString) -> Option<&str> {
        let mut activated = None;
        ui.panel_with(key, Panel::row().wrap(), |ui, _| {
            for (i, span) in self.0.iter().enumerate() {
                let mut label = Label::new(&span.text);
                if let Some(font) = span.font {
                    label = label.font(font);
                }
                if let Some(color) = span.color {
                    label = label.color(color);
                }
                if let Some(url) = span.href.as_deref() {
                    let props = SemanticProperties::default()
                        .named(&span.text)
                        .described(url);
                    let (r, _) =
                        ui.region(i, Panel::row(), SemanticRole::Button, props, |ui, r| {
                            let c = ui.theme().colors;
                            ui.add(
                                label
                                    .color(if r.hovered() { c.focus } else { c.accent })
                                    .named(""),
                            );
                        });
                    if r.hovered() {
                        ui.set_cursor(Cursor::Pointer);
                    }
                    if r.clicked() {
                        activated = Some(url);
                    }
                } else {
                    ui.add_keyed(i, label);
                }
            }
        });
        activated
    }
}
