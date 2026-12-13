use std::time::Duration;
use zest_extras::*;
use zest_widgets::{
    prelude::*,
    testing::{Harness, Query},
};

#[test]
fn grid_commits_on_focus_loss_and_cancels_on_escape() {
    let mut grid = DataGrid::new("data", [Column::new("City")]);
    grid.push(["London"]);
    let mut app = Harness::new(
        Context::new(),
        FrameInput::new(500., 350.),
        grid,
        |g, ui| {
            g.show(ui, "data", 310.);
        },
    )
    .unwrap();
    let cell = || Query::new().named("Cell 1 1");
    app.find(cell()).unwrap().click().unwrap();
    app.find(cell()).unwrap().replace_text("Lisbon").unwrap();
    app.key(Key::Escape).unwrap();
    assert_eq!(app.state.cell(0, 0), Some("London"));
    app.find(cell()).unwrap().click().unwrap();
    app.find(cell()).unwrap().replace_text("Rome").unwrap();
    app.find(Query::new().named("Filter City"))
        .unwrap()
        .click()
        .unwrap();
    assert_eq!(app.state.cell(0, 0), Some("Rome"));
    assert!(
        app.context()
            .semantics()
            .nodes()
            .iter()
            .any(|n| n.name == "Filter City" && n.state.focused)
    );
}

#[test]
fn edit_sort_move_filter() {
    let mut grid = DataGrid::new(
        "data",
        [Column::new("Name").sortable(), Column::new("City")],
    );
    grid.push(["Ben", "London"]);
    grid.push(["Ana", "Lisbon"]);
    for i in 0..1000 {
        grid.push([format!("user{i}"), "Tokyo".into()]);
    }
    let mut app = Harness::new(
        Context::new(),
        FrameInput::new(680., 380.),
        grid,
        |g, ui| {
            g.show(ui, "data", 360.);
        },
    )
    .unwrap();
    app.find(Query::new().named("Sort by Name"))
        .unwrap()
        .click()
        .unwrap();
    assert_eq!(app.state.visible_rows()[0], 1);
    app.find(Query::new().named("Move City left"))
        .unwrap()
        .click()
        .unwrap();
    assert_eq!(app.state.columns(), &[1, 0]);
    app.find(Query::new().named("Cell 2 2"))
        .unwrap()
        .click()
        .unwrap();
    app.find(Query::new().named("Cell 2 2"))
        .unwrap()
        .replace_text("Rome")
        .unwrap();
    app.key(Key::Enter).unwrap();
    assert_eq!(app.state.cell(1, 1), Some("Rome"));
    app.find(Query::new().named("Filter City"))
        .unwrap()
        .replace_text("roM")
        .unwrap();
    assert_eq!(app.state.visible_rows(), &[1]);
}

#[test]
fn leap_day_and_reverse_range() {
    let d = Date::from_ymd_opt(2024, 2, 29).unwrap();
    let mut app = Harness::new(
        Context::new(),
        FrameInput::new(500., 440.),
        DatePicker::new(d).range(),
        |p, ui| {
            p.show(ui, "calendar");
        },
    )
    .unwrap();
    app.find(Query::new().named("2024-02-29"))
        .unwrap()
        .click()
        .unwrap();
    assert!(app.state.selection().is_none());
    app.find(Query::new().named("2024-02-12"))
        .unwrap()
        .click()
        .unwrap();
    assert_eq!(
        app.state.selection(),
        Some((Date::from_ymd_opt(2024, 2, 12).unwrap(), d))
    );
    let mut single = DatePicker::new(d);
    single.select(d);
    assert_eq!(single.selection(), Some((d, d)));
}
#[test]
fn toast_link_and_plot() {
    let mut toast = Toast::default();
    toast.push("Done", Duration::from_secs(1));
    let mut app = Harness::new(
        Context::new(),
        FrameInput::new(640., 550.),
        (toast, Plot::new([1., 3., 2.]), false),
        |s, ui| {
            ui.panel(Panel::column().height(90.), |_| {});
            if RichText::new()
                .styled("Docs ", Font::new(15., 700), Color::BLACK)
                .link("Read", "/docs")
                .show(ui, "rich")
                == Some("/docs")
            {
                s.2 = true;
            }
            s.1.show(ui, "Samples", 130.);
            Plot::new([-1., 2., 0.]).bars().show(ui, "Bars", 130.);
            s.0.show(ui, "messages");
        },
    )
    .unwrap();
    app.advance(Duration::from_millis(120)).unwrap();
    app.find(Query::new().named("Read"))
        .unwrap()
        .click()
        .unwrap();
    assert!(app.state.2);
    app.find(Query::new().named("Samples"))
        .unwrap()
        .click()
        .unwrap();
    assert_eq!(app.state.1.selection(), Some((1, 3.)));
    app.advance(Duration::from_secs(1)).unwrap();
    assert!(app.state.0.is_empty());
}
#[test]
fn code_completion() {
    let mut app = Harness::new(
        Context::new(),
        FrameInput::new(620., 500.),
        TextBuffer::new(""),
        |s, ui| {
            ui.add(CodeEditor::new(s).completions(["println"]));
        },
    )
    .unwrap();
    app.find(Query::new().named("Source"))
        .unwrap()
        .type_text("fn main() {\n // demo\n prin")
        .unwrap();
    app.find(Query::new().named("Complete println"))
        .unwrap()
        .click()
        .unwrap();
    assert!(app.state.text().ends_with("println"));
}
#[test]
fn typed_drag() {
    let mut app = Harness::new(
        Context::new(),
        FrameInput::new(400., 300.),
        (DragDrop::default(), None),
        |s, ui| {
            let target = ui.button("Target");
            let source = ui.button("Source");
            s.0.target(ui, &target, "here");
            s.0.source(&source, || 42);
            if let Some(result) = s.0.finish(ui) {
                s.1 = Some(result);
            }
        },
    )
    .unwrap();
    let p = |name| Query::new().named(name);
    let a = app.find(p("Source")).unwrap().bounds().unwrap().origin;
    let b = app.find(p("Target")).unwrap().bounds().unwrap().origin;
    let pt = |a: Point<Logical>| Point::new(a.x + 14., a.y + 14.);
    app.send([
        Event::press(pt(a)),
        Event::Move(pt(b)),
        Event::Release(pt(b)),
    ])
    .unwrap();
    assert_eq!(app.state.1, Some(("here", 42)));
}

