#![cfg(feature = "default-fonts")]
use std::time::Duration;
use zest_widgets::{
    prelude::*,
    testing::{Harness, Query},
};

#[derive(Clone, Copy, Default)]
enum Mode {
    #[default]
    Bar,
    Side,
    Button,
    Context,
}

#[derive(Default)]
struct App {
    mode: Mode,
    history: Vec<&'static str>,
    revision: u32,
    dialog: bool,
    edge: bool,
    disabled: bool,
}

fn menu(revision: u32) -> Vec<MenuItem<&'static str>> {
    vec![
        MenuItem::submenu(
            "File",
            [
                MenuItem::new("New", "new").enabled(false),
                MenuItem::submenu(
                    "Export",
                    [
                        MenuItem::submenu(
                            "Raster",
                            [
                                MenuItem::new("PNG", "png").key(revision).hint("Ctrl+P"),
                                MenuItem::new("JPEG", "jpeg"),
                            ],
                        ),
                        MenuItem::new("SVG", "svg"),
                    ],
                ),
                MenuItem::separator(),
                MenuItem::new("Save", "save"),
            ],
        ),
        MenuItem::submenu("Empty", []),
        MenuItem::submenu(
            "Unavailable",
            [MenuItem::new("Undo", "undo").enabled(false)],
        ),
        MenuItem::separator(),
        MenuItem::submenu(
            "View",
            [
                MenuItem::new("Rulers", "rulers").checked(true),
                MenuItem::new("Snap", "snap").checked(false),
            ],
        ),
        MenuItem::new("Help", "help"),
    ]
}

impl App {
    fn draw(&mut self, ui: &mut Ui<'_>) {
        let actions = menu(self.revision);
        let picked = ui.enabled(!self.disabled, |ui| match self.mode {
            Mode::Bar => {
                if self.edge {
                    ui.row(|ui| {
                        ui.spacer();
                        // Place File itself at the edge. Other headings
                        // would leave room for a compact flyout on its right.
                        ui.menu_bar(actions.into_iter().take(1))
                    })
                } else {
                    ui.menu_bar(actions)
                }
            }
            Mode::Side => ui.panel(Panel::column().width(184.), |ui| ui.vertical_menu(actions)),
            Mode::Button => ui.menu_button("Tools", actions),
            Mode::Context => {
                let target = ui.button("Canvas");
                ui.context_menu(&target, actions)
            }
        });
        if let Some(action) = picked {
            self.history.push(action);
        }
        ui.spacer();
        if ui.button("Behind").clicked() {
            self.history.push("behind");
        }
    }

    fn run(self, width: f64) -> Harness<Self> {
        let mut ctx = Context::new();
        ctx.safe_area = Edges {
            left: 16.,
            right: 12.,
            top: 18.,
            bottom: 25.,
        };
        Harness::new(ctx, FrameInput::new(width, 560.), self, |app, ui| {
            if app.dialog {
                ui.modal("dialog", 560., |ui| app.draw(ui));
            } else {
                app.draw(ui);
            }
        })
        .unwrap()
    }
}

fn named(name: &str) -> Query<'_> {
    Query::new().named(name)
}
fn focus(app: &Harness<App>) -> String {
    let context = app.context();
    context
        .semantics()
        .node(context.scene().focused().unwrap())
        .unwrap()
        .name
        .clone()
}
fn rect(app: &mut Harness<App>, label: &str) -> Rect<Logical> {
    app.find_visible(named(label)).unwrap().bounds().unwrap()
}
fn center(app: &mut Harness<App>, label: &str) -> Point<Logical> {
    let r = rect(app, label);
    Point::new(
        r.origin.x + r.size.width * 0.5,
        r.origin.y + r.size.height * 0.5,
    )
}
fn activate(app: &mut Harness<App>, label: &str) {
    app.find_visible(named(label)).unwrap().activate().unwrap();
}

