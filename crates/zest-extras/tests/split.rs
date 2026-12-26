use zest_core::semantics::SemanticQuery;
use zest_extras::{Side, SplitPane};
use zest_widgets::prelude::*;

fn draw(
    ctx: &mut Context,
    split: &mut SplitPane,
    axis: Axis,
    extent: f64,
) -> Result<([f64; 2], bool), UiError> {
    let size = |along| match axis {
        Axis::Row => Size::new(along, 48.),
        Axis::Column => Size::new(48., along),
    };
    let mut lengths = [f64::NAN; 2];
    let mut changed = false;
    ctx.frame(size(extent), |ui| {
        changed = split.show(ui, "workspace", size(extent), |_, side, room| {
            let along = if axis == Axis::Row {
                room.width
            } else {
                room.height
            };
            assert_eq!(room, size(along));
            assert!(along.is_finite() && along >= 0.);
            lengths[usize::from(side == Side::Second)] = along;
        });
    })?;
    assert!(lengths.iter().all(|v| v.is_finite()));
    Ok((lengths, changed))
}

#[test]
fn fractional_minimums_at_exact_fit_do_not_invert_the_divider_bounds() -> Result<(), UiError> {
    for axis in [Axis::Row, Axis::Column] {
        let mut ctx = Context::new();
        ctx.root = Panel::column().fill();
        let mut split = SplitPane::new(axis, 0.75).min_lengths(0.1, 0.9);
        let (lengths, changed) = draw(&mut ctx, &mut split, axis, 9.)?;
        assert_eq!(lengths, [0.1, 0.9]);
        assert!(!changed);
        let target = ctx
            .semantics()
            .find_target(SemanticQuery::new().named(if axis == Axis::Row {
                "Resize columns"
            } else {
                "Resize rows"
            }))
            .unwrap();
        assert!(ctx.focus(&target));
        assert!(ctx.handle_event(Event::key(Key::End, true)));
        assert!(!draw(&mut ctx, &mut split, axis, 9.)?.1);
        ctx.handle_event(Event::key(Key::End, false));
        for extent in [8., 3., 0., 8.] {
            assert_eq!(draw(&mut ctx, &mut split, axis, extent)?, ([0., 0.], false));
        }
        let mut empty = 0;
        ctx.frame(FrameInput::new(0., 0.), |ui| {
            split.show(ui, "workspace", ui.viewport(), |_, _, room| {
                assert_eq!(room, Size::new(0., 0.));
                empty += 1;
            });
        })?;
        assert_eq!(empty, 2);
        assert_eq!(split.fraction(), 0.75);
        assert_eq!(
            draw(&mut ctx, &mut split, axis, 408.)?,
            ([300., 100.], false)
        );
    }
    Ok(())
}

#[test]
fn overflowing_sum_of_minimums_still_splits_in_proportion() -> Result<(), UiError> {
    let mut ctx = Context::new();
    let mut split = SplitPane::new(Axis::Column, 0.2).min_lengths(f64::MAX, f64::MAX / 2.);
    let (lengths, changed) = draw(&mut ctx, &mut split, Axis::Column, 308.)?;
    assert_eq!(lengths, [200., 100.]);
    assert!(!changed);
    assert_eq!(split.fraction(), 0.2);
    Ok(())
}

#[test]
fn invalid_panel_sizes_never_leak_into_child_builders() -> Result<(), UiError> {
    let mut ctx = Context::new();
    for axis in [Axis::Row, Axis::Column] {
        let mut split = SplitPane::new(axis, f64::NAN).min_lengths(-1., f64::INFINITY);
        for invalid in [f64::INFINITY, f64::NEG_INFINITY, f64::NAN, f64::MAX, -1.] {
            for size in [Size::new(invalid, 48.), Size::new(48., invalid)] {
                let mut calls = 0;
                let result = ctx.frame(FrameInput::new(50., 50.), |ui| {
                    split.show(ui, "split", size, |_, _, available| {
                        for value in [available.width, available.height] {
                            assert!(value.is_finite() && value >= 0.);
                        }
                        if size.width == 48. {
                            assert_eq!(available.height, 0.);
                        } else {
                            assert_eq!(available.width, 0.);
                        }
                        calls += 1;
                    });
                });
                assert_eq!(calls, 2);
                assert!(matches!(result, Err(UiError::Layout(_))));
            }
        }
        assert_eq!(draw(&mut ctx, &mut split, axis, 108.)?, ([50., 50.], false));
    }
    Ok(())
}
