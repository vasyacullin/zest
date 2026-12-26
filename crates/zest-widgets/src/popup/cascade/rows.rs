use super::*;
use crate::ui::PanelFill;
use zest_paint::Line;

pub(super) const DIVIDER: f32 = 11.;

impl Item {
    fn properties(&self, expanded: bool) -> SemanticProperties {
        let mut props = SemanticProperties::default().named(&self.entry.label);
        if let Some(hint) = &self.entry.hint {
            props = props.described(hint);
        }
        if self.children().is_some() {
            props = props.value(SemanticValue::Expanded(expanded));
        } else if let Some(checked) = self.entry.checked {
            props = props.value(SemanticValue::Checked(checked));
        }
        props
    }
}

impl Ui<'_> {
    pub(super) fn highlight(&mut self, header: &Response, item: &Item) {
        self.semantics(&header.id, item.properties(true));
        let selected = self.theme().colors.selection;
        if let Some(node) = self.build.nodes.get_mut(&header.id)
            && let Visual::Panel { fill, .. } = &mut node.visual
        {
            *fill = PanelFill::Solid(selected);
        }
    }

    pub(super) fn menu_rows(
        &mut self,
        items: &[Item],
        horizontal: bool,
        active: Option<usize>,
    ) -> Vec<Option<Response>> {
        let checks = !horizontal && items.iter().any(|item| item.entry.checked.is_some());
        let theme = self.theme();
        let colors = theme.colors;
        items
            .iter()
            .enumerate()
            .map(|(index, item)| {
                let entry = &item.entry;
                if matches!(item.command, Command::Separator) {
                    let line = if horizontal {
                        Panel::column().height(theme.control_height * 0.5).width(1.)
                    } else {
                        Panel::column().height(1.)
                    };
                    let container = if horizontal {
                        Panel::row().width(DIVIDER).padding_xy(5., 0.)
                    } else {
                        Panel::column().height(DIVIDER).padding_xy(6., 5.)
                    };
                    self.panel_with(index, container, |ui, _| {
                        ui.panel(line.background(colors.border), |_| {})
                    });
                    return None;
                }
                let expanded = active == Some(index);
                let mut row = row(theme);
                if horizontal {
                    // Wrap whole headings first. A single oversized heading
                    // can still shrink and ellipsize within its own line.
                    row.style.shrink = 1.;
                    row.style.gap = 5.;
                }
                if expanded {
                    row = row.background(colors.selection);
                }
                let key = format!("{index}:{}:{:?}", entry.label, entry.key);
                let (response, ()) = self.enabled(entry.enabled, |ui| {
                    ui.region_ref(
                        &key,
                        row,
                        SemanticRole::MenuItem,
                        item.properties(expanded),
                        |ui, _| {
                            let color = if entry.enabled {
                                colors.text
                            } else {
                                colors.muted
                            };
                            if checks {
                                if entry.checked == Some(true) && item.children().is_none() {
                                    mark(
                                        ui,
                                        Mark::Check,
                                        if entry.enabled { colors.accent } else { color },
                                    );
                                } else {
                                    ui.panel(Panel::column().width(14.).height(14.), |_| {});
                                }
                            } else if horizontal
                                && entry.checked == Some(true)
                                && item.children().is_none()
                            {
                                mark(ui, Mark::Check, color);
                            }
                            let label = Label::new(&entry.label).named("").color(color).ellipsize();
                            if horizontal {
                                ui.add(label.font(Font::new(theme.body.size, 570)));
                                if item.children().is_some() {
                                    mark(ui, Mark::Down, colors.muted);
                                }
                            } else {
                                ui.add(label.grow());
                                if let Some(hint) = &entry.hint {
                                    ui.add(
                                        Label::new(hint)
                                            .named("")
                                            .font(theme.caption)
                                            .color(colors.muted)
                                            .ellipsize(),
                                    );
                                }
                                if item.children().is_some() {
                                    mark(ui, Mark::Next, colors.muted);
                                }
                            }
                        },
                    )
                });
                Some(response)
            })
            .collect()
    }

    pub(super) fn menu_back(&mut self, name: &str) -> WidgetId {
        let theme = self.theme();
        self.region_ref(
            "back",
            row(theme),
            SemanticRole::MenuItem,
            SemanticProperties::default().named("Back").described(name),
            |ui, _| {
                mark(ui, Mark::Back, theme.colors.text);
                ui.add(
                    Label::new(name)
                        .named("")
                        .font(Font::new(theme.body.size, 630))
                        .ellipsize()
                        .grow(),
                );
            },
        )
        .0
        .id
    }
}

fn row(theme: Theme) -> Panel {
    Panel::row()
        .height(theme.control_height)
        .radius(theme.radius)
        .padding_xy(12., 0.)
        .gap(8.)
}

#[derive(Clone, Copy)]
enum Mark {
    Check,
    Down,
    Next,
    Back,
}

// Draw the symbols with the same strokes on every platform, including fonts
// with no check mark or arrow glyphs.
fn mark(ui: &mut Ui<'_>, mark: Mark, color: Color) {
    let style = Style {
        width: Length::Px(14.),
        height: Length::Px(14.),
        shrink: 0.,
        ..Default::default()
    };
    ui.canvas("", style, false, move |p, info| {
        let origin = info.bounds.origin;
        let point = |x, y| Point::new(origin.x + x, origin.y + y);
        let [a, b, c] = match mark {
            Mark::Check => [point(1.5, 7.), point(5.3, 10.7), point(12.5, 3.)],
            Mark::Down => [point(3.5, 5.5), point(7., 9.), point(10.5, 5.5)],
            Mark::Next => [point(5., 3.), point(9., 7.), point(5., 11.)],
            Mark::Back => [point(9., 3.), point(5., 7.), point(9., 11.)],
        };
        p.line(Line::new(a, b, 1.8, color.linear()))?;
        p.line(Line::new(b, c, 1.8, color.linear()))
    });
}