#[test]
fn horizontal_headers_and_deep_keyboard_navigation_are_one_focus_scope() {
    let mut app = App::default().run(1180.);
    app.send([Event::Shortcut(Shortcut::function(10))]).unwrap();
    assert_eq!(focus(&app), "File");
    for (key, name) in [
        (Key::Right, "View"),
        (Key::Left, "File"),
        (Key::End, "Help"),
        (Key::Home, "File"),
        (Key::Up, "Save"),
        (Key::Down, "Export"),
        (Key::Right, "Raster"),
        (Key::Enter, "PNG"),
        (Key::End, "JPEG"),
        (Key::Escape, "Raster"),
        (Key::Left, "Export"),
        (Key::Down, "Save"),
        (Key::Right, "Rulers"),
        (Key::Left, "Export"),
        (Key::Right, "Raster"),
        (Key::Right, "PNG"),
        (Key::Enter, "File"),
    ] {
        app.key(key).unwrap();
        assert_eq!(focus(&app), name, "{key:?}");
    }
    assert_eq!(app.state.history, ["png"]);
    assert!(app.context().scene().modal_root().is_none());
    activate(&mut app, "View");
    app.key(Key::Right).unwrap();
    assert_eq!(focus(&app), "Help");
    assert!(app.context().scene().modal_root().is_none());
    assert_eq!(app.state.history, ["png"]);
    app.key(Key::Space).unwrap();
    assert_eq!(app.state.history, ["png", "help"]);
}

#[test]
fn vertical_flyouts_open_beside_their_parent_and_report_checked_and_expanded() {
    let mut app = App {
        mode: Mode::Side,
        ..App::default()
    }
    .run(1200.);
    assert!(app.find(named("Empty")).unwrap().activate().is_err());
    assert!(app.find(named("Unavailable")).unwrap().activate().is_err());
    app.find(named("File")).unwrap().focus().unwrap();
    app.key(Key::Down).unwrap();
    assert_eq!(focus(&app), "View");
    app.key(Key::Right).unwrap();
    assert_eq!(focus(&app), "Rulers");
    let id = app.find(named("View")).unwrap().target().id().clone();
    let checked = app.find(named("Rulers")).unwrap().target().id().clone();
    let semantics = app.context().semantics();
    assert_eq!(
        semantics.node(&id).unwrap().value,
        Some(SemanticValue::Expanded(true))
    );
    assert_eq!(
        semantics.node(&checked).unwrap().value,
        Some(SemanticValue::Checked(true))
    );
    app.key(Key::Left).unwrap();
    assert_eq!(focus(&app), "View");
    app.key(Key::Up).unwrap();
    app.key(Key::Right).unwrap();
    let mut prev = rect(&mut app, "File");
    for label in ["Export", "Raster", "PNG"] {
        let next = rect(&mut app, label);
        assert!(
            next.origin.x > prev.origin.x + prev.size.width,
            "{label} {prev:?} {next:?}"
        );
        assert!(next.origin.x + next.size.width <= 1188.);
        app.find_visible(named(label)).unwrap().click().unwrap();
        prev = next;
    }
    assert_eq!(app.state.history, ["png"]);
    assert_eq!(focus(&app), "File");
}

#[test]
fn narrow_touch_drill_down_back_and_live_resize_preserve_the_active_branch() {
    let mut app = App::default().run(340.);
    for name in ["File", "Export", "Raster"] {
        app.find_visible(named(name)).unwrap().tap().unwrap();
    }
    let back = rect(&mut app, "Back");
    let leaf = rect(&mut app, "JPEG");
    assert!(back.origin.x >= 16. && leaf.origin.x + leaf.size.width < 328.);
    assert!(back.origin.y >= 18. && leaf.origin.y + leaf.size.height < 535.);
    assert!(app.find(named("Export")).is_err());
    app.find(named("Back")).unwrap().tap().unwrap();
    assert_eq!(focus(&app), "Raster");
    app.resize(Size::new(1160., 550.), app.input().scale)
        .unwrap();
    assert!(app.find(named("Back")).is_err());
    app.find_visible(named("Export")).unwrap();
    app.find_visible(named("Raster")).unwrap().tap().unwrap();
    app.resize(Size::new(322., 430.), app.input().scale)
        .unwrap();
    app.find_visible(named("Back")).unwrap();
    app.find_visible(named("JPEG")).unwrap().tap().unwrap();
    assert_eq!(app.state.history, ["jpeg"]);
    assert!(app.context().scene().modal_root().is_none());
}