#[test]
fn transformed_drag_uses_visible_shapes() {
    let mut app = Harness::new(
        Context::new(),
        FrameInput::new(560., 480.),
        (DragDrop::default(), None),
        |s, ui| {
            ui.panel(
                Panel::column().absolute(30., 170.).width(140.).scale(1.5),
                |ui| {
                    let source = ui.button("Source");
                    s.0.source(&source, || 42);
                },
            );
            ui.panel(
                Panel::column()
                    .absolute(300., 170.)
                    .width(140.)
                    .rotate(0.65),
                |ui| {
                    let target = ui.button("Target");
                    s.0.target(ui, &target, "target");
                },
            );
            if let Some(item) = s.0.finish(ui) {
                s.1 = Some(item);
            }
        },
    )
    .unwrap();
    let a = app
        .find(Query::new().named("Source"))
        .unwrap()
        .bounds()
        .unwrap();
    let b = app
        .find(Query::new().named("Target"))
        .unwrap()
        .bounds()
        .unwrap();
    let center = |r: Rect<Logical>| {
        Point::new(
            r.origin.x + r.size.width * 0.5,
            r.origin.y + r.size.height * 0.5,
        )
    };
    let drop_at = |at| [Event::press(center(a)), Event::Move(at), Event::Release(at)];
    // The upper-right corner of the bounding box lies outside the rotated target.
    app.send(drop_at(Point::new(
        b.origin.x + b.size.width - 1.,
        b.origin.y + 1.,
    )))
    .unwrap();
    assert_eq!(app.state.1, None);
    app.send(drop_at(center(b))).unwrap();
    assert_eq!(app.state.1, Some(("target", 42)));
}

#[test]
fn calendar_range_survives_navigation_across_years_with_reduced_motion() {
    let dec = Date::from_ymd_opt(2026, 12, 28).unwrap();
    let jan = Date::from_ymd_opt(2027, 1, 4).unwrap();
    let mut ctx = Context::new();
    ctx.theme.transition = Duration::ZERO;
    let mut app = Harness::new(
        ctx,
        FrameInput::new(520., 460.),
        DatePicker::new(dec).range(),
        |picker, ui| {
            picker.show(ui, "date");
        },
    )
    .unwrap();
    let q = |name| Query::new().named(name);
    app.find(q("2026-12-28")).unwrap().click().unwrap();
    app.find(q("Next month")).unwrap().click().unwrap();
    app.find(q("January 2027")).unwrap();
    app.find(q("2027-01-04")).unwrap().click().unwrap();
    assert_eq!(app.state.selection(), Some((dec, jan)));
    app.find(q("Previous month")).unwrap().click().unwrap();
    app.find(q("December 2026")).unwrap();
    assert_eq!(app.state.selection(), Some((dec, jan)));
}

#[test]
fn plot_navigates_around_missing_samples_and_handles_extreme_values() {
    let mut app = Harness::new(
        Context::new(),
        FrameInput::new(540., 340.),
        Plot::new([-f64::MAX, f64::NAN, f64::MAX]),
        |line, ui| {
            line.show(ui, "Line", 90.);
            Plot::new([-f64::MAX, 0., f64::MAX])
                .bars()
                .show(ui, "Bars", 90.);
        },
    )
    .unwrap();
    app.find(Query::new().named("Line"))
        .unwrap()
        .click()
        .unwrap();
    assert_eq!(app.state.selection(), None);
    app.key(Key::Right).unwrap();
    assert_eq!(app.state.selection(), Some((0, -f64::MAX)));
    app.key(Key::Right).unwrap();
    assert_eq!(app.state.selection(), Some((2, f64::MAX)));
    app.key(Key::Left).unwrap();
    assert_eq!(app.state.selection(), Some((0, -f64::MAX)));
    app.state.set_values([f64::INFINITY]);
    assert!(app.state.selection().is_none());
}
