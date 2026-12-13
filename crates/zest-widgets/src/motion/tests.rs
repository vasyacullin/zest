use super::*;

fn ms(t: u64) -> Duration {
    Duration::from_millis(t)
}

#[test]
fn cubic_time_is_the_x_coordinate_even_with_vertical_tangents() {
    let curve = Easing::Bezier([[0., 0.], [0., 1.]]);
    // x(t) = t^3 so an eighth of the duration reaches the halfway value.
    let (y, slope) = curve.sample(0.125);
    assert!((y - 0.5).abs() < 1e-7);
    assert!((slope - 2.).abs() < 1e-7);
    for t in [0., 0.5, 1.] {
        let (y, slope) = Easing::Bezier([[1., 0.], [0., 1.]]).sample(t);
        assert!((y - t).abs() < 1e-5 && slope.is_finite());
    }
    for handles in [
        [[0., 0.], [1.1, 1.]],
        [[-0.1, 0.], [1., 1.]],
        [[0., f64::NAN], [1., 1.]],
    ] {
        assert!(Transition::cubic_bezier(ms(100), handles).is_none());
    }
    assert_eq!(Transition::linear(ms(0)), Transition::INSTANT);
    assert_eq!(Transition::smooth(ms(0)), Transition::INSTANT);
}

#[test]
fn interrupted_tweens_change_duration_without_jumping() {
    let mut motion = Motion::at(0.);
    assert_eq!(
        motion.update(ms(0), 1., Transition::linear(ms(100))),
        (0., true)
    );
    assert_eq!(
        motion.update(ms(25), -1., Transition::smooth(ms(50))),
        (0.25, true)
    );
    assert_eq!(
        motion.update(ms(50), -1., Transition::smooth(ms(50))),
        (-0.375, true)
    );
    assert_eq!(
        motion.update(ms(75), -1., Transition::smooth(ms(50))),
        (-1., false)
    );
    assert_eq!(motion.update(ms(76), 3., Transition::INSTANT), (3., false));
}

#[test]
fn springs_retain_position_and_velocity_across_retargets_and_dropped_frames() {
    for bad in [0., -1., f32::NAN, f32::INFINITY] {
        assert!(Transition::spring(bad, 1.).is_none());
        assert!(Transition::spring(1., bad).is_none());
    }
    for damping in [0.3, 1., 2.] {
        let spring = Transition::spring(2., damping).unwrap();
        let mut m = Motion::at(0.);
        assert_eq!(m.update(ms(100), 1., spring), (0., true));
        let initial = m;
        for t in 101..150 {
            m.update(ms(t), 1., spring);
        }
        assert_eq!(m.sample(ms(150)), initial.sample(ms(150)));
        let (value, velocity, _) = m.sample(ms(150));
        assert!(velocity > 0. && value > 0.);
        m.update(ms(150), -1., spring);
        let (at, speed, _) = m.sample(ms(150));
        assert!((value - at).abs() < 1e-12 && velocity == speed);
        assert!(m.sample(ms(151)).0 > at);
        assert_eq!(m.update(ms(10_000), -1., spring), (-1., false));
    }
}

#[test]
fn critical_response_and_overshoot_match_the_analytic_solution() {
    let (x, v) = spring(1., 0., 1., 1., 1.);
    assert!((x - 2. / std::f64::consts::E).abs() < 1e-12);
    assert!((v + 1. / std::f64::consts::E).abs() < 1e-12);
    let (over, _) = spring(1., 0., 1., 3., 4.);
    let (under, _) = spring(1., 0., 1., 0.45, 4.);
    assert!(over > 0. && under < 0.);
}
