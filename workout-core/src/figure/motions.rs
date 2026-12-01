//! Keyframed motions, one per exercise: the poses the figure moves through and how long it
//! holds and travels between them. [`motion`] hands out the motion for an [`ExerciseId`];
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

const F: f64 = LIMB_RADIUS;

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

fn fk(upper: f64, lower: f64) -> Limb {
    Limb::Fk { upper, lower }
}

fn ik(x: f64, y: f64, bend: f64) -> Limb {
    Limb::Ik { x, y, bend }
}

/// The front view's left limb mirroring a right limb at (`upper`, `lower`): 180° − θ, written
/// so a blend between two mirrored poses sweeps the same way on both sides. (Writing -102° as
/// 258° or 190° as -170° would make the blend swing the arm across the body instead.)
fn mirror_fk(upper: f64, lower: f64) -> Limb {
    fk(180.0 - upper, 180.0 - lower)
}

fn key(pose: Pose, hold: f64, travel: f64) -> Key {
    Key { pose, hold, travel }
}

/// Standing tall, arms relaxed, feet flat at `x`.
fn stand(x: f64) -> Pose {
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
    match id {
        ExerciseId::JumpingJacks => jumping_jacks(),
        ExerciseId::WallSit => wall_sit(),
        ExerciseId::PushUps => push_ups(),
        ExerciseId::Crunches => crunches(),
        ExerciseId::StepUps => step_ups(),
        ExerciseId::Squats => squats(),
        ExerciseId::TricepsDips => triceps_dips(),
        ExerciseId::Plank => plank(),
        ExerciseId::HighKnees => high_knees(),
        ExerciseId::Lunges => lunges(),
        ExerciseId::PushUpRotation => push_up_rotation(),
        ExerciseId::SidePlank => side_plank(),
    }
}

fn jumping_jacks() -> Motion {
    let closed = Pose {
        hip: V2::new(0.0, 0.875),
        torso: 90.0,
        head: 0.0,
        near_arm: fk(-78.0, -84.0),
        far_arm: mirror_fk(-78.0, -84.0),
        near_leg: ik(0.09, F, 1.0),
        far_leg: ik(-0.09, F, -1.0),
        near_foot: Some(-10.0),
        far_foot: Some(190.0),
    };
    let open = Pose {
        hip: V2::new(0.0, 0.84),
        near_arm: fk(42.0, 72.0),
        far_arm: mirror_fk(42.0, 72.0),
        near_leg: ik(0.34, F, 1.0),
        far_leg: ik(-0.34, F, -1.0),
        ..closed
    };
    let air = Pose {
        hip: V2::new(0.0, 0.95),
        near_arm: fk(-10.0, 10.0),
        far_arm: mirror_fk(-10.0, 10.0),
        near_leg: fk(-80.0, -84.0),
        far_leg: fk(-100.0, -96.0),
        ..closed
    };
    Motion {
        keys: vec![
            key(closed, 0.05, 0.16),
            key(air, 0.0, 0.16),
            key(open, 0.05, 0.16),
            key(air, 0.0, 0.16),
        ],
        view: View::Front,
        hero: 2,
    }
}

fn wall_sit() -> Motion {
    let hip_x = WALL_X + 0.09;
    let sit = Pose {
        hip: V2::new(hip_x, 0.465),
        torso: 90.0,
        head: 0.0,
        near_arm: fk(-62.0, -4.0),
        far_arm: fk(-66.0, -8.0),
        near_leg: ik(hip_x + 0.42, F, 1.0),
        far_leg: ik(hip_x + 0.38, F, 1.0),
        near_foot: Some(0.0),
        far_foot: Some(0.0),
    };
    let breathe = Pose {
        hip: V2::new(hip_x, 0.455),
        head: 4.0,
        near_arm: fk(-64.0, -6.0),
        ..sit
    };
    Motion {
        keys: vec![key(sit, 0.6, 1.4), key(breathe, 0.6, 1.4)],
        view: View::Side,
        hero: 0,
    }
}

/// Push-up top: arms straight, body one line from the head to the toes on the floor.
fn push_up_top() -> Pose {
    Pose {
        hip: V2::new(0.02, 0.44),
        torso: 18.7,
        head: -8.0,
        near_arm: ik(0.45, F, -1.0),
        far_arm: ik(0.41, F, -1.0),
        near_leg: ik(-0.78, 0.175, 1.0),
        far_leg: ik(-0.80, 0.175, 1.0),
        near_foot: Some(-78.0),
        far_foot: Some(-78.0),
    }
}

/// Push-up bottom: chest near the floor, elbows back.
fn push_up_bottom() -> Pose {
    Pose {
        hip: V2::new(0.03, 0.255),
        torso: 5.8,
        head: -2.0,
        ..push_up_top()
    }
}

fn push_ups() -> Motion {
    Motion {
        keys: vec![
            key(push_up_top(), 0.2, 0.7),
            key(push_up_bottom(), 0.1, 0.6),
        ],
        view: View::Side,
        hero: 0,
    }
}

