//! Stable native identities. Never route a delayed native action to a
//! replacement widget, even if the replacement uses the same key.
use std::collections::HashMap;
use zest_core::semantics::SemanticTarget;
use zest_widgets::prelude::*;

#[derive(Default)]
pub(crate) struct Bridge {
    next: u64,
    targets: HashMap<u64, SemanticTarget>,
    ids: HashMap<SemanticTarget, u64>,
}

#[derive(Debug)]
#[cfg_attr(any(target_os = "android", test), derive(serde::Serialize))]
pub(crate) struct Item {
    pub id: u64,
    pub name: String,
    #[cfg(any(target_os = "android", test))]
    pub hint: String,
    #[cfg(any(target_os = "android", test))]
    pub radius: f64,
    #[cfg(any(target_os = "android", test))]
    pub scroll: Option<[f64; 3]>,
    pub role: String,
    pub bounds: [f64; 4],
    pub enabled: bool,
    pub focused: bool,
    pub value: String,
    pub checked: Option<bool>,
    pub range: Option<[f64; 3]>,
    pub selection: Option<[usize; 2]>,
    pub multiline: bool,
    pub color: [u8; 4],
    pub background: [u8; 4],
    pub font: f64,
}

#[derive(Debug, Default)]
#[cfg_attr(
    any(target_os = "android", test),
    derive(serde::Deserialize),
    serde(default)
)]
pub(crate) struct Action {
    #[cfg(target_os = "android")]
    pub seq: u64,
    pub id: u64,
    pub kind: String,
    pub text: String,
    pub start: usize,
    pub end: usize,
    pub value: f64,
}

