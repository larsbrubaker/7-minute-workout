//! Keyframes for the library exercises beyond the classic circuit: dumbbell work (curls,
//! shoulder press, lateral raises), plié and jump squats, burpees, mountain climbers, butt kicks,
//! calf raises and the floor core moves. See `motions.rs` for the framework and the helpers.
//!
//! Lying poses keep the hip at about `y = 0.08` (the classic crunch's height) so the body
//! rests on the mat; front-view arms mirror with [`mirror_fk`] so both sides sweep together.

use super::classic::push_up_top;
use super::motions::{fk, ik, key, mirror_fk, stand, Motion, View, F};
use super::skeleton::{Pose, V2};

/// Standing in the front view, feet `half` either side of the middle.
fn stand_front(hip_y: f64, half: f64) -> Pose {
    Pose {
        hip: V2::new(0.0, hip_y),
        torso: 90.0,
        head: 0.0,
        near_arm: fk(-80.0, -82.0),
        far_arm: mirror_fk(-80.0, -82.0),
        near_leg: ik(half, F, 1.0),
        far_leg: ik(-half, F, -1.0),
        near_foot: Some(-10.0),
        far_foot: Some(190.0),
    }
}

/// On the back, head to the left, knees bent and feet flat, arms along the floor.
fn lying_knees_up() -> Pose {
    Pose {
        hip: V2::new(0.0, 0.08),
        torso: 180.0,
        head: 0.0,
        near_arm: fk(-8.0, 0.0),
        far_arm: fk(-4.0, 2.0),
        near_leg: ik(0.42, F, 1.0),
        far_leg: ik(0.38, F, 1.0),
        near_foot: Some(0.0),
        far_foot: Some(0.0),
    }
}

pub(super) fn bicep_curls() -> Motion {
    let down = Pose {
        near_arm: fk(-92.0, -88.0),
        far_arm: fk(-88.0, -86.0),
        ..stand(0.0)
    };
    // Upper arms stay at the sides; the forearms swing forward and up.
    let up = Pose {
        near_arm: fk(-92.0, 75.0),
        far_arm: fk(-88.0, 80.0),
        ..down
    };
    Motion {
        keys: vec![key(down, 0.2, 0.7), key(up, 0.15, 0.9)],
        view: View::Side,
        hero: 1,
    }
}

pub(super) fn plie_squats() -> Motion {
    // Hands on hips: IK targets beside the hip, so they ride down with it.
    let up_hip = 0.79;
    let down_hip = 0.52;
    let at = |hip_y: f64| Pose {
        hip: V2::new(0.0, hip_y),
        torso: 90.0,
        head: 0.0,
        // Drawn out by the front view's shoulder width (render.rs), so the hands land on
        // the hips about 0.14 either side of the middle.
        near_arm: ik(0.035, hip_y + 0.08, 1.0),
        far_arm: ik(-0.035, hip_y + 0.08, -1.0),
        near_leg: ik(0.36, F, 1.0),
        far_leg: ik(-0.36, F, -1.0),
        // Toes turned out (seen from the front, a foot turned out just looks shorter).
        near_foot: Some(-12.0),
        far_foot: Some(192.0),
    };
    Motion {
        keys: vec![key(at(up_hip), 0.2, 0.8), key(at(down_hip), 0.2, 0.8)],
        view: View::Front,
        hero: 1,
    }
}

pub(super) fn burpees() -> Motion {
    let standing = stand(0.0);
    let plank = push_up_top();
    // Squat with the hands planted where the plank's will be.
    let crouch = Pose {
        hip: V2::new(-0.02, 0.38),
        torso: 25.0,
        head: 30.0,
        near_arm: plank.near_arm,
        far_arm: plank.far_arm,
        near_leg: ik(0.02, F, 1.0),
        far_leg: ik(-0.02, F, 1.0),
        near_foot: Some(0.0),
        far_foot: Some(0.0),
    };
    // Mid-kick: hips up and feet off the floor, so the knees clear it on the way back and in.
    let kick = Pose {
        hip: V2::new(0.0, 0.46),
        torso: 15.0,
        head: 25.0,
        near_leg: ik(-0.42, 0.3, 1.0),
        far_leg: ik(-0.45, 0.28, 1.0),
        near_foot: Some(-40.0),
        far_foot: Some(-40.0),
        ..crouch
    };
    // Standing up out of the crouch, arms swinging forward (so the hands come up in front of
    // the body, not through it, on the way to the jump).
    let rise = Pose {
        hip: V2::new(0.0, 0.72),
        torso: 82.0,
        head: 0.0,
        near_arm: fk(-35.0, -25.0),
        far_arm: fk(-30.0, -20.0),
        near_leg: ik(0.03, F, 1.0),
        far_leg: ik(-0.03, F, 1.0),
        near_foot: Some(0.0),
        far_foot: Some(0.0),
    };
    let jump = Pose {
        hip: V2::new(0.0, 1.0),
        torso: 90.0,
        head: 0.0,
        // Reaching up and a little forward, so the arms clear the head side on.
        near_arm: fk(70.0, 76.0),
        far_arm: fk(74.0, 80.0),
        near_leg: fk(-88.0, -92.0),
        far_leg: fk(-93.0, -95.0),
        near_foot: Some(-50.0),
        far_foot: Some(-55.0),
    };
    Motion {
        keys: vec![
            key(standing, 0.1, 0.3),
            key(crouch, 0.05, 0.12),
            key(kick, 0.0, 0.13),
            key(plank, 0.15, 0.13),
            key(kick, 0.0, 0.14),
            key(crouch, 0.05, 0.15),
            key(rise, 0.0, 0.15),
            key(jump, 0.05, 0.3),
        ],
        view: View::Side,
        // The jump: the plank alone would read as a push-up.
        hero: 7,
    }
}

