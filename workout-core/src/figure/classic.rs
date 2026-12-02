//! Keyframes for the twelve exercises of the classic circuit. See `motions.rs` for the
//! framework (keys, blending, the helpers used here) and `extras.rs` for the rest of the
//! library.

use super::motions::{
    fk, ik, key, mirror_fk, stand, Motion, View, DIP_CHAIR, F, SEAT_Y, STEP_CHAIR, WALL_X,
};
use super::skeleton::{Pose, V2};

pub(super) fn jumping_jacks() -> Motion {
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

pub(super) fn wall_sit() -> Motion {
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
pub(super) fn push_up_top() -> Pose {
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
pub(super) fn push_up_bottom() -> Pose {
    Pose {
        hip: V2::new(0.03, 0.255),
        torso: 5.8,
        head: -2.0,
        ..push_up_top()
    }
}

pub(super) fn push_ups() -> Motion {
    Motion {
        keys: vec![
            key(push_up_top(), 0.2, 0.7),
            key(push_up_bottom(), 0.1, 0.6),
        ],
        view: View::Side,
        hero: 0,
    }
}

pub(super) fn crunches() -> Motion {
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

pub(super) fn step_ups() -> Motion {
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

pub(super) fn squats() -> Motion {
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

pub(super) fn triceps_dips() -> Motion {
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

pub(super) fn plank() -> Motion {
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

pub(super) fn high_knees() -> Motion {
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

pub(super) fn lunges() -> Motion {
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

pub(super) fn push_up_rotation() -> Motion {
    let top = push_up_top();
    // The same top, with the planted arm given as joint angles instead of a hand target: from
    // here the arm swings up to the rotation as an arc. (Blending the hand target straight from
    // the floor to overhead drags it past the shoulder, folding the arm and snapping it back.)
    let solved = top.solve();
    let upper = solved.near.elbow.minus(solved.shoulder).angle();
    let lower = solved.near.hand.minus(solved.near.elbow).angle();
    let top_swing = Pose {
        near_arm: fk(upper, lower),
        ..top
    };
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
            // Identical pictures: the hand stays planted while the arm changes how it is posed.
            key(top, 0.05, 0.0),
            key(top_swing, 0.0, 0.5),
            key(rotate, 0.45, 0.5),
            key(top_swing, 0.0, 0.0),
        ],
        view: View::Side,
        hero: 4,
    }
}

pub(super) fn side_plank() -> Motion {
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
