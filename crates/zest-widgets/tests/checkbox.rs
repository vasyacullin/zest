use zest_widgets::CheckState;

#[test]
fn group_state_handles_empty_and_stale_counts() {
    use CheckState::{Checked, Mixed, Unchecked};
    assert_eq!(CheckState::default(), Unchecked);
    for (selected, total, expected) in [
        (0, 0, Unchecked),
        (1, 0, Unchecked),
        (0, usize::MAX, Unchecked),
        (1, 2, Mixed),
        (usize::MAX - 1, usize::MAX, Mixed),
        (usize::MAX, usize::MAX, Checked),
        (usize::MAX, 1, Checked),
    ] {
        assert_eq!(CheckState::from_counts(selected, total), expected);
    }
}

#[cfg(feature = "default-fonts")]
mod interaction {
    use super::*;
    use std::time::Duration;
    use zest_paint::Primitive;
    use zest_widgets::{
        prelude::*,
        testing::{Harness, Query},
    };

    #[test]
    fn mixed_mark_and_input_agree_in_both_control_styles() -> Result<(), Box<dyn std::error::Error>>
    {
        for theme in [
            Theme::light(),
            Theme::dark(),
            Theme::macos(false),
            Theme::macos(true),
        ] {
            let mut context = Context::new();
            context.theme = theme;
            context.theme.transition = Duration::ZERO;
            let mut app = Harness::new(
                context,
                FrameInput::new(320., 180.),
                (CheckState::Mixed, 0, true),
                |(state, changes, enabled), ui| {
                    let mut label = String::from("All rows");
                    let response =
                        ui.enabled(*enabled, |ui| ui.checkbox_state(state, label.as_str()));
                    label.clear();
                    *changes += usize::from(response.changed());
                },
            )?;
            let query = Query::new().named("All rows").role(SemanticRole::Checkbox);
            let marks = |frame: &Frame| {
                frame
                    .display_list
                    .primitives()
                    .filter_map(|item| match item {
                        Primitive::Line { line, .. } => Some(line),
                        _ => None,
                    })
                    .collect::<Vec<_>>()
            };
            let mixed = marks(app.frame());
            assert_eq!(mixed.len(), 1);
            assert_eq!(mixed[0].start.y, mixed[0].end.y);
            assert!(mixed[0].start.x < mixed[0].end.x);
            let target = app
                .find_visible(query.value(&SemanticValue::Mixed))?
                .target()
                .clone();
            app.find_visible(query)?.click()?;
            assert_eq!(app.state, (CheckState::Checked, 1, true));
            let tick = marks(app.frame());
            assert_eq!(tick.len(), 2);
            assert_eq!(tick[0].end, tick[1].start);
            assert_eq!(
                app.find(query.value(&SemanticValue::Checked(true)))?
                    .target(),
                &target
            );
            app.find_visible(query)?.focus()?;
            app.key(Key::Space)?;
            assert_eq!(app.state, (CheckState::Unchecked, 2, true));
            assert!(marks(app.frame()).is_empty());

            app.state = (CheckState::Mixed, 2, false);
            app.advance(Duration::from_millis(25))?;
            assert!(
                app.find(query.value(&SemanticValue::Mixed))?
                    .activate()
                    .is_err()
            );
            assert_eq!(app.state, (CheckState::Mixed, 2, false));
            app.state.2 = true;
            app.advance(Duration::from_millis(25))?;
            app.find_visible(query)?.tap()?;
            assert_eq!(app.state, (CheckState::Checked, 3, true));
        }
        Ok(())
    }

    #[test]
    fn queued_activations_report_only_the_final_change() -> Result<(), Box<dyn std::error::Error>> {
        let mut ctx = Context::new();
        let draw = |ctx: &mut Context, state: &mut CheckState| {
            let mut changed = false;
            ctx.frame(FrameInput::new(320., 180.), |ui| {
                changed = ui.checkbox_state(state, "Select all").changed();
            })?;
            Ok::<_, UiError>(changed)
        };
        let mut state = CheckState::Mixed;
        assert!(!draw(&mut ctx, &mut state)?);
        let target = ctx
            .semantics()
            .find_target(Query::new().named("Select all"))?;
        for (count, expected, changed) in [
            (2, CheckState::Unchecked, true),
            (2, CheckState::Unchecked, false),
            (3, CheckState::Checked, true),
            (2, CheckState::Checked, false),
        ] {
            for _ in 0..count {
                assert!(ctx.activate(&target));
            }
            assert_eq!(draw(&mut ctx, &mut state)?, changed);
            assert_eq!(state, expected);
        }
        Ok(())
    }
}
