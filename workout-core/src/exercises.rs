//! Every exercise the app knows: the twelve of the standard 7-minute circuit (Klika & Jordan,
//! "High-intensity circuit training using body weight", ACSM's Health & Fitness Journal, 2013)
//! and a library of other common body-weight and dumbbell moves a routine can swap in.
//!
//! [`CLASSIC`] is the published circuit in its order (total body, lower body and upper body
//! alternate so one muscle group rests while the next works). It is the default routine
//! (`Settings::routine`), which the user can change on the Settings screen.
//!
//! Each exercise carries a stable `key` (saved routines and voice-pack folders use it, so it
//! never changes once shipped), what the voice says, a one-line form cue shown on screen, the
//! prop its illustration draws (`figure::render`), and whether the voice calls a side switch at
//! the halfway mark. The figure's keyframes live in `figure::motions`, keyed by [`ExerciseId`].

use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// Which exercise. The order matches [`LIBRARY`].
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
    BicepCurls,
    PlieSquats,
    Burpees,
    MountainClimbers,
    ButtKicks,
    GluteBridge,
    CalfRaises,
    BicycleCrunches,
    Superman,
    LegRaises,
    JumpSquats,
    ShoulderPress,
    LateralRaises,
    FlutterKicks,
}

/// The equipment an exercise uses.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Prop {
    None,
    Wall,
    Chair,
    /// A pair of hand weights (drawn in the figure's hands).
    Dumbbells,
}

/// One exercise.
#[derive(Clone, Copy, Debug)]
pub struct Exercise {
    pub id: ExerciseId,
    /// Stable identifier: saved routines and voice-pack folders (`voices/<pack>/<key>/`).
    pub key: &'static str,
    /// Display name.
    pub name: &'static str,
    /// What the voice calls it (spelled for speech synthesis).
    pub spoken: &'static str,
    /// One line of form advice.
    pub cue: &'static str,
    /// Which body part leads (shown as a tag).
    pub focus: &'static str,
    pub prop: Prop,
    /// The voice says "Switch sides" at the halfway mark instead of "Halfway there", and the
    /// picture flips.
    pub switch_sides: bool,
}

