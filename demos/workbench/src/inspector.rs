use crate::model::*;
use zest::{extras::History, prelude::*};

#[derive(Default)]
pub struct Inspector {
    initial: Option<(u32, Entry)>,
}

fn slider(
    ui: &mut Ui<'_>,
    label: &str,
    value: &mut f32,
    range: std::ops::RangeInclusive<f32>,
    step: f32,
    display: String,
) -> bool {
    ui.push_id(label, |ui| {
        ui.panel(Panel::column().gap(1.0), |ui| {
            ui.panel(Panel::row().justify(Justify::SpaceBetween), |ui| {
                ui.label(label);
                ui.add(
                    Label::new(display)
                        .font(Font::new(13.0, 640))
                        .color(ui.theme().colors.accent),
                );
            });
            ui.add(Slider::new(value, range).step(step).named(label))
                .captured()
        })
    })
}

fn swatches(ui: &mut Ui<'_>, choice: &mut usize, width: f32) {
    let diameter = ((width - 32.0 - 35.0) / 8.0).floor().clamp(18.0, 24.0);
    ui.panel(Panel::row().justify(Justify::SpaceBetween), |ui| {
        ui.label("Pigment");
        ui.caption(COLORS[*choice].0);
    });
    ui.panel(Panel::row().gap(5.0).wrap(), |ui| {
        let theme = ui.theme();
        for (i, (name, color)) in COLORS.into_iter().enumerate() {
            let selected = *choice == i;
            let mut panel = Panel::column()
                .width(diameter)
                .height(diameter)
                .background(color)
                .radius(12.0);
            if selected {
                panel = panel.border(2.0, theme.colors.text);
            }
            let props = SemanticProperties::default()
                .named(format!("Use {name}"))
                .value(SemanticValue::Selected(selected));
            let (chip, _) = ui.region(i, panel, SemanticRole::Radio, props, |_, _| {});
            ui.tooltip(&chip, name);
            if chip.clicked() {
                *choice = i;
            }
        }
    });
}

impl Inspector {
    /// Consolidate a complete slider gesture into one reversible edit.
    pub fn finish(&mut self, book: &Book, history: &mut History<Change>) -> bool {
        if let Some((id, before)) = self.initial.take() {
            let after = book.entry(id);
            if before != after {
                history.record(Change { id, before, after });
                return true;
            }
        }
        false
    }

    pub fn show(
        &mut self,
        ui: &mut Ui<'_>,
        room: Size<Logical>,
        book: &mut Book,
        history: &mut History<Change>,
    ) -> bool {
        let id = book.current;
        let before = book.current();
        if self.initial.is_some_and(|(old, _)| old != id) {
            self.finish(book, history);
        }
        let mut entry = before;
        let r = &mut entry.recipe;
        let mut captured = false;
        ui.panel(Panel::column().padding(16.0).gap(11.0), |ui| {
            ui.panel(Panel::row().justify(Justify::SpaceBetween), |ui| {
                ui.caption(format!("MATERIAL   /   {id:06}"));
                if book.overrides.contains_key(&id) {
                    ui.add(
                        Label::new("Edited")
                            .color(ui.theme().colors.accent)
                            .font(ui.theme().caption),
                    );
                }
            });
            ui.add(Label::new(r.name()).heading().font(Font::new(21.0, 680)));
            ui.separator();
            swatches(ui, &mut r.swatch, room.width as f32);
            ui.label("Finish");
            ui.combo_box("Surface finish", &mut r.finish, FINISHES);
            ui.separator();
            let roughness = format!("{:.0}%", r.roughness * 100.0);
            captured |= slider(
                ui,
                "Roughness",
                &mut r.roughness,
                0.0..=1.0,
                0.01,
                roughness,
            );
            let detail = format!("{:.0}", r.bands);
            ui.enabled(r.finish != 0, |ui| {
                captured |= slider(ui, "Bands", &mut r.bands, 6.0..=40.0, 1.0, detail);
            });
            let twist = format!("{:.1}", r.twist);
            captured |= slider(ui, "Twist", &mut r.twist, 0.0..=8.0, 0.1, twist);
            let exposure = format!("{:.2}", r.exposure);
            captured |= slider(ui, "Exposure", &mut r.exposure, 0.3..=2.5, 0.05, exposure);
            ui.separator();
            ui.switch(&mut entry.pinned, "Pin material");
            if ui
                .add_enabled(*r != Recipe::base(id), Button::new("Reset material"))
                .clicked()
            {
                *r = Recipe::base(id);
            }
        });
        if entry != before {
            self.initial.get_or_insert((id, before));
            book.put(id, entry);
            ui.request_repaint();
        }
        if !captured && self.finish(book, history) {
            // A slider can be released outside its track with no final
            // value change. The earlier toolbar still needs a new undo state.
            ui.request_repaint();
        }
        entry != before
    }
}

pub fn diagnostics(ui: &mut Ui<'_>, gpu: Option<&zest::desktop::FrameRenderer>, draws: usize) {
    let stats = ui.previous_stats();
    let nodes = ui.previous_scene().stats().nodes;
    let atlas = gpu.map(|g| g.text_atlas_stats()).unwrap_or_default();
    let render = gpu
        .map(|g| g.renderer().last_frame_stats())
        .unwrap_or_default();
    ui.panel(Panel::column().padding(14.0).gap(12.0), |ui| {
        ui.heading("Frame");
        ui.caption(gpu.map_or("Headless", |g| g.renderer().adapter_name()));
        ui.separator();
        for (key, value) in [
            ("Scene nodes", nodes),
            ("Primitives", stats.primitives),
            ("UI draws", render.draw_calls as usize),
            ("Text shapes", stats.shaped),
            ("New bitmaps", stats.rasterized),
            ("CPU textures", stats.textures),
            ("Texture KiB", stats.texture_bytes / 1024),
            ("Atlas pages", atlas.pages),
            ("Packed labels", atlas.entries),
            ("Atlas KiB in use", (atlas.live_bytes / 1024) as usize),
            ("Viewport passes", draws),
        ] {
            ui.push_id(key, |ui| {
                ui.panel(Panel::row().justify(Justify::SpaceBetween), |ui| {
                    ui.caption(key);
                    ui.label(value.to_string());
                })
            });
        }
        ui.caption("UI counters reflect the last frame. An idle viewport reuses its texture.");
    });
}
