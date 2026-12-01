//! The 2D figure's skeleton: bone lengths, a [`Pose`] (what an animator authors), and the
//! solved [`Skeleton`] (joint positions the renderer draws).
//!
//! World space is metres-ish, Y up, floor at `y = 0`; in side view the figure faces +x. A pose
//! places the hip, tilts the torso and head, and gives each limb either forward-kinematic
//! angles ([`Limb::Fk`], for swinging limbs) or an inverse-kinematic target ([`Limb::Ik`], for
//! planted hands and feet), so a push-up's hands stay exactly on the floor while the body moves.
//! Angles are absolute directions in degrees, counter-clockwise from +x (so -90 points down).
//!
//! [`Pose::lerp`] blends two poses so the in-betweens keep planted ends planted: IK targets
//! blend as points and are re-solved; FK angles blend as angles. A future 3D rig can replace
//! this module behind `figure::motions`, which only hands out poses per exercise.

/// Hip to the base of the neck.
pub const TORSO: f64 = 0.50;
/// Hip to the shoulder joint (arms hang from here).
pub const SHOULDER: f64 = 0.45;
/// Base of the neck to the centre of the head.
pub const NECK_TO_HEAD: f64 = 0.17;
pub const HEAD_RADIUS: f64 = 0.12;
pub const UPPER_ARM: f64 = 0.29;
pub const FOREARM: f64 = 0.27;
pub const THIGH: f64 = 0.42;
pub const SHIN: f64 = 0.42;
pub const FOOT: f64 = 0.13;
/// Half the drawn thickness of a limb: a planted hand or foot sits this far above its surface.
pub const LIMB_RADIUS: f64 = 0.045;
/// Half the drawn thickness of the torso.
pub const TORSO_RADIUS: f64 = 0.08;

/// A 2D point or vector.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct V2 {
    pub x: f64,
    pub y: f64,
}

impl V2 {
    pub const fn new(x: f64, y: f64) -> Self {
        Self { x, y }
    }
    /// Unit vector pointing `deg` degrees counter-clockwise from +x.
    pub fn dir(deg: f64) -> Self {
        let r = deg.to_radians();
        Self::new(r.cos(), r.sin())
    }
    pub fn plus(self, o: V2) -> V2 {
        V2::new(self.x + o.x, self.y + o.y)
    }
    pub fn minus(self, o: V2) -> V2 {
        V2::new(self.x - o.x, self.y - o.y)
    }
    pub fn scale(self, s: f64) -> V2 {
        V2::new(self.x * s, self.y * s)
    }
    pub fn len(self) -> f64 {
        self.x.hypot(self.y)
    }
    /// Direction in degrees.
    pub fn angle(self) -> f64 {
        self.y.atan2(self.x).to_degrees()
    }
    pub fn lerp(self, o: V2, t: f64) -> V2 {
        V2::new(self.x + (o.x - self.x) * t, self.y + (o.y - self.y) * t)
    }
}

fn lerp(a: f64, b: f64, t: f64) -> f64 {
    a + (b - a) * t
}

/// How one arm or leg is posed.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Limb {
    /// Absolute directions of the upper and lower bone.
    Fk { upper: f64, lower: f64 },
    /// Reach for the world point (`x`, `y`) (the hand, or the ankle); `bend` +1 puts the
    /// elbow / knee counter-clockwise of the line to the target, -1 clockwise. (Facing +x, a
    /// knee bends forward with +1 and an elbow backward with -1.)
    Ik { x: f64, y: f64, bend: f64 },
}

/// A pose as authored. See the module docs.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pose {
    pub hip: V2,
    /// Direction from hip to neck.
    pub torso: f64,
    /// Head tilt relative to the torso.
    pub head: f64,
    pub near_arm: Limb,
    pub far_arm: Limb,
    pub near_leg: Limb,
    pub far_leg: Limb,
    /// Direction from ankle to toe; `None` keeps the foot square to the shin.
    pub near_foot: Option<f64>,
    pub far_foot: Option<f64>,
}

/// Solved joints of one arm and one leg.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Side {
    pub elbow: V2,
    pub hand: V2,
    pub knee: V2,
    pub ankle: V2,
    pub toe: V2,
    /// Ankle-to-toe direction, degrees.
    pub foot_angle: f64,
}

