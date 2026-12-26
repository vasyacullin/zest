//! Interruptible scalar transitions. The frame clock is the only time source.
use crate::{Ui, UiError};
use std::time::Duration;

#[derive(Clone, Copy, Debug, PartialEq)]
enum Easing {
    Linear,
    Smooth,
    Bezier([[f64; 2]; 2]),
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Kind {
    Instant,
    Tween(Duration, Easing),
    Spring { omega: f64, damping: f64 },
}

/// A timing rule for [`Ui::animate`]. Springs and Bézier curves can overshoot.
/// Clamp the result when using it as opacity or another bounded property.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Transition(Kind);

impl Transition {
    /// Apply the target value immediately.
    pub const INSTANT: Self = Self(Kind::Instant);
    /// A gently underdamped spring at 2.5 Hz.
    pub const SPRING: Self = Self(Kind::Spring {
        omega: std::f64::consts::TAU * 2.5,
        damping: 0.72,
    });

    /// Interpolate at a constant rate over the duration. Zero selects [Self::INSTANT].
    pub const fn linear(duration: Duration) -> Self {
        Self::tween(duration, Easing::Linear)
    }

    /// Cubic smoothstep with zero slope at both ends.
    pub const fn smooth(duration: Duration) -> Self {
        Self::tween(duration, Easing::Smooth)
    }

    const fn tween(duration: Duration, easing: Easing) -> Self {
        if duration.is_zero() {
            Self::INSTANT
        } else {
            Self(Kind::Tween(duration, easing))
        }
    }

    /// A CSS-style timing curve from (0, 0) to (1, 1). Control point x
    /// coordinates must be in [0, 1]. Vertical overshoot is allowed.
    pub fn cubic_bezier(duration: Duration, handles: [[f64; 2]; 2]) -> Option<Self> {
        handles
            .iter()
            .all(|[x, y]| (0.0..=1.0).contains(x) && (*y as f32).is_finite())
            .then(|| Self::tween(duration, Easing::Bezier(handles)))
    }

    /// Natural frequency in cycles per second and dimensionless damping
    /// ratio. Both must be positive and finite. A ratio of 1 is critical
    /// damping. Smaller values permit oscillation.
    pub fn spring(frequency_hz: f32, damping_ratio: f32) -> Option<Self> {
        [frequency_hz, damping_ratio]
            .into_iter()
            .all(|x| x > 0. && x.is_finite())
            .then_some(Self(Kind::Spring {
                omega: std::f64::consts::TAU * f64::from(frequency_hz),
                damping: f64::from(damping_ratio),
            }))
    }
}

impl Easing {
    // Value and derivative with respect to elapsed fraction. For a cubic
    // timing curve time runs along x, so invert x before evaluating y.
    fn sample(self, time: f64) -> (f64, f64) {
        match self {
            Self::Linear => (time, 1.),
            Self::Smooth => (time * time * (3. - 2. * time), 6. * time * (1. - time)),
            Self::Bezier([[x1, y1], [x2, y2]]) => {
                let cubic = |a, b, t| {
                    let u = 1. - t;
                    3. * u * t * (u * a + t * b) + t * t * t
                };
                let t = if time <= 0. || time >= 1. {
                    time
                } else {
                    let (mut lo, mut hi) = (0., 1.);
                    for _ in 0..30 {
                        let mid = 0.5 * (lo + hi);
                        if cubic(x1, x2, mid) < time {
                            lo = mid;
                        } else {
                            hi = mid;
                        }
                    }
                    (lo + hi) * 0.5
                };
                let u = 1. - t;
                let slope = |a, b| u * u * a + 2. * u * t * (b - a) + t * t * (1. - b);
                let dx = slope(x1, x2);
                let dy = slope(y1, y2);
                (cubic(y1, y2, t), if dx > 1e-10 { dy / dx } else { 0. })
            }
        }
    }
}

#[derive(Clone, Copy)]
pub(crate) struct Motion {
    start: Duration,
    from: f64,
    velocity: f64,
    target: f32,
    transition: Transition,
}

impl Motion {
    pub(crate) fn at(target: f32) -> Self {
        Self {
            start: Duration::ZERO,
            from: f64::from(target),
            velocity: 0.,
            target,
            transition: Transition::INSTANT,
        }
    }

