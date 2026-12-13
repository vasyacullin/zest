#![cfg(feature = "default-fonts")]
use zest_widgets::{
    prelude::*,
    testing::{Harness, Query},
};

#[derive(Default)]
struct Editor {
    document: u32,
    disabled: bool,
    actions: Vec<usize>,
    clicks: usize,
    prepared: usize,
}

impl Editor {
    fn draw(&mut self, ui: &mut Ui<'_>) {
        let doc = self.document;
        if let Some(action) = ui.menu_button(
            "Edit",
            (0..10).map(|i| {
                MenuItem::new(format!("Edit {i}"), i)
                    .key(doc)
                    .enabled(i % 3 != 0 && !self.disabled)
                    .hint(format!("Ctrl+{i}"))
            }),
        ) {
            self.actions.push(action);
        }
        let preview = ui.add_enabled(!self.disabled, Button::new("Preview"));
        if preview.clicked() {
            self.clicks += 1;
        }
        if let Some(action) = ui.context_menu(
            &preview,
            std::iter::once_with(|| {
                self.prepared += 1;
                MenuItem::new("Export", 22).key(doc)
            }),
        ) {
            self.actions.push(action);
        }
        ui.spacer();
        if ui.button("Behind").clicked() {
            self.clicks += 1;
        }
    }
    fn app() -> Harness<Self> {
        Harness::new(
            Context::new(),
            FrameInput::new(340., 372.),
            Self::default(),
            Self::draw,
        )
        .unwrap()
    }
}

fn named(name: &str) -> Query<'_> {
    Query::new().named(name)
}

fn focus(app: &Harness<Editor>) -> String {
    let ctx = app.context();
    ctx.semantics()
        .node(ctx.scene().focused().unwrap())
        .unwrap()
        .name
        .clone()
}

#[test]
fn button_menu_wraps_skips_disabled_reveals_and_restores_focus() {
    let mut app = Editor::app();
    app.find(named("Edit")).unwrap().focus().unwrap();
    assert!(app.context().context_menu_target(None).is_none());
    app.key(Key::Up).unwrap();
    assert_eq!(focus(&app), "Edit 8");
    app.find_visible(named("Edit 8").role(SemanticRole::MenuItem))
        .unwrap();
    let scene = app.context().scene();
    assert_eq!(scene.modal_root().unwrap().role(), SemanticRole::Menu);
    let nodes = app.context().semantics();
    assert_eq!(
        nodes
            .node(scene.focused().unwrap())
            .unwrap()
            .description
            .as_deref(),
        Some("Ctrl+8")
    );
    assert!(app.find(named("Edit 3")).unwrap().activate().is_err());
    app.key(Key::Down).unwrap();
    assert_eq!(focus(&app), "Edit 1");
    app.key(Key::End).unwrap();
    assert_eq!(focus(&app), "Edit 8");
    app.key(Key::Home).unwrap();
    assert_eq!(focus(&app), "Edit 1");
    app.key(Key::Down).unwrap();
    app.key(Key::Down).unwrap();
    assert_eq!(focus(&app), "Edit 4");
    app.key(Key::Enter).unwrap();
    assert_eq!(app.state.actions, [4]);
    assert_eq!(focus(&app), "Edit");
    assert!(app.context().scene().modal_root().is_none());
    let nodes = app.context().semantics();
    assert_eq!(
        nodes
            .node(app.context().scene().focused().unwrap())
            .unwrap()
            .value,
        Some(SemanticValue::Expanded(false))
    );
    app.find(named("Edit")).unwrap().tap().unwrap();
    app.find(named("Edit 2")).unwrap().click().unwrap();
    assert_eq!(app.state.actions, [4, 2]);
}

#[test]
fn pointer_keyboard_and_semantic_routes_never_activate_the_owner_or_background() {
    let mut app = Editor::app();
    assert_eq!(app.state.prepared, 0);
    let owner = app.find(named("Preview")).unwrap().target().clone();
    app.find(named("Preview")).unwrap().context_menu().unwrap();
    assert!(app.state.prepared > 0);
    assert_eq!(focus(&app), "Export");
    assert!(app.find(named("Preview")).unwrap().context_menu().is_err());
    let behind = app.find(named("Behind")).unwrap().bounds().unwrap();
    let outside = Point::new(behind.origin.x + 6., behind.origin.y + 8.);
    let menu = app.find(named("Export")).unwrap().bounds().unwrap();
    assert!(!menu.contains(outside));
    app.send([Event::press(outside), Event::Release(outside)])
        .unwrap();
    assert!(app.context().scene().modal_root().is_none());
    assert_eq!(focus(&app), "Preview");
    assert_eq!(app.context().context_menu_target(None), Some(owner));
    app.send([Event::ContextMenu(None)]).unwrap();
    app.find(named("Export")).unwrap().activate().unwrap();
    assert_eq!(app.state.actions, [22]);
    app.find(named("Preview")).unwrap().context_menu().unwrap();
    app.send([Event::ContextMenu(Some(outside))]).unwrap();
    assert!(app.context().scene().modal_root().is_none());
    assert_eq!(app.state.clicks, 0);
    app.send([Event::press(outside), Event::Release(outside)])
        .unwrap();
    assert_eq!(app.state.clicks, 1);
}

#[test]
fn changed_target_or_disabled_control_rejects_a_queued_activation() {
    let mut app = Editor::app();
    for disable in [false, true] {
        app.find(named("Preview")).unwrap().context_menu().unwrap();
        if disable {
            app.state.disabled = true;
        } else {
            app.state.document += 1;
        }
        app.find(named("Export")).unwrap().activate().unwrap();
        assert!(app.state.actions.is_empty());
        assert!(app.context().scene().modal_root().is_none());
    }
    assert!(app.find(named("Edit")).unwrap().click().is_err());
    assert!(app.find(named("Preview")).unwrap().context_menu().is_err());
}

#[test]
fn nearest_registered_owner_wins_and_nonfocusable_content_can_own_a_menu() {
    let mut app = Harness::new(
        Context::new(),
        FrameInput::new(320., 300.),
        String::new(),
        |chosen, ui| {
            let (row, ()) = ui.region(
                "row",
                Panel::column().height(154.),
                SemanticRole::Row,
                SemanticProperties::default().named("Track"),
                |ui, _| {
                    let name = ui.label("Track title");
                    if let Some(action) = ui.context_menu(&name, [MenuItem::new("Rename", "title")])
                    {
                        *chosen = action.into();
                    }
                    ui.button("Artwork");
                },
            );
            if let Some(action) = ui.context_menu(&row, [MenuItem::new("Play", "track")]) {
                *chosen = action.into();
            }
        },
    )
    .unwrap();
    app.find(named("Track title"))
        .unwrap()
        .context_menu()
        .unwrap();
    app.find(named("Rename")).unwrap().click().unwrap();
    assert_eq!(app.state, "title");
    app.find(named("Artwork")).unwrap().focus().unwrap();
    let track = app.find(named("Track")).unwrap().target().clone();
    assert_eq!(app.context().context_menu_target(None), Some(track));
    app.send([Event::ContextMenu(None)]).unwrap();
    app.key(Key::Enter).unwrap();
    assert_eq!(app.state, "track");
}
