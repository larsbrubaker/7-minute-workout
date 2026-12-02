//! Keyframed motions, one per exercise: the poses the figure moves through and how long it
//! holds and travels between them. The keyframes themselves live in `classic.rs` (the
//! twelve-exercise circuit) and `extras.rs` (the rest of the library). [`motion`] hands out the motion for an [`ExerciseId`];
//! [`Motion::sample`] gives the solved skeleton at any time, looping.
//!
//! Poses are authored in world space (see `skeleton.rs`): floor at `y = 0`, planted hands and
//! feet as IK targets at `LIMB_RADIUS` above their surface, the chair seat at [`SEAT_Y`]. The
//! props the poses lean on are drawn by `render.rs` from the same constants.

use crate::exercises::ExerciseId;

use super::skeleton::{Limb, Pose, Skeleton, LIMB_RADIUS, V2};

/// Height of the chair seat's top.
pub const SEAT_Y: f64 = 0.46;
/// Wall face for the wall sit (the wall extends to the left of it).
pub const WALL_X: f64 = -0.29;
/// Chair seat for step-ups (in front of the figure): left and right edge.
pub const STEP_CHAIR: (f64, f64) = (0.16, 0.6);
/// Chair seat for dips (behind the figure): left and right edge.
pub const DIP_CHAIR: (f64, f64) = (-0.62, -0.15);

/// A planted hand or foot's height above its surface.
pub(super) const F: f64 = LIMB_RADIUS;

/// Which way the camera looks at the figure.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum View {
    /// From the figure's right side; it faces +x.
    Side,
    /// From the front; near and far limbs are its right and left.
    Front,
}

/// One keyframe: hold `pose` for `hold` seconds, then travel to the next key in `travel`.
#[derive(Clone, Copy, Debug)]
pub struct Key {
    pub pose: Pose,
    pub hold: f64,
    pub travel: f64,
}

/// A looping animation.
#[derive(Clone, Debug)]
pub struct Motion {
    pub keys: Vec<Key>,
    pub view: View,
    /// The key that best shows the exercise (thumbnails).
    pub hero: usize,
}

/// Smooth ease in and out.
fn ease(t: f64) -> f64 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

impl Motion {
    /// Length of one loop in seconds.
    pub fn period(&self) -> f64 {
        self.keys.iter().map(|k| k.hold + k.travel).sum()
    }

    /// The skeleton `t` seconds into the loop (any `t`; it wraps).
    pub fn sample(&self, t: f64) -> Skeleton {
        let period = self.period();
        if self.keys.is_empty() {
            return Skeleton::default();
        }
        if period <= 0.0 {
            return self.keys[0].pose.solve();
        }
        let mut t = t.rem_euclid(period);
        for (i, key) in self.keys.iter().enumerate() {
            if t < key.hold {
                return key.pose.solve();
            }
            t -= key.hold;
            if t < key.travel {
                let next = &self.keys[(i + 1) % self.keys.len()].pose;
                return key.pose.blend(next, ease(t / key.travel));
            }
            t -= key.travel;
        }
        self.keys[0].pose.solve()
    }

    /// Seconds into the loop where the hero pose starts (an animation that begins from a
    /// thumbnail starts here, so the picture does not jump).
    pub fn hero_time(&self) -> f64 {
        self.keys
            .iter()
            .take(self.hero)
            .map(|k| k.hold + k.travel)
            .sum()
    }

    /// The hero pose, solved.
    pub fn hero_skeleton(&self) -> Skeleton {
        self.keys
            .get(self.hero)
            .map(|k| k.pose.solve())
            .unwrap_or_default()
    }

    /// Skeletons spread through the loop, for bounds.
    pub fn samples(&self, n: usize) -> Vec<Skeleton> {
        let period = self.period();
        (0..n)
            .map(|i| self.sample(period * i as f64 / n as f64))
            .collect()
    }
}

pub(super) fn fk(upper: f64, lower: f64) -> Limb {
    Limb::Fk { upper, lower }
}

pub(super) fn ik(x: f64, y: f64, bend: f64) -> Limb {
    Limb::Ik { x, y, bend }
}