/// Every exercise, classic circuit first.
pub const LIBRARY: [Exercise; 26] = [
    Exercise {
        id: ExerciseId::JumpingJacks,
        key: "jumping-jacks",
        name: "Jumping Jacks",
        spoken: "Jumping jacks",
        cue: "Jump your feet wide as your arms swing overhead.",
        focus: "Total body",
        prop: Prop::None,
        switch_sides: false,
    },
    Exercise {
        id: ExerciseId::WallSit,
        key: "wall-sit",
        name: "Wall Sit",
        spoken: "Wall sit",
        cue: "Back flat on the wall, knees bent to ninety degrees.",
        focus: "Lower body",
        prop: Prop::Wall,
        switch_sides: false,
    },
    Exercise {
        id: ExerciseId::PushUps,
        key: "push-ups",
        name: "Push-ups",
        spoken: "Push ups",
        cue: "Keep your body in one straight line, chest to the floor.",
        focus: "Upper body",
        prop: Prop::None,
        switch_sides: false,
    },
    Exercise {
        id: ExerciseId::Crunches,
        key: "crunches",
        name: "Abdominal Crunches",
        spoken: "Abdominal crunches",
        cue: "Knees bent, lift your shoulders off the floor.",
        focus: "Core",
        prop: Prop::None,
        switch_sides: false,
    },
    Exercise {
        id: ExerciseId::StepUps,
        key: "step-ups",
        name: "Step-ups onto Chair",
        spoken: "Step ups onto a chair",
        cue: "Step up and stand tall on the chair, then step down. Alternate legs.",
        focus: "Total body",
        prop: Prop::Chair,
        switch_sides: false,
    },
    Exercise {
        id: ExerciseId::Squats,
        key: "squats",
        name: "Squats",
        spoken: "Squats",
        cue: "Hips back, chest up, thighs parallel to the floor.",
        focus: "Lower body",
        prop: Prop::None,
        switch_sides: false,
    },
    Exercise {
        id: ExerciseId::TricepsDips,
        key: "triceps-dips",
        name: "Triceps Dips on Chair",
        spoken: "Triceps dips on a chair",
        cue: "Elbows straight back, lower until they bend to ninety degrees.",
        focus: "Upper body",
        prop: Prop::Chair,
        switch_sides: false,
    },
    Exercise {
        id: ExerciseId::Plank,
        key: "plank",
        name: "Plank",
        spoken: "Plank",
        cue: "Forearms down, body straight, squeeze your core.",
        focus: "Core",
        prop: Prop::None,
        switch_sides: false,
    },
    Exercise {
        id: ExerciseId::HighKnees,
        key: "high-knees",
        name: "High Knees Running in Place",
        spoken: "High knees, running in place",
        cue: "Drive your knees to hip height and pump your arms.",
        focus: "Total body",
        prop: Prop::None,
        switch_sides: false,
    },
    Exercise {
        id: ExerciseId::Lunges,
        key: "lunges",
        name: "Lunges",
        spoken: "Lunges",
        cue: "Alternate legs; lower your back knee toward the floor.",
        focus: "Lower body",
        prop: Prop::None,
        switch_sides: false,
    },
    Exercise {
        id: ExerciseId::PushUpRotation,
        key: "push-up-rotation",
        name: "Push-up and Rotation",
        spoken: "Push up and rotation",
        cue: "Push up, then rotate into a side plank. Alternate sides.",
        focus: "Upper body",
        prop: Prop::None,
        switch_sides: false,
    },
    Exercise {
        id: ExerciseId::SidePlank,
        key: "side-plank",
        name: "Side Plank",
        spoken: "Side plank",
        cue: "Hips high, body straight from head to heels.",
        focus: "Core",
        prop: Prop::None,
        switch_sides: true,
    },
    Exercise {
        id: ExerciseId::BicepCurls,
        key: "bicep-curls",
        name: "Bicep Curls",
        spoken: "Bicep curls",
        cue: "Elbows pinned to your sides; curl the weights up, lower slowly.",
        focus: "Upper body",
        prop: Prop::Dumbbells,
        switch_sides: false,
    },
    Exercise {
        id: ExerciseId::PlieSquats,
        key: "plie-squats",
        name: "Plié Squats",
        spoken: "Plié squats",
        cue: "Feet wide, toes turned out; sink straight down, knees over toes.",
        focus: "Lower body",
        prop: Prop::None,
        switch_sides: false,
    },
    Exercise {
        id: ExerciseId::Burpees,
        key: "burpees",
        name: "Burpees",
        spoken: "Burpees",
        cue: "Squat, kick back to a plank, jump the feet in, then jump up tall.",
        focus: "Total body",
        prop: Prop::None,
        switch_sides: false,
    },
    Exercise {
        id: ExerciseId::MountainClimbers,
        key: "mountain-climbers",
        name: "Mountain Climbers",
        spoken: "Mountain climbers",
        cue: "From a high plank, drive your knees to your chest one at a time.",
        focus: "Core",
        prop: Prop::None,
        switch_sides: false,
    },
    Exercise {
        id: ExerciseId::ButtKicks,
        key: "butt-kicks",
        name: "Butt Kicks",
        spoken: "Butt kicks",
        cue: "Jog in place and kick your heels up to your seat.",
        focus: "Total body",
        prop: Prop::None,
        switch_sides: false,
    },
    Exercise {
        id: ExerciseId::GluteBridge,
        key: "glute-bridge",
        name: "Glute Bridge",
        spoken: "Glute bridge",
        cue: "Lying on your back, press through your heels and lift your hips.",
        focus: "Lower body",
        prop: Prop::None,
        switch_sides: false,
    },
    Exercise {
        id: ExerciseId::CalfRaises,
        key: "calf-raises",
        name: "Calf Raises",
        spoken: "Calf raises",
        cue: "Rise high onto the balls of your feet, then lower slowly.",
        focus: "Lower body",
        prop: Prop::None,
        switch_sides: false,
    },
    Exercise {
        id: ExerciseId::BicycleCrunches,
        key: "bicycle-crunches",
        name: "Bicycle Crunches",
        spoken: "Bicycle crunches",
        cue: "Hands behind your head; bring each knee in as the other leg reaches long.",
        focus: "Core",
        prop: Prop::None,
        switch_sides: false,
    },
    Exercise {
        id: ExerciseId::Superman,
        key: "superman",
        name: "Superman",
        spoken: "Superman",
        cue: "Face down; lift your arms, chest and legs off the floor, then lower.",
        focus: "Core",
        prop: Prop::None,
        switch_sides: false,
    },
    Exercise {
        id: ExerciseId::LegRaises,
        key: "leg-raises",
        name: "Leg Raises",
        spoken: "Leg raises",
        cue: "On your back, legs straight; raise them to vertical and lower without touching down.",
        focus: "Core",
        prop: Prop::None,
        switch_sides: false,
    },
    Exercise {
        id: ExerciseId::JumpSquats,
        key: "jump-squats",
        name: "Jump Squats",
        spoken: "Jump squats",
        cue: "Squat down, then explode up into a jump and land softly.",
        focus: "Total body",
        prop: Prop::None,
        switch_sides: false,
    },
    Exercise {
        id: ExerciseId::ShoulderPress,
        key: "shoulder-press",
        name: "Shoulder Press",
        spoken: "Shoulder press",
        cue: "Weights at your shoulders; press them overhead until your arms are straight.",
        focus: "Upper body",
        prop: Prop::Dumbbells,
        switch_sides: false,
    },
    Exercise {
        id: ExerciseId::LateralRaises,
        key: "lateral-raises",
        name: "Lateral Raises",
        spoken: "Lateral raises",
        cue: "Slight bend in the elbows; raise the weights out to shoulder height.",
        focus: "Upper body",
        prop: Prop::Dumbbells,
        switch_sides: false,
    },
    Exercise {
        id: ExerciseId::FlutterKicks,
        key: "flutter-kicks",
        name: "Flutter Kicks",
        spoken: "Flutter kicks",
        cue: "On your back, legs long and low; kick them up and down in small quick beats.",
        focus: "Core",
        prop: Prop::None,
        switch_sides: false,
    },
];

