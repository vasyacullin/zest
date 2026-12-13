use std::time::Duration;
use zest_widgets::prelude::*;

fn context() -> Context {
    Context::with_fonts(&[include_bytes!("../../../assets/fonts/NotoSans.ttf")]).unwrap()
}

fn input(ms: u64) -> FrameInput {
    let mut f = FrameInput::new(300., 200.);
    f.time = Duration::from_millis(ms);
    f
}
const LINEAR: Transition = Transition::linear(Duration::from_millis(100));

#[test]
fn scope_reordering_removal_and_reduced_motion_share_a_controlled_clock() {
    let mut ctx = context();
    let mut run = |ms, goals: &[(u32, f32)], reduce| {
        let mut values = Vec::new();
        let f = ctx
            .frame(input(ms), |ui| {
                let mut theme = ui.theme();
                if reduce {
                    theme.transition = Duration::ZERO;
                }
                ui.with_theme(theme, |ui| {
                    for &(id, goal) in goals {
                        ui.push_id(id, |ui| {
                            let x = ui.animate("x", goal, LINEAR);
                            values.push(x);
                        });
                    }
                });
            })
            .unwrap();
        assert_eq!(f.layout.boxes().len(), 1);
        (values, f)
    };
    let (values, first) = run(0, &[(1, 0.), (2, 100.)], false);
    assert_eq!(values, [0., 100.]);
    assert_eq!(first.repaint_after, None);
    assert!(
        run(1, &[(1, 100.), (2, 0.)], false)
            .1
            .repaint_after
            .is_some()
    );
    let (values, moving) = run(26, &[(2, 0.), (1, 100.)], false);
    assert_eq!(values, [75., 25.]);
    assert!(first.layout.same_snapshot(&moving.layout));
    assert!(!moving.stats.layout.performed);
    let (values, reduced) = run(51, &[(2, 0.)], true);
    assert_eq!(values, [0.]);
    assert_eq!(reduced.repaint_after, None);
    // A removed scope reappears at its new target without a stale track.
    let (values, done) = run(52, &[(1, 8.), (2, 0.)], false);
    assert_eq!(values, [8., 0.]);
    assert_eq!(done.repaint_after, None);
}

#[test]
fn paint_changes_without_layout_or_text_work_and_sleeps_at_rest() {
    let mut ctx = context();
    let mut run = |ms, target| {
        ctx.frame(input(ms), |ui| {
            let value = ui.animate("position", target, LINEAR);
            ui.canvas(
                "",
                Style {
                    height: Length::Px(40.),
                    ..Default::default()
                },
                false,
                move |p, info| {
                    let o = info.bounds.origin;
                    p.circle(Point::new(o.x + f64::from(value), o.y + 12.), 5., [1.; 4])
                },
            );
        })
        .unwrap()
    };
    let a = run(0, 10.);
    let b = run(10, 110.);
    assert_eq!(a.display_list, b.display_list);
    let midway = run(60, 110.);
    assert_ne!(a.display_list, midway.display_list);
    assert!(midway.repaint_after.is_some());
    assert!(midway.layout.same_snapshot(&a.layout));
    assert_eq!(midway.stats.shaped + midway.stats.rasterized, 0);
    assert_eq!(run(60, 10.).display_list, midway.display_list);
    let end = run(160, 10.);
    assert_eq!(end.display_list, a.display_list);
    assert_eq!(end.repaint_after, None);
}

#[test]
fn invalid_and_duplicate_targets_fail_without_publishing_new_tracks() {
    let mut ctx = context();
    ctx.frame(input(0), |ui| {
        ui.animate("a", 0., LINEAR);
    })
    .unwrap();
    for target in [f32::NAN, f32::INFINITY] {
        let bad = ctx.frame(input(10), |ui| {
            ui.animate("a", 1., LINEAR);
            ui.animate("b", target, LINEAR);
        });
        assert!(matches!(bad, Err(UiError::InvalidAnimation(..))));
    }
    let duplicate = ctx.frame(input(10), |ui| {
        ui.animate("a", 1., LINEAR);
        ui.animate("a", 2., LINEAR);
    });
    assert!(matches!(duplicate, Err(UiError::InvalidAnimation(..))));
    let f = ctx
        .frame(input(100), |ui| {
            assert_eq!(ui.animate("a", 1., LINEAR), 0.);
        })
        .unwrap();
    assert!(f.repaint_after.is_some());
}