#[test]
fn pointer_dwell_and_header_switch_never_steal_keyboard_selection_or_click_through() {
    let mut app = App::default().run(1160.);
    let file = center(&mut app, "File");
    let view = center(&mut app, "View");
    let behind = center(&mut app, "Behind");
    app.send([Event::Move(file)]).unwrap();
    app.advance(Duration::from_secs(1)).unwrap();
    assert!(app.context().scene().modal_root().is_none());
    app.find(named("File")).unwrap().click().unwrap();
    let export = center(&mut app, "Export");
    app.send([Event::Move(export)]).unwrap();
    app.advance(Duration::from_millis(75)).unwrap();
    assert!(app.find(named("Raster")).is_err());
    app.advance(Duration::from_millis(120)).unwrap();
    app.find_visible(named("Raster")).unwrap();
    app.key(Key::Escape).unwrap();
    app.advance(Duration::from_secs(1)).unwrap();
    assert!(app.find(named("Raster")).is_err());
    app.send([Event::Move(view)]).unwrap();
    assert_eq!(focus(&app), "Rulers");
    app.send([Event::Move(file)]).unwrap();
    assert_eq!(focus(&app), "Export");
    app.send([Event::press(behind), Event::Release(behind)])
        .unwrap();
    assert!(app.state.history.is_empty());
    assert!(app.context().scene().modal_root().is_none());
    assert_eq!(focus(&app), "File");
    let help = center(&mut app, "Help");
    activate(&mut app, "View");
    app.send([Event::press(help)]).unwrap();
    assert!(app.state.history.is_empty());
    app.send([Event::Release(help)]).unwrap();
    assert_eq!(app.state.history, ["help"]);
}

#[test]
fn button_and_context_owners_reject_replaced_descendants_and_disabled_actions() {
    for mode in [Mode::Button, Mode::Context] {
        for disable in [false, true] {
            let mut app = App {
                mode,
                ..App::default()
            }
            .run(1260.);
            if matches!(mode, Mode::Button) {
                activate(&mut app, "Tools");
            } else {
                app.find(named("Canvas")).unwrap().context_menu().unwrap();
            }
            for label in ["File", "Export", "Raster"] {
                activate(&mut app, label);
            }
            if disable {
                app.state.disabled = true;
            } else {
                app.state.revision += 1;
            }
            activate(&mut app, "PNG");
            assert!(app.state.history.is_empty());
            assert!(app.context().scene().modal_root().is_none());
        }
    }
}

#[test]
fn escape_inside_dialog_unwinds_one_level_at_a_time() {
    let mut app = App {
        dialog: true,
        ..App::default()
    }
    .run(1200.);
    let dialog = app.context().scene().modal_root().unwrap().clone();
    activate(&mut app, "File");
    activate(&mut app, "Export");
    activate(&mut app, "Raster");
    for label in ["Raster", "Export", "File"] {
        app.key(Key::Escape).unwrap();
        assert_eq!(focus(&app), label);
    }
    assert_eq!(app.context().scene().modal_root(), Some(&dialog));
}

#[test]
fn a_menu_near_the_right_edge_flips_children_inward() {
    let mut app = App {
        edge: true,
        ..App::default()
    }
    .run(1190.);
    activate(&mut app, "File");
    let export = rect(&mut app, "Export");
    assert!(export.origin.x + 2. * export.size.width > 1190.);
    activate(&mut app, "Export");
    let child = rect(&mut app, "Raster");
    assert!(
        child.origin.x + child.size.width < export.origin.x,
        "{child:?} {export:?}"
    );
    assert!(child.origin.x >= 16.);
}