/// The standard circuit, in order: the default routine.
pub const CLASSIC: [ExerciseId; 12] = [
    ExerciseId::JumpingJacks,
    ExerciseId::WallSit,
    ExerciseId::PushUps,
    ExerciseId::Crunches,
    ExerciseId::StepUps,
    ExerciseId::Squats,
    ExerciseId::TricepsDips,
    ExerciseId::Plank,
    ExerciseId::HighKnees,
    ExerciseId::Lunges,
    ExerciseId::PushUpRotation,
    ExerciseId::SidePlank,
];

impl ExerciseId {
    /// The exercise's details.
    pub fn info(self) -> &'static Exercise {
        &LIBRARY[self as usize]
    }

    /// The exercise with `key`, if any.
    pub fn from_key(key: &str) -> Option<Self> {
        LIBRARY.iter().find(|e| e.key == key).map(|e| e.id)
    }

    /// Whether this is one of the twelve classic exercises.
    pub fn is_classic(self) -> bool {
        CLASSIC.contains(&self)
    }
}

impl Serialize for ExerciseId {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        s.serialize_str(self.info().key)
    }
}

impl<'de> Deserialize<'de> for ExerciseId {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let key = String::deserialize(d)?;
        Self::from_key(&key)
            .ok_or_else(|| serde::de::Error::custom(format!("unknown exercise {key:?}")))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_library_is_in_id_order_with_distinct_keys_and_names() {
        for (i, ex) in LIBRARY.iter().enumerate() {
            assert_eq!(ex.id as usize, i, "{} is out of order", ex.name);
            assert_eq!(ExerciseId::from_key(ex.key), Some(ex.id));
            assert!(
                ex.key
                    .chars()
                    .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-'),
                "{}: keys are folder names, lowercase-and-dashes",
                ex.key
            );
            for other in &LIBRARY[i + 1..] {
                assert_ne!(ex.key, other.key);
                assert_ne!(ex.name, other.name);
            }
        }
    }

    #[test]
    fn the_classic_circuit_is_twelve_distinct_exercises_in_order() {
        assert_eq!(CLASSIC[0], ExerciseId::JumpingJacks);
        assert_eq!(CLASSIC[11], ExerciseId::SidePlank);
        for (i, a) in CLASSIC.iter().enumerate() {
            assert!(!CLASSIC[i + 1..].contains(a));
        }
        assert!(ExerciseId::Squats.is_classic());
        assert!(!ExerciseId::Burpees.is_classic());
    }

    #[test]
    fn only_the_side_plank_calls_a_side_switch() {
        // Step-ups and lunges alternate legs every rep, so they get a plain "Halfway there".
        for ex in &LIBRARY {
            assert_eq!(
                ex.switch_sides,
                ex.id == ExerciseId::SidePlank,
                "{}",
                ex.name
            );
        }
    }

    #[test]
    fn ids_serialize_as_their_keys() {
        let json = serde_json::to_string(&[ExerciseId::PlieSquats]).expect("serializes");
        assert_eq!(json, r#"["plie-squats"]"#);
        let back: Vec<ExerciseId> = serde_json::from_str(&json).expect("parses");
        assert_eq!(back, [ExerciseId::PlieSquats]);
        assert!(serde_json::from_str::<ExerciseId>(r#""cartwheels""#).is_err());
    }
}