fn crunches() -> Motion {
    let down = Pose {
        hip: V2::new(0.0, 0.08),
        torso: 180.0,
        head: 0.0,
        near_arm: fk(-8.0, 0.0),
        far_arm: fk(-4.0, 2.0),
        near_leg: ik(0.46, F, 1.0),
        far_leg: ik(0.42, F, 1.0),
        near_foot: Some(0.0),
        far_foot: Some(0.0),
    };
    let up = Pose {
        torso: 145.0,
        head: -22.0,
        near_arm: fk(12.0, 18.0),
        far_arm: fk(16.0, 22.0),
        ..down
    };
    Motion {
        keys: vec![key(down, 0.25, 0.55), key(up, 0.2, 0.6)],
        view: View::Side,
        hero: 1,
    }
}

fn step_ups() -> Motion {
    let top = SEAT_Y + F;
    let mid = (STEP_CHAIR.0 + STEP_CHAIR.1) / 2.0;
    let base = stand(-0.18);
    // The right (near) leg leads: its foot on the seat, the left still on the floor, arms
    // swinging opposite.
    let near_up = Pose {
        hip: V2::new(-0.02, 0.86),
        torso: 80.0,
        head: -4.0,
        near_arm: fk(-140.0, -100.0),
        far_arm: fk(-50.0, 0.0),
        near_leg: ik(mid - 0.06, top, 1.0),
        far_leg: ik(-0.16, F + 0.045, 1.0),
        near_foot: Some(0.0),
        far_foot: Some(-20.0),
    };
    // The next rep the left (far) leg leads.
    let far_up = Pose {
        near_arm: fk(-50.0, 0.0),
        far_arm: fk(-140.0, -100.0),
        near_leg: ik(-0.16, F + 0.045, 1.0),
        far_leg: ik(mid - 0.06, top, 1.0),
        near_foot: Some(-20.0),
        far_foot: Some(0.0),
        ..near_up
    };
    let on_top = Pose {
        hip: V2::new(mid, SEAT_Y + 0.875),
        torso: 90.0,
        head: 0.0,
        near_arm: fk(-95.0, -80.0),
        far_arm: fk(-85.0, -75.0),
        near_leg: ik(mid + 0.03, top, 1.0),
        far_leg: ik(mid - 0.03, top, 1.0),
        near_foot: Some(0.0),
        far_foot: Some(0.0),
    };
    Motion {
        keys: vec![
            // Up and down leading with the right leg…
            key(base, 0.15, 0.45),
            key(near_up, 0.0, 0.45),
            key(on_top, 0.25, 0.45),
            key(near_up, 0.0, 0.45),
            // …then with the left.
            key(base, 0.15, 0.45),
            key(far_up, 0.0, 0.45),
            key(on_top, 0.25, 0.45),
            key(far_up, 0.0, 0.45),
        ],
        view: View::Side,
        hero: 1,
    }
}

fn squats() -> Motion {
    let up = Pose {
        near_arm: fk(-80.0, -70.0),
        far_arm: fk(-75.0, -65.0),
        ..stand(0.0)
    };
    let down = Pose {
        hip: V2::new(-0.24, 0.48),
        torso: 58.0,
        head: 18.0,
        near_arm: fk(4.0, 6.0),
        far_arm: fk(0.0, 4.0),
        ..up
    };
    Motion {
        keys: vec![key(up, 0.2, 0.8), key(down, 0.15, 0.75)],
        view: View::Side,
        hero: 1,
    }
}

fn triceps_dips() -> Motion {
    let hand = DIP_CHAIR.1 - 0.03;
    let up = Pose {
        hip: V2::new(-0.17, 0.575),
        torso: 88.0,
        head: 0.0,
        near_arm: ik(hand, SEAT_Y + F, -1.0),
        far_arm: ik(hand - 0.03, SEAT_Y + F, -1.0),
        near_leg: ik(0.46, F, 1.0),
        far_leg: ik(0.42, F, 1.0),
        near_foot: Some(0.0),
        far_foot: Some(0.0),
    };
    let down = Pose {
        hip: V2::new(-0.13, 0.35),
        torso: 84.0,
        head: 4.0,
        ..up
    };
    Motion {
        keys: vec![key(up, 0.2, 0.7), key(down, 0.1, 0.7)],
        view: View::Side,
        hero: 1,
    }
}

fn plank() -> Motion {
    let hold = Pose {
        hip: V2::new(-0.056, 0.277),
        torso: 7.3,
        head: -6.0,
        near_arm: fk(-90.0, 0.0),
        far_arm: fk(-92.0, -2.0),
        near_leg: ik(-0.89, 0.17, 1.0),
        far_leg: ik(-0.91, 0.17, 1.0),
        near_foot: Some(-78.0),
        far_foot: Some(-78.0),
    };
    // The upper arms hang straight down, so the elbows rest on the floor under the shoulders.
    let breathe = Pose {
        hip: V2::new(-0.056, 0.287),
        torso: 6.6,
        head: -3.0,
        ..hold
    };
    Motion {
        keys: vec![key(hold, 0.7, 1.3), key(breathe, 0.7, 1.3)],
        view: View::Side,
        hero: 0,
    }
}

