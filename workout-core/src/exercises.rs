//! The twelve exercises of the standard 7-minute circuit (Klika & Jordan, "High-intensity
//! circuit training using body weight", ACSM's Health & Fitness Journal, 2013), in their
//! published order: total body, lower body and upper body alternate so one muscle group rests
//! while the next works.
//!
//! Each exercise carries what the voice says, a one-line form cue shown on screen, which prop
//! the illustration draws (`figure::props`), and whether the voice calls a side switch at the
//! halfway mark. The figure's keyframes live in `figure::poses`, keyed by [`ExerciseId`].

/// Which exercise, in circuit order.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ExerciseId {
    JumpingJacks,
    WallSit,
    PushUps,
    Crunches,
    StepUps,
    Squats,
    TricepsDips,
    Plank,
    HighKnees,
    Lunges,
    PushUpRotation,
    SidePlank,
}

/// The equipment an exercise uses: a wall, a chair, or nothing but the floor.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Prop {
    None,
    Wall,
    Chair,
}

/// One exercise of the circuit.
#[derive(Clone, Copy, Debug)]
pub struct Exercise {
    pub id: ExerciseId,
    /// Display name.
    pub name: &'static str,
    /// What the voice calls it (spelled for speech synthesis).
    pub spoken: &'static str,
    /// One line of form advice.
    pub cue: &'static str,
    /// Which body part leads (shown as a tag).
    pub focus: &'static str,
    pub prop: Prop,
    /// The voice says this at the halfway mark instead of "Halfway there" (switch sides).
    pub halfway_call: Option<&'static str>,
}

/// The circuit, in order.
pub const EXERCISES: [Exercise; 12] = [
    Exercise {
        id: ExerciseId::JumpingJacks,
        name: "Jumping Jacks",
        spoken: "Jumping jacks",
        cue: "Jump your feet wide as your arms swing overhead.",
        focus: "Total body",
        prop: Prop::None,
        halfway_call: None,
    },
    Exercise {
        id: ExerciseId::WallSit,
        name: "Wall Sit",
        spoken: "Wall sit",
        cue: "Back flat on the wall, knees bent to ninety degrees.",
        focus: "Lower body",
        prop: Prop::Wall,
        halfway_call: None,
    },
    Exercise {
        id: ExerciseId::PushUps,
        name: "Push-ups",
        spoken: "Push ups",
        cue: "Keep your body in one straight line, chest to the floor.",
        focus: "Upper body",
        prop: Prop::None,
        halfway_call: None,
    },
    Exercise {
        id: ExerciseId::Crunches,
        name: "Abdominal Crunches",
        spoken: "Abdominal crunches",
        cue: "Knees bent, lift your shoulders off the floor.",
        focus: "Core",
        prop: Prop::None,
        halfway_call: None,
    },
    Exercise {
        id: ExerciseId::StepUps,
        name: "Step-ups onto Chair",
        spoken: "Step ups onto a chair",
        cue: "Step up and stand tall on the chair, then step down. Alternate legs.",
        focus: "Total body",
        prop: Prop::Chair,
        halfway_call: None,
    },
    Exercise {
        id: ExerciseId::Squats,
        name: "Squats",
        spoken: "Squats",
        cue: "Hips back, chest up, thighs parallel to the floor.",
        focus: "Lower body",
        prop: Prop::None,
        halfway_call: None,
    },
    Exercise {
        id: ExerciseId::TricepsDips,
        name: "Triceps Dips on Chair",
        spoken: "Triceps dips on a chair",
        cue: "Elbows straight back, lower until they bend to ninety degrees.",
        focus: "Upper body",
        prop: Prop::Chair,
        halfway_call: None,
    },
    Exercise {
        id: ExerciseId::Plank,
        name: "Plank",
        spoken: "Plank",
        cue: "Forearms down, body straight, squeeze your core.",
        focus: "Core",
        prop: Prop::None,
        halfway_call: None,
    },
    Exercise {
        id: ExerciseId::HighKnees,
        name: "High Knees Running in Place",
        spoken: "High knees, running in place",
        cue: "Drive your knees to hip height and pump your arms.",
        focus: "Total body",
        prop: Prop::None,
        halfway_call: None,
    },
    Exercise {
        id: ExerciseId::Lunges,
        name: "Lunges",
        spoken: "Lunges",
        cue: "Alternate legs; lower your back knee toward the floor.",
        focus: "Lower body",
        prop: Prop::None,
        halfway_call: None,
    },
    Exercise {
        id: ExerciseId::PushUpRotation,
        name: "Push-up and Rotation",
        spoken: "Push up and rotation",
        cue: "Push up, then rotate into a side plank. Alternate sides.",
        focus: "Upper body",
        prop: Prop::None,
        halfway_call: None,
    },
    Exercise {
        id: ExerciseId::SidePlank,
        name: "Side Plank",
        spoken: "Side plank",
        cue: "Hips high, body straight from head to heels.",
        focus: "Core",
        prop: Prop::None,
        halfway_call: Some("Switch sides"),
    },
];

/// The exercise at circuit position `index` (wrapping, so any index is safe).
pub fn exercise(index: usize) -> &'static Exercise {
    &EXERCISES[index % EXERCISES.len()]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_circuit_has_twelve_distinct_exercises_in_order() {
        assert_eq!(EXERCISES.len(), 12);
        assert_eq!(EXERCISES[0].id, ExerciseId::JumpingJacks);
        assert_eq!(EXERCISES[11].id, ExerciseId::SidePlank);
        for (i, a) in EXERCISES.iter().enumerate() {
            for b in &EXERCISES[i + 1..] {
                assert_ne!(a.id, b.id);
                assert_ne!(a.name, b.name);
            }
        }
    }

    #[test]
    fn only_the_side_plank_calls_a_side_switch() {
        assert_eq!(exercise(11).halfway_call, Some("Switch sides"));
        // Step-ups alternate legs every rep, so they get a plain "Halfway there".
        for ex in &EXERCISES[..11] {
            assert_eq!(ex.halfway_call, None, "{}", ex.name);
        }
        assert_eq!(exercise(12).id, ExerciseId::JumpingJacks);
    }
}
