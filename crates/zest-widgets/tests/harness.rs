#![cfg(feature = "default-fonts")]
use std::time::Duration;
use zest_core::semantics::FindError;
use zest_widgets::{
    prelude::*,
    testing::{Harness, Query, TestError},
};

#[test]
fn replay_timed_batches_and_preserve_clipboard_across_redraws() -> Result<(), TestError> {
    let start = FrameInput::new(300., 180.);
    let app = || {
        Harness::new(Context::new(), start, 0, |count, ui| {
            if ui.button("Save").clicked() {
                *count += 1;
                ui.copy_text(format!("{} @ {}", *count, ui.time().as_millis()));
            }
            ui.label(format!("Count {}", *count));
        })
    };
    let mut a = app()?;
    let mut b = app()?;
    let pos = Point::new(42., 36.);
    for (millis, events) in [
        (15, vec![Event::press(pos)]),
        (20, vec![Event::Release(pos)]),
        (21, vec![]),
    ] {
        let input = FrameInput {
            time: Duration::from_millis(millis),
            ..start
        };
        a.step(input, events.clone())?;
        b.step(input, events)?;
        // Image IDs belong to different contexts. Compare layout and counters.
        assert_eq!(a.frame().layout.boxes(), b.frame().layout.boxes());
        assert_eq!(a.frame().stats, b.frame().stats);
    }
    assert_eq!(a.state, 1);
    assert_eq!(a.clipboard(), Some("1 @ 20"));
    assert_eq!(a.clipboard(), b.clipboard());
    assert!(matches!(a.step(start, []), Err(TestError::ClockReversed)));
    a.advance(Duration::from_millis(50))?;
    a.find(Query::new().named("Save"))?.click()?;
    assert_eq!(a.clipboard(), Some("2 @ 71"));
    Ok(())
}

#[test]
fn ambiguous_obscured_disabled_and_hidden_controls_never_receive_misdirected_clicks()
-> Result<(), TestError> {
    let mut app = Harness::new(
        Context::new(),
        FrameInput::new(240., 140.),
        0,
        |count, ui| {
            if ui.button("Same").clicked() {
                *count += 100;
            }
            if ui.add_enabled(false, Button::new("Disabled")).clicked() {
                *count += 100;
            }
            ui.panel(Panel::column().height(220.), |_| {});
            if ui.button("Same").clicked() {
                *count += 1;
            }
            ui.panel(Panel::column().absolute(20., 20.).width(200.), |ui| {
                if ui.button("Cover").clicked() {
                    *count += 10;
                }
            });
        },
    )?;
    let same = Query::new().named("Same");
    assert!(matches!(
        app.find(same),
        Err(TestError::Find(FindError::Ambiguous(_)))
    ));
    assert!(app.find_visible(same)?.click().is_err());
    assert!(app.find_visible(same)?.tap().is_err());
    assert!(
        app.find(Query::new().named("Disabled"))?
            .activate()
            .is_err()
    );
    let id = app.context().semantics().find_all(same)[1].id.clone();
    assert!(app.find(Query::new().id(&id))?.click().is_err());
    assert_eq!(app.state, 0);
    app.find(Query::new().named("Cover"))?.tap()?;
    assert_eq!(app.state, 10);
    app.find(Query::new().id(&id))?.activate()?;
    assert_eq!(app.state, 11);
    assert!(app.find_visible(Query::new().id(&id)).is_ok());
    Ok(())
}

#[test]
fn continuous_redraw_does_not_hang_a_test() -> Result<(), TestError> {
    let mut app = Harness::new(
        Context::new(),
        FrameInput::new(240., 140.),
        0,
        |frames, ui| {
            *frames += 1;
            ui.request_repaint();
        },
    )?;
    assert!(matches!(app.settle(), Err(TestError::RepaintLoop)));
    assert_eq!(app.state, 9);
    Ok(())
}