pub(super) fn mountain_climbers() -> Motion {
    let plank = push_up_top();
    let knee_in = ik(-0.2, 0.16, 1.0);
    let near_in = Pose {
        hip: V2::new(0.02, 0.47),
        torso: 22.0,
        near_leg: knee_in,
        near_foot: Some(-60.0),
        ..plank
    };
    let far_in = Pose {
        hip: V2::new(0.02, 0.47),
        torso: 22.0,
        far_leg: knee_in,
        far_foot: Some(-60.0),
        ..plank
    };
    Motion {
        keys: vec![key(near_in, 0.03, 0.22), key(far_in, 0.03, 0.22)],
        view: View::Side,
        hero: 0,
    }
}

pub(super) fn butt_kicks() -> Motion {
    // Thigh just behind vertical, shin folded up so the heel meets the seat.
    let kick = fk(-100.0, 105.0);
    let planted = ik(0.0, F + 0.04, 1.0);
    let near_up = Pose {
        hip: V2::new(0.0, 0.9),
        torso: 88.0,
        head: 0.0,
        near_arm: fk(-30.0, 70.0),
        far_arm: fk(-140.0, -70.0),
        near_leg: kick,
        far_leg: planted,
        near_foot: None,
        far_foot: Some(-25.0),
    };
    let far_up = Pose {
        near_arm: fk(-140.0, -70.0),
        far_arm: fk(-30.0, 70.0),
        near_leg: planted,
        far_leg: kick,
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

pub(super) fn glute_bridge() -> Motion {
    let down = Pose {
        near_leg: ik(0.40, F, 1.0),
        far_leg: ik(0.37, F, 1.0),
        ..lying_knees_up()
    };
    // Shoulders stay on the mat; the hips rise until the body is one line to the knees.
    let up = Pose {
        hip: V2::new(0.0, 0.32),
        torso: 207.4,
        head: -27.4,
        near_arm: fk(-8.0, 0.0),
        far_arm: fk(-6.0, 0.0),
        ..down
    };
    Motion {
        keys: vec![key(down, 0.2, 0.7), key(up, 0.4, 0.7)],
        view: View::Side,
        hero: 1,
    }
}

pub(super) fn calf_raises() -> Motion {
    let down = Pose {
        near_arm: fk(-92.0, -88.0),
        far_arm: fk(-88.0, -86.0),
        ..stand(0.0)
    };
    // The toes stay where they were; the heels rise, rolling each foot up 40°.
    let lift = 0.13 * 40f64.to_radians().sin();
    let back = 0.13 * (1.0 - 40f64.to_radians().cos());
    let up = Pose {
        hip: V2::new(back, 0.875 + lift),
        near_leg: ik(0.03 + back, F + lift, 1.0),
        far_leg: ik(-0.03 + back, F + lift, 1.0),
        near_foot: Some(-40.0),
        far_foot: Some(-40.0),
        ..down
    };
    Motion {
        keys: vec![key(down, 0.2, 0.6), key(up, 0.35, 0.6)],
        view: View::Side,
        hero: 1,
    }
}

pub(super) fn bicycle_crunches() -> Motion {
    let tucked = fk(110.0, 10.0);
    let long = fk(18.0, 16.0);
    let near_in = Pose {
        hip: V2::new(0.0, 0.06),
        torso: 150.0,
        head: -22.0,
        // Hands behind the head, elbows up.
        near_arm: ik(-0.62, 0.45, -1.0),
        far_arm: ik(-0.64, 0.44, -1.0),
        near_leg: tucked,
        far_leg: long,
        near_foot: Some(5.0),
        far_foot: Some(14.0),
    };
    let far_in = Pose {
        torso: 148.0,
        near_leg: long,
        far_leg: tucked,
        near_foot: Some(14.0),
        far_foot: Some(5.0),
        ..near_in
    };
    Motion {
        keys: vec![key(near_in, 0.05, 0.35), key(far_in, 0.05, 0.35)],
        view: View::Side,
        hero: 0,
    }
}

pub(super) fn superman() -> Motion {
    // Face down, head to the right, arms reaching past it.
    let down = Pose {
        hip: V2::new(0.0, 0.06),
        torso: 0.0,
        head: 10.0,
        near_arm: fk(-3.0, 0.0),
        far_arm: fk(-2.0, 1.0),
        near_leg: fk(181.0, 180.0),
        far_leg: fk(180.0, 179.0),
        near_foot: Some(190.0),
        far_foot: Some(188.0),
    };
    let up = Pose {
        torso: 12.0,
        head: 14.0,
        near_arm: fk(15.0, 18.0),
        far_arm: fk(17.0, 20.0),
        near_leg: fk(170.0, 168.0),
        far_leg: fk(169.0, 167.0),
        near_foot: Some(175.0),
        far_foot: Some(173.0),
        ..down
    };
    Motion {
        keys: vec![key(down, 0.2, 0.6), key(up, 0.5, 0.6)],
        view: View::Side,
        hero: 1,
    }
}

pub(super) fn leg_raises() -> Motion {
    let down = Pose {
        near_leg: fk(4.0, 3.0),
        far_leg: fk(5.0, 4.0),
        near_foot: Some(10.0),
        far_foot: Some(10.0),
        ..lying_knees_up()
    };
    let up = Pose {
        near_leg: fk(88.0, 88.0),
        far_leg: fk(90.0, 90.0),
        near_foot: Some(60.0),
        far_foot: Some(60.0),
        ..down
    };
    Motion {
        keys: vec![key(down, 0.15, 0.8), key(up, 0.2, 0.8)],
        view: View::Side,
        hero: 1,
    }
}

pub(super) fn jump_squats() -> Motion {
    let standing = stand(0.0);
    let down = Pose {
        hip: V2::new(-0.24, 0.48),
        torso: 58.0,
        head: 18.0,
        // Arms swing back as the hips sink…
        near_arm: fk(-130.0, -120.0),
        far_arm: fk(-125.0, -115.0),
        ..standing
    };
    // …then forward and up into the jump.
    let jump = Pose {
        hip: V2::new(0.0, 1.0),
        torso: 90.0,
        head: 0.0,
        near_arm: fk(60.0, 70.0),
        far_arm: fk(65.0, 75.0),
        near_leg: fk(-88.0, -92.0),
        far_leg: fk(-92.0, -95.0),
        near_foot: Some(-50.0),
        far_foot: Some(-55.0),
    };
    Motion {
        keys: vec![
            key(standing, 0.05, 0.35),
            key(down, 0.1, 0.25),
            key(jump, 0.05, 0.3),
        ],
        view: View::Side,
        hero: 2,
    }
}

pub(super) fn shoulder_press() -> Motion {
    let base = stand_front(0.86, 0.12);
    // Weights at the shoulders: upper arms out, forearms upright.
    let down = Pose {
        near_arm: fk(-15.0, 85.0),
        far_arm: mirror_fk(-15.0, 85.0),
        ..base
    };
    let up = Pose {
        near_arm: fk(70.0, 80.0),
        far_arm: mirror_fk(70.0, 80.0),
        ..base
    };
    Motion {
        keys: vec![key(down, 0.2, 0.8), key(up, 0.2, 0.8)],
        view: View::Front,
        hero: 1,
    }
}

pub(super) fn lateral_raises() -> Motion {
    let down = stand_front(0.86, 0.12);
    let up = Pose {
        near_arm: fk(-2.0, 4.0),
        far_arm: mirror_fk(-2.0, 4.0),
        ..down
    };
    Motion {
        keys: vec![key(down, 0.2, 0.8), key(up, 0.25, 0.8)],
        view: View::Front,
        hero: 1,
    }
}

pub(super) fn flutter_kicks() -> Motion {
    let a = Pose {
        head: -10.0,
        near_leg: fk(16.0, 14.0),
        far_leg: fk(5.0, 4.0),
        near_foot: Some(20.0),
        far_foot: Some(10.0),
        ..lying_knees_up()
    };
    let b = Pose {
        near_leg: fk(5.0, 4.0),
        far_leg: fk(16.0, 14.0),
        near_foot: Some(10.0),
        far_foot: Some(20.0),
        ..a
    };
    Motion {
        keys: vec![key(a, 0.0, 0.2), key(b, 0.0, 0.2)],
        view: View::Side,
        hero: 0,
    }
}
