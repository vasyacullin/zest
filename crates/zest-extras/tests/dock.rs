use zest_extras::{Dock, DockError, Edge};

#[test]
fn moving_the_last_tab_collapses_only_its_branch_and_invalid_moves_are_atomic() {
    let mut dock = Dock::new(["A", "B", "C"]).unwrap();
    let root = dock.first_pane();
    assert!(dock.select(&"B"));
    let side = dock.split(root, Edge::Right, 0.25, ["D", "E"]).unwrap();
    let bottom = dock.split_tab(&"A", side, Edge::Bottom, 0.45).unwrap();
    assert_eq!(dock.active(root), Some(&"B"));
    assert_eq!(dock.panes().len(), 3);
    assert_eq!(dock.add(side, "B"), Err(DockError::DuplicateTab));
    assert_eq!(
        dock.split_tab(&"A", bottom, Edge::Left, 0.2),
        Err(DockError::LastTab)
    );
    assert_eq!(
        dock.split_tab(&"A", side, Edge::Bottom, f64::NAN),
        Err(DockError::InvalidFraction)
    );
    dock.move_tab(&"A", root, 1).unwrap();
    assert!(dock.tabs(bottom).is_none());
    assert_eq!(dock.tabs(root), Some(["B", "A", "C"].as_slice()));
    assert_eq!(dock.active(root), Some(&"A"));
    assert_eq!(dock.move_tab(&"C", bottom, 0), Err(DockError::UnknownPane));
    assert_eq!(dock.active(root), Some(&"A"));
    dock.move_tab(&"B", root, usize::MAX).unwrap();
    assert_eq!(dock.tabs(root), Some(["A", "C", "B"].as_slice()));
    assert_eq!(dock.active(root), Some(&"B"));
    for tab in ["E", "D", "B", "A"] {
        assert_eq!(dock.close(&tab).unwrap(), tab);
    }
    assert_eq!(dock.close(&"C"), Err(DockError::LastTab));
    assert_eq!(dock.active(root), Some(&"C"));
    assert_eq!(dock.panes().len(), 1);
    assert!(matches!(
        Dock::new(["A", "A"]),
        Err(DockError::DuplicateTab)
    ));
}
use zest_core::semantics::SemanticQuery as Query;
use zest_extras::{DockResponse, PaneId};
use zest_widgets::prelude::*;

struct App {
    ctx: Context,
    dock: Dock<&'static str>,
    first: PaneId,
    second: PaneId,
}

impl App {
    fn new() -> Self {
        let mut dock = Dock::new(["Catalog", "Report"]).unwrap();
        let first = dock.first_pane();
        let second = dock.split(first, Edge::Right, 0.5, ["Details"]).unwrap();
        let mut app = Self {
            ctx: Context::new(),
            dock,
            first,
            second,
        };
        app.draw();
        app
    }
    fn draw(&mut self) -> DockResponse {
        let mut output = DockResponse::default();
        self.ctx
            .frame(FrameInput::new(800., 520.), |ui| {
                output = self
                    .dock
                    .show(ui, "dock", Size::new(760., 480.), |ui, &tab, _| {
                        ui.label(format!("Open {tab}"));
                    });
            })
            .unwrap();
        output
    }
    fn center(&self, name: &str) -> Point<Logical> {
        let target = self
            .ctx
            .semantics()
            .find_target(Query::new().named(name))
            .unwrap();
        let r = self
            .ctx
            .layout()
            .unwrap()
            .visible_bounds(target.id())
            .unwrap();
        Point::new(
            r.origin.x + r.size.width / 2.,
            r.origin.y + r.size.height / 2.,
        )
    }
    fn send(&mut self, event: Event) -> DockResponse {
        assert!(self.ctx.handle_event(event));
        self.draw()
    }
    fn drag(&mut self, name: &str, position: Point<Logical>) -> DockResponse {
        self.send(Event::press(self.center(name)));
        assert!(self.send(Event::Move(position)).dragging);
        let result = self.send(Event::Release(position));
        self.draw();
        result
    }
}

#[test]
fn pointer_drag_can_reorder_join_split_or_cancel_without_losing_tabs() {
    let mut app = App::new();
    let left = Point::new(25., 35.);
    assert!(app.drag("Report", left).layout_changed);
    assert_eq!(
        app.dock.tabs(app.first),
        Some(["Report", "Catalog"].as_slice())
    );
    assert!(app.drag("Report", Point::new(560., 235.)).layout_changed);
    assert_eq!(
        app.dock.tabs(app.second),
        Some(["Details", "Report"].as_slice())
    );
    assert_eq!(app.dock.active(app.second), Some(&"Report"));
    assert!(app.drag("Details", Point::new(200., 487.)).layout_changed);
    assert_eq!(app.dock.panes().len(), 3);
    let third = app.dock.pane_of(&"Details").unwrap();
    app.send(Event::press(app.center("Details")));
    assert!(app.send(Event::Move(Point::new(700., 100.))).dragging);
    app.send(Event::key(Key::Escape, true));
    app.draw();
    assert_eq!(app.dock.pane_of(&"Details"), Some(third));
    app.ctx.handle_event(Event::key(Key::Escape, false));
    app.ctx.handle_event(Event::Release(Point::new(700., 100.)));
    app.draw();
    assert!(!app.drag("Details", Point::new(900., 550.)).layout_changed);
    assert_eq!(app.dock.pane_of(&"Details"), Some(third));
}

#[test]
fn keyboard_switches_active_tabs_and_both_keyboard_and_pointer_resize_the_splitter() {
    let mut app = App::new();
    let catalog = app
        .ctx
        .semantics()
        .find_target(Query::new().named("Catalog"))
        .unwrap();
    assert!(app.ctx.focus(&catalog));
    assert!(app.send(Event::key(Key::Right, true)).active_changed);
    app.draw();
    assert_eq!(app.dock.active(app.first), Some(&"Report"));
    app.center("Open Report");
    let bar = app.center("Resize columns");
    app.send(Event::press(bar));
    let new = Point::new(bar.x + 98., bar.y);
    assert!(app.send(Event::Move(new)).layout_changed);
    app.send(Event::Release(new));
    app.draw();
    assert!((app.center("Resize columns").x - new.x).abs() < 1.);
    app.send(Event::key(Key::Left, true));
    app.draw();
    assert!((app.center("Resize columns").x - (new.x - 12.)).abs() < 1.);
    let reset = app.center("Resize columns");
    app.send(Event::Press {
        position: reset,
        clicks: 2,
        modifiers: Modifiers::default(),
    });
    app.send(Event::Release(reset));
    assert!((app.center("Resize columns").x - bar.x).abs() < 1.);
}

#[test]
fn a_coalesced_drag_still_uses_the_original_press_position() {
    let mut app = App::new();
    let start = app.center("Resize columns");
    let new = Point::new(start.x + 84.0, start.y);
    app.ctx.handle_event(Event::press(start));
    app.ctx.handle_event(Event::Release(new));
    assert!(app.draw().layout_changed);
    app.draw();
    assert!((app.center("Resize columns").x - new.x).abs() < 1.0);

    let start = app.center("Report");
    app.ctx.handle_event(Event::press(start));
    app.ctx
        .handle_event(Event::Release(Point::new(600.0, 245.0)));
    assert!(app.draw().layout_changed);
    assert_eq!(app.dock.pane_of(&"Report"), Some(app.second));
}