/// The front view's left limb mirroring a right limb at (`upper`, `lower`): 180° − θ, written
/// so a blend between two mirrored poses sweeps the same way on both sides. (Writing -102° as
/// 258° or 190° as -170° would make the blend swing the arm across the body instead.)
pub(super) fn mirror_fk(upper: f64, lower: f64) -> Limb {
    fk(180.0 - upper, 180.0 - lower)
}

pub(super) fn key(pose: Pose, hold: f64, travel: f64) -> Key {
    Key { pose, hold, travel }
}

/// Standing tall, arms relaxed, feet flat at `x`.
pub(super) fn stand(x: f64) -> Pose {
    Pose {
        hip: V2::new(x, 0.875),
        torso: 90.0,
        head: 0.0,
        near_arm: fk(-95.0, -80.0),
        far_arm: fk(-85.0, -75.0),
        near_leg: ik(x + 0.03, F, 1.0),
        far_leg: ik(x - 0.03, F, 1.0),
        near_foot: Some(0.0),
        far_foot: Some(0.0),
    }
}

/// The motion for `id`.
pub fn motion(id: ExerciseId) -> Motion {
    use super::{classic as c, extras as x};
    match id {
        ExerciseId::JumpingJacks => c::jumping_jacks(),
        ExerciseId::WallSit => c::wall_sit(),
        ExerciseId::PushUps => c::push_ups(),
        ExerciseId::Crunches => c::crunches(),
        ExerciseId::StepUps => c::step_ups(),
        ExerciseId::Squats => c::squats(),
        ExerciseId::TricepsDips => c::triceps_dips(),
        ExerciseId::Plank => c::plank(),
        ExerciseId::HighKnees => c::high_knees(),
        ExerciseId::Lunges => c::lunges(),
        ExerciseId::PushUpRotation => c::push_up_rotation(),
        ExerciseId::SidePlank => c::side_plank(),
        ExerciseId::BicepCurls => x::bicep_curls(),
        ExerciseId::PlieSquats => x::plie_squats(),
        ExerciseId::Burpees => x::burpees(),
        ExerciseId::MountainClimbers => x::mountain_climbers(),
        ExerciseId::ButtKicks => x::butt_kicks(),
        ExerciseId::GluteBridge => x::glute_bridge(),
        ExerciseId::CalfRaises => x::calf_raises(),
        ExerciseId::BicycleCrunches => x::bicycle_crunches(),
        ExerciseId::Superman => x::superman(),
        ExerciseId::LegRaises => x::leg_raises(),
        ExerciseId::JumpSquats => x::jump_squats(),
        ExerciseId::ShoulderPress => x::shoulder_press(),
        ExerciseId::LateralRaises => x::lateral_raises(),
        ExerciseId::FlutterKicks => x::flutter_kicks(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::exercises::LIBRARY;

    /// Lowest drawn point of a skeleton (limb edges, not joint centres).
    fn lowest(s: &Skeleton) -> f64 {
        s.points()
            .iter()
            .map(|p| p.y - LIMB_RADIUS)
            .fold(f64::INFINITY, f64::min)
    }

    #[test]
    fn every_exercise_has_a_looping_motion() {
        for ex in &LIBRARY {
            let m = motion(ex.id);
            assert!(m.keys.len() >= 2, "{} needs at least two keys", ex.name);
            assert!(m.period() > 0.3, "{} loops too fast", ex.name);
            assert!(m.hero < m.keys.len());
            // Wraps cleanly.
            let a = m.sample(0.0);
            let b = m.sample(m.period());
            assert!(a.hip.minus(b.hip).len() < 1e-9, "{} does not loop", ex.name);
        }
    }

    #[test]
    fn nobody_sinks_into_the_floor() {
        for ex in &LIBRARY {
            let m = motion(ex.id);
            for (i, s) in m.samples(48).iter().enumerate() {
                let low = lowest(s);
                let joint = s
                    .points()
                    .iter()
                    .position(|p| p.y - LIMB_RADIUS <= low + 1e-12)
                    .unwrap_or(0);
                assert!(
                    low > -0.035,
                    "{} dips {low:.3} below the floor at sample {i}/48 (joint {joint} of Skeleton::points)",
                    ex.name
                );
            }
        }
    }

    #[test]
    fn front_view_arms_stay_on_their_own_side() {
        // Seen from the front, the figure's right arm (near, screen right) and left arm (far)
        // never swing across the body. The jumping jack's left arm once did, because its
        // angles were written the long way round the circle (-102 to 190 degrees).
        for ex in &LIBRARY {
            let m = motion(ex.id);
            if m.view != View::Front {
                continue;
            }
            for (i, s) in m.samples(96).iter().enumerate() {
                // Only upright poses: a side plank's support arm reaches under the body.
                if (s.neck.minus(s.hip).angle() - 90.0).abs() > 20.0 {
                    continue;
                }
                let x = s.shoulder.x;
                for p in [s.near.elbow, s.near.hand] {
                    assert!(
                        p.x >= x - 0.03,
                        "{}: right arm crosses at sample {i}",
                        ex.name
                    );
                }
                for p in [s.far.elbow, s.far.hand] {
                    assert!(
                        p.x <= x + 0.03,
                        "{}: left arm crosses at sample {i}",
                        ex.name
                    );
                }
            }
        }
    }

    #[test]
    fn jumping_jack_arms_move_together() {
        let m = motion(ExerciseId::JumpingJacks);
        for (i, s) in m.samples(96).iter().enumerate() {
            let dy = (s.near.hand.y - s.far.hand.y).abs();
            assert!(dy < 0.06, "hands {dy:.2} apart in height at sample {i}");
            let spread = (s.near.hand.x - s.shoulder.x) + (s.far.hand.x - s.shoulder.x);
            assert!(
                spread.abs() < 0.06,
                "arms lopsided by {spread:.2} at sample {i}"
            );
        }
    }

    #[test]
    fn step_ups_alternate_the_lead_leg() {
        let m = motion(ExerciseId::StepUps);
        let on_seat = |y: f64| (y - (SEAT_Y + F)).abs() < 0.01;
        let on_floor = |y: f64| y < 0.12;
        let samples = m.samples(120);
        let near_leads = samples
            .iter()
            .any(|s| on_seat(s.near.ankle.y) && on_floor(s.far.ankle.y));
        let far_leads = samples
            .iter()
            .any(|s| on_seat(s.far.ankle.y) && on_floor(s.near.ankle.y));
        assert!(near_leads, "the right leg never leads");
        assert!(far_leads, "the left leg never leads");
    }

    #[test]
    fn the_rotation_arm_swings_up_without_folding() {
        // Rotating into the side plank, the free arm swings up in an arc. Blending its planted
        // hand straight from the floor to overhead once dragged the hand past the shoulder,
        // folding the arm and snapping it straight again: a visible pop.
        let m = motion(ExerciseId::PushUpRotation);
        let mut lifted = 0;
        for (i, s) in m.samples(240).iter().enumerate() {
            // A planted hand bends the arm in the push-up itself; only the free arm must not fold.
            if s.near.hand.y < F + 0.02 {
                continue;
            }
            lifted += 1;
            let reach = s.near.hand.minus(s.shoulder).len();
            assert!(
                reach > 0.5,
                "the free arm folds to {reach:.2} at sample {i}"
            );
        }
        assert!(lifted > 20, "the arm never lifts");
    }

    #[test]
    fn planted_hands_stay_put_through_a_push_up() {
        let m = motion(ExerciseId::PushUps);
        for s in m.samples(30) {
            assert!((s.near.hand.x - 0.45).abs() < 1e-9);
            assert!((s.near.hand.y - F).abs() < 1e-9);
        }
    }

    #[test]
    fn floor_exercises_touch_the_floor() {
        for id in [
            ExerciseId::PushUps,
            ExerciseId::Plank,
            ExerciseId::Crunches,
            ExerciseId::GluteBridge,
            ExerciseId::Superman,
            ExerciseId::LegRaises,
            ExerciseId::FlutterKicks,
            ExerciseId::BicycleCrunches,
            ExerciseId::MountainClimbers,
        ] {
            let s = motion(id).hero_skeleton();
            assert!(lowest(&s).abs() < 0.03, "{id:?} floats: {:.3}", lowest(&s));
        }
    }
}