#[test]
fn compact_back_remains_reachable_when_scroll_reveals_the_last_command() {
    let mut harness = Harness::new(
        Context::new(),
        FrameInput::new(320., 324.),
        None,
        |chosen, ui| {
            let many = (0..40).map(|i| MenuItem::new(format!("Недавний документ {i}"), i));
            if let Some(i) = ui.menu_bar([MenuItem::submenu(
                "Файл",
                [MenuItem::submenu("Открыть", many)],
            )]) {
                *chosen = Some(i);
            }
        },
    )
    .unwrap();
    harness.find(named("Файл")).unwrap().tap().unwrap();
    harness.find(named("Открыть")).unwrap().tap().unwrap();
    let back = harness
        .find_visible(named("Back"))
        .unwrap()
        .bounds()
        .unwrap();
    harness.key(Key::End).unwrap();
    let last = harness
        .find_visible(named("Недавний документ 39"))
        .unwrap()
        .bounds()
        .unwrap();
    assert!(last.origin.y > back.origin.y + back.size.height);
    assert_eq!(
        harness
            .find_visible(named("Back"))
            .unwrap()
            .bounds()
            .unwrap(),
        back
    );
    harness.find_visible(named("Back")).unwrap().tap().unwrap();
    assert!(harness.state.is_none());
    harness
        .find_visible(named("Открыть"))
        .unwrap()
        .tap()
        .unwrap();
    harness.key(Key::End).unwrap();
    harness.key(Key::Enter).unwrap();
    assert_eq!(harness.state, Some(39));
}

#[test]
fn non_clone_actions_can_borrow_and_long_labels_fit_with_shortcuts() {
    struct Pick<'a>(&'a str);
    let mut app = Harness::new(
        Context::new(),
        FrameInput::new(980., 420.),
        String::new(),
        |state, ui| {
            let document = String::from("draft");
            let action = MenuItem::new("Сохранить копию документа", Pick(document.as_str()))
                .hint("Ctrl+Shift+S");
            if let Some(Pick(name)) = ui.menu_bar([MenuItem::submenu("Правка", [action])]) {
                state.push_str(name);
            }
        },
    )
    .unwrap();
    app.find(named("Правка")).unwrap().activate().unwrap();
    let long = app
        .find_visible(named("Сохранить копию документа"))
        .unwrap()
        .bounds()
        .unwrap();
    assert!(long.size.width > 228.);
    assert!(
        app.frame()
            .layout
            .boxes()
            .iter()
            .all(|b| b.scroll.max_offset.x == 0.)
    );
    app.key(Key::Enter).unwrap();
    app.advance(Duration::from_secs(1)).unwrap();
    assert_eq!(app.state, "draft");
}

#[test]
fn cancelled_header_drag_and_deactivation_never_invoke_a_leaf() {
    let mut app = App::default().run(1100.);
    let help = center(&mut app, "Help");
    let elsewhere = center(&mut app, "Behind");
    activate(&mut app, "File");
    app.send([Event::press(help)]).unwrap();
    app.send([Event::Move(elsewhere), Event::Release(elsewhere)])
        .unwrap();
    assert!(app.context().scene().modal_root().is_none());
    activate(&mut app, "File");
    activate(&mut app, "Export");
    app.send([Event::Focus(false)]).unwrap();
    assert!(app.context().scene().modal_root().is_none());
    app.send([Event::Focus(true)]).unwrap();
    assert!(app.state.history.is_empty());
}

#[test]
fn wrapped_menu_headings_remain_reachable_with_their_full_semantic_name() {
    const LONG: &str = "Очень длинное название инструмента для подготовки публикации";
    let mut app = Harness::new(
        Context::new(),
        FrameInput::new(284., 456.),
        None,
        |selection, ui| {
            if let Some(command) = ui.menu_bar([
                MenuItem::new("One", 1),
                MenuItem::submenu(LONG, [MenuItem::new("Publish", 2)]),
                MenuItem::new("Last", 3),
            ]) {
                *selection = Some(command);
            }
        },
    )
    .unwrap();
    let first = app.find_visible(named("One")).unwrap().bounds().unwrap();
    let long = app.find_visible(named(LONG)).unwrap().bounds().unwrap();
    let last = app.find_visible(named("Last")).unwrap().bounds().unwrap();
    assert!(long.origin.y >= first.origin.y + first.size.height);
    assert!(last.origin.y >= long.origin.y + long.size.height);
    assert!(long.origin.x + long.size.width <= 284.);
    app.find_visible(named(LONG)).unwrap().click().unwrap();
    app.find_visible(named("Publish")).unwrap().tap().unwrap();
    assert_eq!(app.state, Some(2));
}