impl Bridge {
    pub fn snapshot(&mut self, ctx: &Context, scale: f64) -> Vec<Item> {
        let Some(layout) = ctx.layout() else {
            return Vec::new();
        };
        let snapshot = ctx.semantics();
        let mut next = HashMap::new();
        let mut items = Vec::new();
        for node in snapshot.nodes() {
            if ctx
                .scene()
                .modal_root()
                .is_some_and(|root| !node.id.is_within(root))
            {
                continue;
            }
            if node.name.is_empty() && !node.role.focusable() {
                continue;
            }
            let Some(bounds) = layout.visible_bounds(&node.id) else {
                continue;
            };
            let Some(target) = snapshot.target(&node.id) else {
                continue;
            };
            let id = *self.ids.entry(target.clone()).or_insert_with(|| {
                self.next += 1;
                self.next
            });
            next.insert(id, target);
            let (mut value, mut checked, mut range) = (String::new(), None, None);
            match &node.value {
                Some(
                    SemanticValue::Checked(v)
                    | SemanticValue::Selected(v)
                    | SemanticValue::Expanded(v),
                ) => checked = Some(*v),
                Some(SemanticValue::Mixed) => value = "Mixed".to_owned(),
                Some(SemanticValue::Text(t)) => value = t.clone(),
                Some(SemanticValue::Choice { selected, .. }) => {
                    value = selected.clone().unwrap_or_default()
                }
                Some(SemanticValue::TreeItem { selected, .. }) => checked = Some(*selected),
                Some(SemanticValue::Range(r)) => range = Some([r.min(), r.max(), r.current()]),
                None => {}
            }
            let selection = ctx.editor_snapshot(&node.id).map(|e| e.selection_utf16());
            items.push(Item {
                id,
                name: node.name.clone(),
                #[cfg(any(target_os = "android", test))]
                hint: ctx
                    .editor_snapshot(&node.id)
                    .filter(|e| e.placeholder)
                    .map(|e| e.paragraph.text().to_owned())
                    .unwrap_or_default(),
                #[cfg(any(target_os = "android", test))]
                radius: f64::from(ctx.theme.radius) * scale,
                #[cfg(any(target_os = "android", test))]
                scroll: layout
                    .path_to_root(&node.id)
                    .find(|b| b.scroll.max_offset.y > 0.)
                    .map(|b| {
                        [
                            b.bounds.size.height,
                            b.scroll.offset.y,
                            b.scroll.max_offset.y,
                        ]
                    }),
                role: format!("{:?}", node.role),
                bounds: [
                    bounds.origin.x,
                    bounds.origin.y,
                    bounds.size.width,
                    bounds.size.height,
                ]
                .map(|v| v * scale),
                enabled: node.state.enabled,
                focused: node.state.focused,
                value,
                checked,
                range,
                selection,
                multiline: ctx.is_multiline(&node.id),
                color: ctx.theme.colors.text.0,
                background: ctx.theme.colors.surface.0,
                font: f64::from(ctx.theme.body.size) * scale,
            });
        }
        self.targets = next;
        self.ids.retain(|_, id| self.targets.contains_key(id));
        items
    }
    pub fn apply(&self, ctx: &mut Context, action: Action) -> bool {
        let Some(target) = self
            .targets
            .get(&action.id)
            .filter(|t| t.input_allowed(ctx.scene()))
        else {
            return false;
        };
        match action.kind.as_str() {
            "click" if target.id().role() != SemanticRole::TextField => ctx.activate(target),
            "focus" | "click" => ctx.focus(target),
            "value" => ctx.set_value(target, action.value),
            "scroll" if action.value.is_finite() => {
                ctx.scroll(target, Point::new(0., action.value))
            }
            "submit" if ctx.scene().focused() == Some(target.id()) => {
                ctx.handle_event(Event::key(Key::Enter, true))
            }
            "edit" if ctx.scene().focused() == Some(target.id()) => {
                ctx.native_edit_utf16(target, action.text, action.start, action.end)
            }
            _ => false,
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn mixed_checkbox_reports_a_value_until_native_activation() {
        let mut ctx = Context::new();
        let mut bridge = Bridge::default();
        let mut state = CheckState::Mixed;
        let mut draw = |ctx: &mut Context, bridge: &mut Bridge| {
            ctx.frame(FrameInput::new(300., 120.), |ui| {
                ui.checkbox_state(&mut state, "Select all");
            })
            .unwrap();
            bridge
                .snapshot(ctx, 2.)
                .into_iter()
                .find(|item| item.role == "Checkbox")
                .unwrap()
        };
        let first = draw(&mut ctx, &mut bridge);
        assert_eq!(first.checked, None);
        assert_eq!(first.value, "Mixed");
        for selected in [true, false] {
            assert!(bridge.apply(
                &mut ctx,
                Action {
                    id: first.id,
                    kind: "click".into(),
                    ..Default::default()
                }
            ));
            let next = draw(&mut ctx, &mut bridge);
            assert_eq!(next.id, first.id);
            assert_eq!(next.checked, Some(selected));
            assert!(next.value.is_empty());
        }
    }

    #[test]
    fn scrolling_a_visible_row_reveals_the_next_native_items() {
        let mut ctx = Context::new();
        let mut bridge = Bridge::default();
        let screen = |ui: &mut Ui<'_>| {
            ui.scroll_area(145., |ui| {
                for i in 0..35 {
                    ui.add_keyed(i, Button::new(format!("Row {i}")));
                }
            });
        };
        let input = FrameInput::new(360., 500.);
        ctx.frame(input, screen).unwrap();
        let items = bridge.snapshot(&ctx, 2.);
        let top = items.iter().find(|i| i.name == "Row 0").unwrap();
        let [height, offset, max] = top.scroll.unwrap();
        assert_eq!(offset, 0.);
        assert!(max > height);
        assert!(bridge.apply(
            &mut ctx,
            Action {
                id: top.id,
                kind: "scroll".into(),
                value: height,
                ..Default::default()
            }
        ));
        ctx.frame(input, screen).unwrap();
        let items = bridge.snapshot(&ctx, 2.);
        assert!(!items.iter().any(|i| i.id == top.id));
        assert!(items.iter().any(|i| i.scroll.is_some_and(|s| s[1] > 0.)));
    }
    #[test]
    fn native_ranges_and_stale_actions() {
        let mut ctx = Context::new();
        let mut text = TextBuffer::new("test");
        let mut bridge = Bridge::default();
        let input = FrameInput::new(410., 270.);
        let view = |ctx: &mut Context, text: &mut TextBuffer| {
            ctx.frame(input, |ui| {
                ui.text_edit(text, "Name");
            })
            .unwrap()
        };
        view(&mut ctx, &mut text);
        let nodes = bridge.snapshot(&ctx, 2.);
        let id = nodes.iter().find(|n| n.role == "TextField").unwrap().id;
        assert!(bridge.apply(
            &mut ctx,
            Action {
                id,
                kind: "focus".into(),
                ..Default::default()
            }
        ));
        view(&mut ctx, &mut text);
        let cmd = |end| Action {
            id,
            kind: "edit".into(),
            start: 1,
            end,
            text: "x😃й".into(),
            ..Default::default()
        };
        assert!(!bridge.apply(&mut ctx, cmd(2)));
        assert!(bridge.apply(&mut ctx, cmd(3)));
        view(&mut ctx, &mut text);
        assert_eq!(text.selected_text(), "😃");
        let json = serde_json::to_string(&bridge.snapshot(&ctx, 2.)).unwrap();
        assert!(json.contains("\"selection\":[1,3]"));
        ctx.frame(input, |_| {}).unwrap();
        view(&mut ctx, &mut text);
        assert!(!bridge.apply(
            &mut ctx,
            Action {
                id,
                kind: "focus".into(),
                ..Default::default()
            }
        ));
    }
}