/// Joint positions, ready to draw.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Skeleton {
    pub hip: V2,
    pub shoulder: V2,
    pub neck: V2,
    pub head: V2,
    /// Direction from the neck to the head centre (the head's "up").
    pub head_angle: f64,
    pub near: Side,
    pub far: Side,
}

impl Skeleton {
    /// Every joint, for bounds.
    pub fn points(&self) -> [V2; 14] {
        [
            self.hip,
            self.shoulder,
            self.neck,
            self.head,
            self.near.elbow,
            self.near.hand,
            self.near.knee,
            self.near.ankle,
            self.near.toe,
            self.far.elbow,
            self.far.hand,
            self.far.knee,
            self.far.ankle,
            self.far.toe,
        ]
    }

    /// The skeleton reflected about the vertical line `x = axis`.
    pub fn mirrored(&self, axis: f64) -> Skeleton {
        let m = |p: V2| V2::new(2.0 * axis - p.x, p.y);
        let ma = |a: f64| 180.0 - a;
        let side = |s: &Side| Side {
            elbow: m(s.elbow),
            hand: m(s.hand),
            knee: m(s.knee),
            ankle: m(s.ankle),
            toe: m(s.toe),
            foot_angle: ma(s.foot_angle),
        };
        Skeleton {
            hip: m(self.hip),
            shoulder: m(self.shoulder),
            neck: m(self.neck),
            head: m(self.head),
            head_angle: ma(self.head_angle),
            near: side(&self.near),
            far: side(&self.far),
        }
    }
}

/// Two-bone chain from `root`: returns (middle joint, end, upper direction, lower direction).
fn solve_limb(root: V2, limb: Limb, l1: f64, l2: f64) -> (V2, V2, f64, f64) {
    match limb {
        Limb::Fk { upper, lower } => {
            let mid = root.plus(V2::dir(upper).scale(l1));
            let end = mid.plus(V2::dir(lower).scale(l2));
            (mid, end, upper, lower)
        }
        Limb::Ik { x, y, bend } => {
            let target = V2::new(x, y);
            let to = target.minus(root);
            let reach = (l1 + l2) * 0.9999;
            let shortest = (l1 - l2).abs() + 1e-6;
            let d = to.len().clamp(shortest, reach);
            let base = to.angle();
            let cos_a = ((l1 * l1 + d * d - l2 * l2) / (2.0 * l1 * d)).clamp(-1.0, 1.0);
            let upper = base + bend.signum() * cos_a.acos().to_degrees();
            let mid = root.plus(V2::dir(upper).scale(l1));
            let end = root.plus(V2::dir(base).scale(d));
            let lower = end.minus(mid).angle();
            (mid, end, upper, lower)
        }
    }
}

impl Pose {
    /// The joints this pose puts the figure in.
    pub fn solve(&self) -> Skeleton {
        let up = V2::dir(self.torso);
        let shoulder = self.hip.plus(up.scale(SHOULDER));
        let neck = self.hip.plus(up.scale(TORSO));
        let head_angle = self.torso + self.head;
        let head = neck.plus(V2::dir(head_angle).scale(NECK_TO_HEAD));
        let side = |arm: Limb, leg: Limb, foot: Option<f64>| {
            let (elbow, hand, _, _) = solve_limb(shoulder, arm, UPPER_ARM, FOREARM);
            let (knee, ankle, _, shin) = solve_limb(self.hip, leg, THIGH, SHIN);
            let foot_angle = foot.unwrap_or(shin + 90.0);
            let toe = ankle.plus(V2::dir(foot_angle).scale(FOOT));
            Side {
                elbow,
                hand,
                knee,
                ankle,
                toe,
                foot_angle,
            }
        };
        Skeleton {
            hip: self.hip,
            shoulder,
            neck,
            head,
            head_angle,
            near: side(self.near_arm, self.near_leg, self.near_foot),
            far: side(self.far_arm, self.far_leg, self.far_foot),
        }
    }

