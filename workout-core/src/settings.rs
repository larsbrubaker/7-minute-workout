//! The user's workout preferences: the routine (which exercises, in what order), interval
//! lengths, rounds, the coach's voice, and what the session may do (speak, beep, keep the
//! screen awake). Saved with the history (`persist.rs`).
//!
//! The choice lists ([`WORK_CHOICES`] …) are what the Settings screen offers; a saved value
//! outside them still works, it just shows no segment selected.

use serde::{Deserialize, Deserializer, Serialize};

use crate::exercises::{ExerciseId, CLASSIC};
use crate::voice::VoiceChoice;

/// Most exercises a routine holds.
pub const MAX_ROUTINE: usize = 40;

/// Seconds of work per exercise the Settings screen offers.
pub const WORK_CHOICES: [u32; 4] = [20, 30, 45, 60];
/// Seconds of rest between exercises.
pub const REST_CHOICES: [u32; 4] = [5, 10, 15, 20];
/// Seconds of "get ready" before the first exercise.
pub const GET_READY_CHOICES: [u32; 3] = [5, 10, 15];
/// Times through the circuit.
pub const ROUND_CHOICES: [u32; 3] = [1, 2, 3];

/// Rest between rounds when doing more than one, in seconds.
pub const ROUND_BREAK_SECS: u32 = 60;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    /// Spoken coaching (exercise names, countdowns, switch sides).
    pub voice: bool,
    /// Beeps on the countdown and at each start.
    pub beeps: bool,
    /// Hold a screen wake lock while a workout runs.
    pub keep_awake: bool,
    pub work_secs: u32,
    pub rest_secs: u32,
    pub get_ready_secs: u32,
    pub rounds: u32,
    /// The exercises of one round, in order. Saved by key; keys this build does not know are
    /// dropped on load.
    #[serde(deserialize_with = "known_exercises")]
    pub routine: Vec<ExerciseId>,
    /// Who coaches: the browser's automatic voice, one of its voices, or a recorded voice pack.
    pub coach: VoiceChoice,
}

/// Read a saved routine, skipping exercises this build does not know (a newer build's).
fn known_exercises<'de, D: Deserializer<'de>>(d: D) -> Result<Vec<ExerciseId>, D::Error> {
    let keys = Vec::<String>::deserialize(d)?;
    Ok(keys
        .iter()
        .filter_map(|k| ExerciseId::from_key(k))
        .collect())
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            voice: true,
            beeps: true,
            keep_awake: true,
            work_secs: 30,
            rest_secs: 10,
            get_ready_secs: 10,
            rounds: 1,
            routine: CLASSIC.to_vec(),
            coach: VoiceChoice::Automatic,
        }
    }
}

impl Settings {
    /// The settings with every interval clamped to a usable range (a hand-edited or corrupted
    /// blob must not produce a zero-length or day-long workout).
    pub fn sanitized(mut self) -> Self {
        self.work_secs = self.work_secs.clamp(10, 120);
        self.rest_secs = self.rest_secs.min(60);
        self.get_ready_secs = self.get_ready_secs.clamp(3, 30);
        self.rounds = self.rounds.clamp(1, 5);
        if self.routine.is_empty() {
            self.routine = CLASSIC.to_vec();
        }
        self.routine.truncate(MAX_ROUTINE);
        self
    }

    /// Whether the routine is the classic circuit.
    pub fn is_classic_routine(&self) -> bool {
        self.routine == CLASSIC
    }
}

/// Position of `value` in `choices`, if offered.
pub fn choice_index(choices: &[u32], value: u32) -> Option<usize> {
    choices.iter().position(|&c| c == value)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_are_the_classic_workout() {
        let s = Settings::default();
        assert_eq!((s.work_secs, s.rest_secs, s.rounds), (30, 10, 1));
        assert!(s.voice && s.beeps);
    }

    #[test]
    fn missing_fields_take_defaults_and_bad_values_are_clamped() {
        let s: Settings =
            serde_json::from_str(r#"{"work_secs": 0, "rounds": 99}"#).expect("parses");
        let s = s.sanitized();
        assert_eq!(s.work_secs, 10);
        assert_eq!(s.rounds, 5);
        assert_eq!(s.rest_secs, 10);
        assert!(s.voice);
    }

    #[test]
    fn a_routine_keeps_known_exercises_and_is_never_empty() {
        let s: Settings = serde_json::from_str(r#"{"routine": ["burpees", "moonwalk", "squats"]}"#)
            .expect("parses");
        assert_eq!(s.routine, [ExerciseId::Burpees, ExerciseId::Squats]);
        let s: Settings = serde_json::from_str(r#"{"routine": []}"#).expect("parses");
        assert!(s.sanitized().is_classic_routine());
        assert!(Settings::default().is_classic_routine());
    }

    #[test]
    fn choice_lookup() {
        assert_eq!(choice_index(&WORK_CHOICES, 30), Some(1));
        assert_eq!(choice_index(&WORK_CHOICES, 31), None);
    }
}
