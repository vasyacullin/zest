use std::time::Duration;
use zest_extras::*;
use zest_widgets::{
    prelude::*,
    testing::{Harness, Query},
};

#[test]
fn grid_rejects_invalid_row_extents_and_recovers_with_the_same_data() -> Result<(), UiError> {
    let mut ctx = Context::new();
    let mut grid = DataGrid::new("cities", [Column::new("City")]);
    grid.push(["Lisbon"]);
    grid.push(["Tokyo"]);
    let input = FrameInput::new(460., 320.);
    let show = |grid: &mut DataGrid, ui: &mut Ui<'_>| grid.show(ui, "cities", 270.);
    ctx.frame(input, |ui| {
        assert_eq!(show(&mut grid, ui).range.rows, 0..2);
    })?;
    let cell = ctx
        .semantics()
        .find_target(Query::new().named("Cell 1 1"))
        .unwrap();
    // Start an edit and keep it uncommitted across the failed frames.
    assert!(ctx.activate(&cell));
    for _ in 0..2 {
        ctx.frame(input, |ui| {
            show(&mut grid, ui);
        })?;
    }
    let editor = ctx
        .semantics()
        .find_target(Query::new().named("Cell 1 1"))
        .unwrap();
    assert!(ctx.replace_text(&editor, "Porto"));
    ctx.frame(input, |ui| {
        show(&mut grid, ui);
    })?;
    assert_eq!(ctx.editor_snapshot(editor.id()).unwrap().text(), "Porto");
    for height in [
        -5.,
        -1.,
        f32::NAN,
        f32::INFINITY,
        f32::NEG_INFINITY,
        f32::MAX,
    ] {
        let result = ctx.frame(input, |ui| {
            let theme = Theme {
                control_height: height,
                ..ui.theme()
            };
            let response = ui.with_theme(theme, |ui| show(&mut grid, ui));
            assert!(response.range.rows.is_empty());
            assert!(response.activated.is_none());
            assert!(!response.selection_changed);
        });
        assert!(matches!(
            result,
            Err(UiError::InvalidWidget(_, "grid row height"))
        ));
        assert!(editor.is_live(ctx.scene()));
        assert_eq!(ctx.scene().focused(), Some(editor.id()));
        assert_eq!(grid.cell(0, 0), Some("Lisbon"));
    }
    ctx.frame(input, |ui| {
        assert_eq!(show(&mut grid, ui).range.rows, 0..2);
    })?;
    assert!(editor.is_live(ctx.scene()));
    assert_eq!(ctx.editor_snapshot(editor.id()).unwrap().text(), "Porto");
    assert!(ctx.handle_event(Event::key(Key::Enter, true)));
    ctx.frame(input, |ui| {
        show(&mut grid, ui);
    })?;
    assert_eq!(grid.cell(0, 0), Some("Porto"));
    Ok(())
}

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

#[test]
fn dense_plot_selects_original_samples_and_skips_missing_readings()
-> Result<(), Box<dyn std::error::Error>> {
    let mut values = vec![23.; 100_001];
    values[0] = f64::NAN;
    values[50_001] = f64::INFINITY;
    values[100_000] = f64::NEG_INFINITY;
    let mut app = Harness::new(
        Context::new(),
        FrameInput::new(400., 250.),
        Plot::new(values),
        |plot, ui| {
            plot.show(ui, "Readings", 160.);
        },
    )?;
    assert!(app.frame().stats.primitives < 4 * 400 + 10);
    app.find_visible(Query::new().named("Readings"))?.click()?;
    assert_eq!(app.state.selection(), Some((50_000, 23.)));
    app.key(Key::Right)?;
    assert_eq!(app.state.selection(), Some((50_002, 23.)));
    app.key(Key::Home)?;
    assert_eq!(app.state.selection(), Some((1, 23.)));
    app.key(Key::End)?;
    assert_eq!(app.state.selection(), Some((99_999, 23.)));
    assert!(app.state.set_selection(Some(49_000)));
    assert!(!app.state.set_selection(Some(49_000)));
    assert!(app.state.set_selection(Some(usize::MAX)));
    assert_eq!(app.state.selection(), None);
    assert!(!app.state.set_selection(Some(50_001)));
    app.state.set_values([]);
    assert!(app.state.values().is_empty());
    app.resize(Size::new(0., 0.), ScaleFactor::default())?;
    app.resize(Size::new(320., 200.), ScaleFactor::new(2.)?)?;
    assert_eq!(app.state.selection(), None);
    Ok(())
}

#[test]
fn dense_bars_preserve_both_signs_and_the_source_selection() -> Result<(), UiError> {
    let mut values = vec![0.; 200_000];
    values[100_000] = -f64::MAX;
    values[100_001] = f64::MAX;
    let mut plot = Plot::new(values).bars();
    plot.set_selection(Some(100_002));
    let frame = Context::new().frame(FrameInput::new(360., 200.), |ui| {
        plot.show(ui, "Extremes", 120.);
    })?;
    let bars = frame.display_list.quads();
    let peaks: Vec<_> = bars
        .iter()
        .filter(|q| q.bounds.size.height > 50. && q.bounds.size.width < 4.)
        .collect();
    assert_eq!(peaks.len(), 2);
    assert_eq!(peaks[0].bounds.origin.x, peaks[1].bounds.origin.x);
    assert!(peaks[0].bounds.origin.y + 50. < peaks[1].bounds.origin.y);
    assert!(bars.len() <= 2 * 360 + 2);
    assert_eq!(plot.selection(), Some((100_002, 0.)));
    Ok(())
}
