use super::*;

#[test]
fn renders_without_a_device() {
    let mut ctx = app::context();
    let mut app = Workbench::default();
    ctx.frame(FrameInput::new(1220., 840.), |ui| app.ui(ui, None).unwrap())
        .unwrap();
    assert!(ctx.scene().stats().nodes < 450);
}

use zest::semantics::{SemanticQuery as Query, SemanticTarget};
struct Harness {
    ctx: Context,
    app: Workbench,
}
impl Harness {
    fn new() -> Self {
        let mut app = Self {
            ctx: app::context(),
            app: Workbench::default(),
        };
        app.frame();
        app
    }
    fn frame(&mut self) -> Frame {
        self.ctx
            .frame(FrameInput::new(1220., 840.), |ui| {
                self.app.ui(ui, None).unwrap()
            })
            .unwrap()
    }
    fn find(&self, name: &str) -> SemanticTarget {
        self.ctx
            .semantics()
            .find_target(Query::new().named(name).input_allowed(true))
            .unwrap()
    }
    fn click(&mut self, name: &str) -> Frame {
        assert!(self.ctx.activate(&self.find(name)));
        let acted = self.frame();
        self.frame();
        acted
    }
    fn shortcut(&mut self, key: Shortcut) {
        assert!(self.ctx.handle_event(Event::Shortcut(key)));
        self.frame();
        self.frame();
    }
}

#[test]
fn default_workspace_has_no_horizontal_overflow() {
    let mut h = Harness::new();
    let mut overflow = Vec::new();
    for (w, height) in [
        (960., 620.),
        (1100., 740.),
        (1220., 840.),
        (1380., 960.),
        (1493.33, 948.21),
    ] {
        let frame = h
            .ctx
            .frame(FrameInput::new(w, height), |ui| h.app.ui(ui, None).unwrap())
            .unwrap();
        for node in frame.layout.boxes() {
            if node.scroll.max_offset.x > 0.0 {
                overflow.push((
                    w,
                    node.bounds.origin,
                    node.bounds.size.width,
                    node.scroll.max_offset.x,
                    format!("{:?}", node.id),
                ));
            }
        }
    }
    assert!(overflow.is_empty(), "{overflow:#?}");
}

#[test]
fn viewport_menu_shares_commands_history_and_export_with_the_toolbar() {
    let mut h = Harness::new();
    let start = h.app.book.current;
    let viewport = h.find("Material viewport");
    assert!(h.ctx.focus(&viewport));
    assert!(h.ctx.handle_event(Event::ContextMenu(None)));
    h.frame();
    let reset = h.find("Reset camera");
    assert_eq!(h.ctx.scene().focused(), Some(reset.id()));
    assert_eq!(
        h.ctx
            .semantics()
            .node(reset.id())
            .unwrap()
            .description
            .as_deref(),
        Some("F4")
    );
    h.click("Toggle pin");
    assert!(h.app.book.current().pinned);
    assert_eq!(h.ctx.scene().focused(), Some(viewport.id()));
    h.click("Undo");
    assert!(!h.app.book.current().pinned);
    assert!(h.ctx.show_context_menu(&viewport));
    h.frame();
    let copied = h.click("Copy WESL").clipboard.unwrap();
    assert_eq!(copied, h.app.book.current().recipe.wesl(start));
    assert!(h.ctx.show_context_menu(&viewport));
    h.frame();
    h.app.book.current = start + 1;
    assert!(h.click("Copy WESL").clipboard.is_none());
}

#[test]
fn editing_history_and_export_refer_to_the_selected_recipe() {
    let mut h = Harness::new();
    h.click("Material 2");
    assert_eq!(h.app.book.current, 2);
    let before = h.click("Copy WESL").clipboard.unwrap();
    assert!(before.contains("Saffron") && before.contains("000002"));
    h.click("Use Rose");
    let modified = h.click("Copy WESL").clipboard.unwrap();
    assert!(modified.contains("Rose"));
    h.shortcut(Shortcut::command('z'));
    assert_eq!(h.click("Copy WESL").clipboard.unwrap(), before);
    h.click("Redo");
    assert_eq!(h.click("Copy WESL").clipboard.unwrap(), modified);
    h.click("Pin material");
    h.click("Pinned");
    h.find("1 result");
    h.click("Undo");
    h.find("No materials match these filters.");
    h.click("Show all materials");
    h.find("Material 2");
    h.click("WESL");
    h.find("surface.wesl");
    h.shortcut(Shortcut::function(6));
    h.find("Material viewport");
}

#[test]
fn filter_by_id_select_last_edit_and_reveal_the_row_in_all_results() {
    let mut h = Harness::new();
    h.shortcut(Shortcut::command('f'));
    let search = h.find("Filter materials");
    assert_eq!(h.ctx.scene().focused(), Some(search.id()));
    assert!(h.ctx.type_text(&search, "#100000"));
    h.frame();
    h.click("Material 100000");
    assert_eq!(h.app.book.current, 100_000);
    h.shortcut(Shortcut::command('l'));
    h.find("Material 100000");
    let slider = h
        .ctx
        .semantics()
        .find_target(Query::new().named("Twist").role(SemanticRole::Slider))
        .unwrap();
    let b = h.ctx.layout().unwrap().visible_bounds(slider.id()).unwrap();
    let at = |fraction| {
        Point::new(
            b.origin.x + fraction * b.size.width,
            b.origin.y + b.size.height / 2.,
        )
    };
    let before = h.app.book.current();
    for event in [
        Event::press(at(0.1)),
        Event::Move(at(0.4)),
        Event::Move(at(0.8)),
        Event::Release(at(0.9)),
    ] {
        h.ctx.handle_event(event);
        h.frame();
    }
    h.frame();
    assert_ne!(h.app.book.current(), before);
    h.click("Undo");
    assert_eq!(h.app.book.current(), before);
    let undo = h
        .ctx
        .semantics()
        .find_target(Query::new().named("Undo"))
        .unwrap();
    assert!(!h.ctx.activate(&undo));
}
