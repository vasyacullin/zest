//! Single selection across a small, fixed set of related options.
use crate::{
    input::Action,
    prelude::*,
    text::Run,
    ui::{Visual, call_site},
};

impl Ui<'_> {
    /// Select one segment by index. An out-of-range index leaves all segments
    /// unselected. Focused segments accept Left, Right, Home, End, Enter and Space.
    /// The group response reports changes to the bound index.
    #[track_caller]
    pub fn segmented(
        &mut self,
        name: impl Into<String>,
        index: &mut usize,
        options: &[impl AsRef<str>],
    ) -> Response {
        let previous = *index;
        let theme = self.theme();
        let track = if theme.is_macos() && theme.is_dark() {
            theme.colors.surface.mix(Color::BLACK, 0.16)
        } else {
            theme.colors.surface.mix(theme.colors.text, 0.1)
        };
        let panel = Panel::row()
            .padding(2.)
            .gap(1.)
            .radius(theme.radius + 1.)
            .background(track);
        let (mut group, ()) = self.region(
            call_site(),
            panel,
            SemanticRole::Group,
            SemanticProperties::default().named(name),
            |ui, _| {
                // Resolve input before painting so the old and new selection
                // always agree with the semantic tree in this same frame.
                let mut items = Vec::with_capacity(options.len());
                let mut focus = None;
                for (i, label) in options.iter().enumerate() {
                    let item = ui.push_id(i, |ui| {
                        ui.interact(SemanticRole::Selectable, label.as_ref())
                    });
                    if item.clicked() {
                        *index = i;
                    }
                    let mut next = i;
                    for action in &item.input.actions {
                        if let Action::Key(key, m) = action
                            && !m.command
                            && !m.alt
                        {
                            next = match key {
                                Key::Left => next.saturating_sub(1),
                                Key::Right => (next + 1).min(options.len() - 1),
                                Key::Home => 0,
                                Key::End => options.len() - 1,
                                _ => continue,
                            };
                            focus = Some(next);
                            *index = next;
                        }
                    }
                    items.push(item.id);
                }
                if let Some(i) = focus {
                    ui.request_focus(&items[i]);
                }
                for (i, id) in items.iter().enumerate() {
                    let selected = *index == i;
                    ui.semantics(
                        id,
                        SemanticProperties::default().value(SemanticValue::Selected(selected)),
                    );
                    let mut run = Run::new(options[i].as_ref().to_owned(), theme.body);
                    run.align = Align::Center;
                    let style = Style {
                        height: Length::Px((theme.control_height - 4.).max(1.)),
                        padding: Edges {
                            left: 11.,
                            right: 11.,
                            ..Default::default()
                        },
                        grow: 1.,
                        ..Default::default()
                    };
                    ui.install(id, style, Visual::Segment(selected), Some(run));
                }
            },
        );
        if *index != previous {
            group.mark_changed();
            self.request_repaint();
        }
        group
    }
}