    // Position and velocity are evaluated from the same initial conditions
    // on every sample. Dropping intermediate frames does not alter the path.
    fn sample(self, now: Duration) -> (f64, f64, bool) {
        let elapsed = now.saturating_sub(self.start);
        let goal = f64::from(self.target);
        let rest = (goal, 0., false);
        match self.transition.0 {
            Kind::Instant => rest,
            Kind::Tween(duration, easing) => {
                if elapsed >= duration {
                    return rest;
                }
                let seconds = duration.as_secs_f64();
                let (value, slope) = easing.sample(elapsed.as_secs_f64() / seconds);
                let distance = goal - self.from;
                (
                    self.from + distance * value,
                    distance * slope / seconds,
                    true,
                )
            }
            Kind::Spring { omega, damping } => {
                let offset = self.from - goal;
                let (x, v) = spring(offset, self.velocity, omega, damping, elapsed.as_secs_f64());
                // Test both displacement and velocity to avoid stopping at
                // the first crossing of the target.
                let epsilon = 0.0001 * offset.abs().max(0.001);
                if x.abs() <= epsilon && v.abs() <= epsilon * omega {
                    rest
                } else {
                    (goal + x, v, true)
                }
            }
        }
    }

    pub(crate) fn update(
        &mut self,
        now: Duration,
        target: f32,
        transition: Transition,
    ) -> (f32, bool) {
        if transition == Transition::INSTANT {
            *self = Self::at(target);
            return (target, false);
        }
        let (value, velocity, moving) = self.sample(now);
        if !(value as f32).is_finite() || !velocity.is_finite() {
            *self = Self::at(target);
            return (target, false);
        }
        if target != self.target || (moving && self.transition != transition) {
            let preserve_speed = matches!(transition.0, Kind::Spring { .. });
            if value == f64::from(target) && (!preserve_speed || velocity == 0.) {
                *self = Self::at(target);
                return (target, false);
            }
            *self = Self {
                start: now,
                from: value,
                velocity: if preserve_speed { velocity } else { 0. },
                target,
                transition,
            };
            return (value as f32, true);
        }
        if !moving {
            *self = Self::at(target);
        }
        (value as f32, moving)
    }
}

// Closed-form damped harmonic oscillator in coordinates relative to the goal.
// The slow root uses the reciprocal form to avoid cancellation at high damping.
fn spring(x: f64, v: f64, w: f64, z: f64, t: f64) -> (f64, f64) {
    if t == 0. {
        return (x, v);
    }
    if z > 1. {
        let sum = z + (z * z - 1.).sqrt();
        let (slow, fast) = (-w / sum, -w * sum);
        let a = (v - fast * x) / (slow - fast) * (slow * t).exp();
        let b = (slow * x - v) / (slow - fast) * (fast * t).exp();
        return (a + b, a * slow + b * fast);
    }
    let decay = z * w;
    let envelope = (-decay * t).exp();
    let (s, c) = if z == 1. {
        (t, 1.)
    } else {
        let wd = w * (1. - z * z).sqrt();
        let (sin, cos) = (wd * t).sin_cos();
        (sin / wd, cos)
    };
    (
        envelope * (x * c + (v + decay * x) * s),
        envelope * (v * c - (decay * v + w * w * x) * s),
    )
}

impl Ui<'_> {
    /// Animate one scalar in the current scope. The first call shows the
    /// target immediately. On retarget, a spring keeps the current velocity.
    /// An omitted key is discarded after a successful frame. Use a unique
    /// key per call or wrap repeated items in [`Ui::push_id`].
    ///
    /// Uses [`Ui::time`] and requests frames only while moving. A zero
    /// theme transition disables motion for the current subtree.
    pub fn animate(&mut self, key: impl ToString, target: f32, transition: Transition) -> f32 {
        let key = self.tree.scoped_key(key.to_string());
        if !target.is_finite() {
            self.build.error = Some(UiError::InvalidAnimation(key, "target must be finite"));
            return 0.;
        }
        let mut state = self
            .previous
            .animations
            .get(&key)
            .copied()
            .unwrap_or_else(|| Motion::at(target));
        let transition = if self.theme.transition.is_zero() {
            Transition::INSTANT
        } else {
            transition
        };
        let (value, active) = state.update(self.time(), target, transition);
        match self.build.animations.entry(key) {
            std::collections::hash_map::Entry::Vacant(entry) => {
                entry.insert(state);
            }
            std::collections::hash_map::Entry::Occupied(entry) => {
                self.build.error = Some(UiError::InvalidAnimation(
                    entry.key().clone(),
                    "duplicate key",
                ));
            }
        }
        if active {
            self.request_repaint_after(Duration::from_millis(8));
        }
        value
    }
}

#[cfg(test)]
mod tests;
