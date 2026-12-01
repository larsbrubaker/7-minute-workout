//! The user's workout preferences: interval lengths, rounds, and what the session may do
//! (speak, beep, keep the screen awake). Saved with the history (`persist.rs`).
//!
//! The choice lists ([`WORK_CHOICES`] …) are what the Settings screen offers; a saved value
//! outside them still works, it just shows no segment selected.

use serde::{Deserialize, Serialize};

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
        self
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
    fn choice_lookup() {
        assert_eq!(choice_index(&WORK_CHOICES, 30), Some(1));
        assert_eq!(choice_index(&WORK_CHOICES, 31), None);
    }
}