fn high_knees() -> Motion {
    let near_up = Pose {
        hip: V2::new(0.0, 0.9),
        torso: 92.0,
        head: 0.0,
        near_arm: fk(-140.0, -70.0),
        far_arm: fk(-30.0, 70.0),
        near_leg: fk(12.0, -78.0),
        far_leg: ik(0.0, F + 0.04, 1.0),
        near_foot: None,
        far_foot: Some(-25.0),
    };
    let far_up = Pose {
        near_arm: fk(-30.0, 70.0),
        far_arm: fk(-140.0, -70.0),
        near_leg: ik(0.0, F + 0.04, 1.0),
        far_leg: fk(12.0, -78.0),
        near_foot: Some(-25.0),
        far_foot: None,
        ..near_up
    };
    Motion {
        keys: vec![key(near_up, 0.04, 0.24), key(far_up, 0.04, 0.24)],
        view: View::Side,
        hero: 0,
    }
}

fn lunges() -> Motion {
    let base = Pose {
        near_arm: fk(-100.0, -80.0),
        far_arm: fk(-80.0, -70.0),
        ..stand(0.0)
    };
    let near_forward = Pose {
        hip: V2::new(-0.02, 0.5),
        torso: 90.0,
        head: 0.0,
        near_arm: fk(-110.0, -85.0),
        far_arm: fk(-75.0, -65.0),
        near_leg: ik(0.38, F, 1.0),
        far_leg: ik(-0.42, 0.15, 1.0),
        near_foot: Some(0.0),
        far_foot: Some(-60.0),
    };
    let far_forward = Pose {
        near_arm: fk(-75.0, -65.0),
        far_arm: fk(-110.0, -85.0),
        near_leg: ik(-0.42, 0.15, 1.0),
        far_leg: ik(0.38, F, 1.0),
        near_foot: Some(-60.0),
        far_foot: Some(0.0),
        ..near_forward
    };
    Motion {
        keys: vec![
            key(base, 0.15, 0.6),
            key(near_forward, 0.2, 0.6),
            key(base, 0.15, 0.6),
            key(far_forward, 0.2, 0.6),
        ],
        view: View::Side,
        hero: 1,
    }
}

fn push_up_rotation() -> Motion {
    let top = push_up_top();
    let rotate = Pose {
        hip: V2::new(0.0, 0.48),
        torso: 22.0,
        head: 20.0,
        near_arm: fk(88.0, 90.0),
        ..top
    };
    Motion {
        keys: vec![
            key(top, 0.1, 0.55),
            key(push_up_bottom(), 0.05, 0.55),
            key(top, 0.05, 0.5),
            key(rotate, 0.45, 0.5),
        ],
        view: View::Side,
        hero: 3,
    }
}

fn side_plank() -> Motion {
    let hold = Pose {
        hip: V2::new(-0.10, 0.24),
        torso: 12.0,
        head: 6.0,
        near_arm: fk(88.0, 90.0),
        far_arm: fk(-90.0, 0.0),
        near_leg: ik(-0.92, 0.07, 1.0),
        far_leg: ik(-0.94, F, 1.0),
        near_foot: Some(10.0),
        far_foot: Some(5.0),
    };
    let lift = Pose {
        hip: V2::new(-0.10, 0.26),
        torso: 11.0,
        near_arm: fk(92.0, 94.0),
        ..hold
    };
    Motion {
        keys: vec![key(hold, 0.8, 1.2), key(lift, 0.8, 1.2)],
        view: View::Front,
        hero: 0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::exercises::EXERCISES;

    /// Lowest drawn point of a skeleton (limb edges, not joint centres).
    fn lowest(s: &Skeleton) -> f64 {
        s.points()
            .iter()
            .map(|p| p.y - LIMB_RADIUS)
            .fold(f64::INFINITY, f64::min)
    }

    #[test]
    fn every_exercise_has_a_looping_motion() {
        for ex in &EXERCISES {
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
        for ex in &EXERCISES {
            let m = motion(ex.id);
            for s in m.samples(48) {
                let low = lowest(&s);
                assert!(low > -0.035, "{} dips {low:.3} below the floor", ex.name);
            }
        }
    }

    #[test]
    fn front_view_arms_stay_on_their_own_side() {
        // Seen from the front, the figure's right arm (near, screen right) and left arm (far)
        // never swing across the body. The jumping jack's left arm once did, because its
        // angles were written the long way round the circle (-102 to 190 degrees).
        for ex in &EXERCISES {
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
    fn planted_hands_stay_put_through_a_push_up() {
        let m = motion(ExerciseId::PushUps);
        for s in m.samples(30) {
            assert!((s.near.hand.x - 0.45).abs() < 1e-9);
            assert!((s.near.hand.y - F).abs() < 1e-9);
        }
    }

    #[test]
    fn floor_exercises_touch_the_floor() {
        for id in [ExerciseId::PushUps, ExerciseId::Plank, ExerciseId::Crunches] {
            let s = motion(id).hero_skeleton();
            assert!(lowest(&s).abs() < 0.03, "{id:?} floats: {:.3}", lowest(&s));
        }
    }
}