    /// The pose `t` (0..1) of the way from `self` to `other`, solved.
    pub fn blend(&self, other: &Pose, t: f64) -> Skeleton {
        if t <= 0.0 {
            return self.solve();
        }
        if t >= 1.0 {
            return other.solve();
        }
        let (sa, sb) = (self.solve(), other.solve());
        let hip = self.hip.lerp(other.hip, t);
        let torso = lerp(self.torso, other.torso, t);
        let limb = |a: Limb, b: Limb, end_a: V2, end_b: V2| match (a, b) {
            (
                Limb::Fk {
                    upper: u1,
                    lower: l1,
                },
                Limb::Fk {
                    upper: u2,
                    lower: l2,
                },
            ) => Limb::Fk {
                upper: lerp(u1, u2, t),
                lower: lerp(l1, l2, t),
            },
            _ => {
                let bend = match (a, b) {
                    (Limb::Ik { bend, .. }, _) if t < 0.5 => bend,
                    (_, Limb::Ik { bend, .. }) => bend,
                    (Limb::Ik { bend, .. }, _) => bend,
                    _ => 1.0,
                };
                let p = end_a.lerp(end_b, t);
                Limb::Ik {
                    x: p.x,
                    y: p.y,
                    bend,
                }
            }
        };
        let pose = Pose {
            hip,
            torso,
            head: lerp(self.head, other.head, t),
            near_arm: limb(self.near_arm, other.near_arm, sa.near.hand, sb.near.hand),
            far_arm: limb(self.far_arm, other.far_arm, sa.far.hand, sb.far.hand),
            near_leg: limb(self.near_leg, other.near_leg, sa.near.ankle, sb.near.ankle),
            far_leg: limb(self.far_leg, other.far_leg, sa.far.ankle, sb.far.ankle),
            near_foot: Some(lerp(sa.near.foot_angle, sb.near.foot_angle, t)),
            far_foot: Some(lerp(sa.far.foot_angle, sb.far.foot_angle, t)),
        };
        pose.solve()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn standing() -> Pose {
        Pose {
            hip: V2::new(0.0, 0.88),
            torso: 90.0,
            head: 0.0,
            near_arm: Limb::Fk {
                upper: -90.0,
                lower: -90.0,
            },
            far_arm: Limb::Fk {
                upper: -90.0,
                lower: -90.0,
            },
            near_leg: Limb::Ik {
                x: 0.0,
                y: LIMB_RADIUS,
                bend: 1.0,
            },
            far_leg: Limb::Fk {
                upper: -90.0,
                lower: -90.0,
            },
            near_foot: Some(0.0),
            far_foot: None,
        }
    }

    fn close(a: V2, b: V2) -> bool {
        a.minus(b).len() < 1e-9
    }

    #[test]
    fn ik_reaches_its_target_and_keeps_bone_lengths() {
        let s = standing().solve();
        assert!(close(s.near.ankle, V2::new(0.0, LIMB_RADIUS)));
        assert!((s.near.knee.minus(s.hip).len() - THIGH).abs() < 1e-9);
        assert!((s.near.ankle.minus(s.near.knee).len() - SHIN).abs() < 1e-9);
        // Facing +x, bend +1 puts the knee forward.
        assert!(s.near.knee.x > 0.0);
        assert!((s.far.toe.minus(s.far.ankle).angle() - 0.0).abs() < 1e-9);
    }

    #[test]
    fn unreachable_targets_straighten_the_limb() {
        let mut p = standing();
        p.near_leg = Limb::Ik {
            x: 0.0,
            y: -5.0,
            bend: 1.0,
        };
        let s = p.solve();
        assert!((s.near.ankle.minus(s.hip).len() - (THIGH + SHIN)).abs() < 1e-3);
    }

    #[test]
    fn blending_keeps_planted_ends_planted() {
        let a = standing();
        let mut b = standing();
        b.hip = V2::new(-0.2, 0.5);
        b.torso = 60.0;
        for i in 0..=10 {
            let s = a.blend(&b, f64::from(i) / 10.0);
            assert!(close(s.near.ankle, V2::new(0.0, LIMB_RADIUS)), "step {i}");
        }
    }

    #[test]
    fn mirroring_flips_x_only() {
        let s = standing().solve();
        let m = s.mirrored(1.0);
        assert!((m.hip.x - 2.0).abs() < 1e-9);
        assert_eq!(m.hip.y, s.hip.y);
        assert!((m.near.foot_angle - 180.0).abs() < 1e-9);
    }
}
