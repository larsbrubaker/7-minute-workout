//! `AppState`, the Settings screen: which tab shows, and editing the routine (change an
//! exercise, add one at the end, remove, move, reset to the classic circuit) through the
//! exercise picker.
//!
//! Every edit saves at once and bumps `detail_version` so the routine list rebuilds.

use super::AppState;
use crate::exercises::{ExerciseId, CLASSIC};
use crate::settings::MAX_ROUTINE;

/// The Settings screen's tabs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SettingsTab {
    /// The exercises of the routine.
    Routine,
    /// Work, rest, get ready, rounds.
    Timing,
    /// The coach's voice, beeps.
    Voice,
    /// Screen awake, your data, about.
    More,
}

impl SettingsTab {
    pub const ALL: [SettingsTab; 4] = [Self::Routine, Self::Timing, Self::Voice, Self::More];

    pub fn label(self) -> &'static str {
        match self {
            Self::Routine => "Routine",
            Self::Timing => "Timing",
            Self::Voice => "Voice",
            Self::More => "More",
        }
    }
}

/// Which routine slot the exercise picker fills.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pick {
    /// Change the exercise at this position.
    Replace(usize),
    /// Add one at the end.
    Append,
}

impl AppState {
    pub fn settings_tab(&self) -> SettingsTab {
        self.inner.borrow().settings_tab
    }

    pub fn set_settings_tab(&self, tab: SettingsTab) {
        let mut inner = self.inner.borrow_mut();
        if inner.settings_tab != tab {
            inner.settings_tab = tab;
            inner.picking = None;
            inner.confirm_clear = false;
            Self::bump_detail(&mut inner);
        }
    }

    /// The slot the exercise picker is filling, while it is open.
    pub fn picking(&self) -> Option<Pick> {
        self.inner.borrow().picking
    }

    /// Open the exercise picker for `pick` (or close it with `None`).
    pub fn open_picker(&self, pick: Option<Pick>) {
        let mut inner = self.inner.borrow_mut();
        inner.picking = pick;
        Self::bump_detail(&mut inner);
    }

    /// The picker chose `id`: put it in the slot and close the picker.
    pub fn pick_exercise(&self, id: ExerciseId) {
        let Some(pick) = self.picking() else {
            return;
        };
        self.edit_routine(|r| match pick {
            Pick::Replace(i) => {
                if let Some(slot) = r.get_mut(i) {
                    *slot = id;
                }
            }
            Pick::Append => {
                if r.len() < MAX_ROUTINE {
                    r.push(id);
                }
            }
        });
        self.open_picker(None);
    }

    /// Remove the exercise at `index` (the last one stays: a routine is never empty).
    pub fn remove_exercise(&self, index: usize) {
        self.edit_routine(|r| {
            if r.len() > 1 && index < r.len() {
                r.remove(index);
            }
        });
    }

    /// Move the exercise at `index` one place earlier (`-1`) or later (`+1`).
    pub fn move_exercise(&self, index: usize, delta: i32) {
        self.edit_routine(|r| {
            let to = index as i64 + i64::from(delta);
            if index < r.len() && to >= 0 && (to as usize) < r.len() {
                r.swap(index, to as usize);
            }
        });
    }

    /// Back to the classic twelve.
    pub fn reset_routine(&self) {
        self.edit_routine(|r| *r = CLASSIC.to_vec());
    }

    fn edit_routine(&self, f: impl FnOnce(&mut Vec<ExerciseId>)) {
        self.update_settings(|s| f(&mut s.routine));
        {
            let mut inner = self.inner.borrow_mut();
            Self::bump_detail(&mut inner);
        }
        // A pack's missing-lines note depends on the routine.
        self.apply_coach();
    }
}

#[cfg(test)]
mod tests {
    use std::rc::Rc;

    use super::*;
    use crate::date::Date;
    use crate::platform::RecordingPlatform;

    fn setup() -> (AppState, Rc<RecordingPlatform>) {
        let platform = Rc::new(RecordingPlatform::new(
            Date::new(2026, 12, 1).expect("valid"),
        ));
        (AppState::new(platform.clone()), platform)
    }

    #[test]
    fn change_add_move_remove_and_reset() {
        let (state, platform) = setup();
        state.open_picker(Some(Pick::Replace(1)));
        state.pick_exercise(ExerciseId::PlieSquats);
        assert_eq!(state.picking(), None);
        assert_eq!(state.settings().routine[1], ExerciseId::PlieSquats);

        state.open_picker(Some(Pick::Append));
        state.pick_exercise(ExerciseId::Burpees);
        assert_eq!(state.settings().routine.len(), 13);
        assert_eq!(state.settings().routine[12], ExerciseId::Burpees);
        assert_eq!(state.plan().exercise_count(), 13);

        state.move_exercise(12, -1);
        assert_eq!(state.settings().routine[11], ExerciseId::Burpees);
        state.move_exercise(0, -1);
        assert_eq!(
            state.settings().routine[0],
            ExerciseId::JumpingJacks,
            "no move"
        );

        state.remove_exercise(11);
        assert_eq!(state.settings().routine.len(), 12);
        assert!(!state.settings().routine.contains(&ExerciseId::Burpees));

        // Saved, and reloaded.
        let again = AppState::new(platform.clone());
        assert_eq!(again.settings().routine[1], ExerciseId::PlieSquats);

        state.reset_routine();
        assert!(state.settings().is_classic_routine());
    }

    #[test]
    fn the_last_exercise_cannot_be_removed() {
        let (state, _) = setup();
        for _ in 0..20 {
            state.remove_exercise(0);
        }
        assert_eq!(state.settings().routine, [ExerciseId::SidePlank]);
        state.start_workout();
        assert_eq!(state.with_session(|s| s.plan().exercise_count()), Some(1));
    }

    #[test]
    fn picking_with_the_picker_closed_does_nothing() {
        let (state, _) = setup();
        state.pick_exercise(ExerciseId::Burpees);
        assert!(state.settings().is_classic_routine());
    }

    #[test]
    fn switching_tabs_closes_the_picker() {
        let (state, _) = setup();
        state.open_picker(Some(Pick::Append));
        state.set_settings_tab(SettingsTab::Voice);
        assert_eq!(state.picking(), None);
        assert_eq!(state.settings_tab(), SettingsTab::Voice);
    }
}
