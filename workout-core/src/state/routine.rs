//! `AppState`, the Settings screen: which tab shows, and editing the routine on one page:
//! drag an exercise to a new place, remove one, add one at the end from the Add menu, reset to
//! the classic circuit, and undo any of those.
//!
//! Every edit saves at once, pushes the routine it replaced onto an undo history (this visit
//! only, not saved), and bumps `detail_version` so the routine list rebuilds.

use super::AppState;
use crate::exercises::{ExerciseId, CLASSIC};
use crate::settings::MAX_ROUTINE;

/// Most routine edits Undo can step back through.
pub const UNDO_DEPTH: usize = 50;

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

impl AppState {
    pub fn settings_tab(&self) -> SettingsTab {
        self.inner.borrow().settings_tab
    }

    pub fn set_settings_tab(&self, tab: SettingsTab) {
        let mut inner = self.inner.borrow_mut();
        if inner.settings_tab != tab {
            inner.settings_tab = tab;
            inner.add_menu_open = false;
            inner.confirm_clear = false;
            Self::bump_detail(&mut inner);
        }
    }

    /// Whether the Add menu (every exercise, to add one at the end) is open.
    pub fn add_menu_open(&self) -> bool {
        self.inner.borrow().add_menu_open
    }

    /// Open or close the Add menu.
    pub fn toggle_add_menu(&self) {
        let mut inner = self.inner.borrow_mut();
        inner.add_menu_open = !inner.add_menu_open;
        Self::bump_detail(&mut inner);
    }

    /// Add `id` at the end of the routine and close the Add menu.
    pub fn add_exercise(&self, id: ExerciseId) {
        self.edit_routine(|r| {
            if r.len() < MAX_ROUTINE {
                r.push(id);
            }
        });
        let mut inner = self.inner.borrow_mut();
        inner.add_menu_open = false;
        Self::bump_detail(&mut inner);
    }

    /// Remove the exercise at `index` (the last one stays: a routine is never empty).
    pub fn remove_exercise(&self, index: usize) {
        self.edit_routine(|r| {
            if r.len() > 1 && index < r.len() {
                r.remove(index);
            }
        });
    }

    /// Move the exercise at `from` so it ends up at position `to` (a drag and drop).
    pub fn move_exercise_to(&self, from: usize, to: usize) {
        self.edit_routine(|r| {
            if from < r.len() && to < r.len() && from != to {
                let id = r.remove(from);
                r.insert(to, id);
            }
        });
    }

    /// Back to the classic twelve.
    pub fn reset_routine(&self) {
        self.edit_routine(|r| *r = CLASSIC.to_vec());
    }

    /// Whether there is a routine edit to undo.
    pub fn can_undo_routine(&self) -> bool {
        !self.inner.borrow().routine_undo.is_empty()
    }

    /// Put the routine back the way it was before the last edit.
    pub fn undo_routine(&self) {
        let previous = self.inner.borrow_mut().routine_undo.pop();
        if let Some(routine) = previous {
            self.update_settings(|s| s.routine = routine);
            {
                let mut inner = self.inner.borrow_mut();
                Self::bump_detail(&mut inner);
            }
            self.apply_coach();
        }
    }

    /// Apply `f` to the routine; when it changes anything, remember the old one for Undo.
    fn edit_routine(&self, f: impl FnOnce(&mut Vec<ExerciseId>)) {
        let before = self.settings().routine;
        self.update_settings(|s| f(&mut s.routine));
        let after = self.settings().routine;
        if before == after {
            return;
        }
        {
            let mut inner = self.inner.borrow_mut();
            inner.routine_undo.push(before);
            if inner.routine_undo.len() > UNDO_DEPTH {
                inner.routine_undo.remove(0);
            }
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
    fn add_move_remove_and_reset() {
        let (state, platform) = setup();
        state.toggle_add_menu();
        assert!(state.add_menu_open());
        state.add_exercise(ExerciseId::Burpees);
        assert!(!state.add_menu_open(), "adding closes the menu");
        assert_eq!(state.settings().routine.len(), 13);
        assert_eq!(state.settings().routine[12], ExerciseId::Burpees);
        assert_eq!(state.plan().exercise_count(), 13);

        // Drag the burpees to the top, then jumping jacks (now second) to the end.
        state.move_exercise_to(12, 0);
        assert_eq!(state.settings().routine[0], ExerciseId::Burpees);
        assert_eq!(state.settings().routine[1], ExerciseId::JumpingJacks);
        state.move_exercise_to(1, 12);
        assert_eq!(state.settings().routine[12], ExerciseId::JumpingJacks);
        assert_eq!(state.settings().routine[1], ExerciseId::WallSit);

        state.remove_exercise(0);
        assert_eq!(state.settings().routine.len(), 12);
        assert!(!state.settings().routine.contains(&ExerciseId::Burpees));

        // Saved, and reloaded.
        let again = AppState::new(platform.clone());
        assert_eq!(again.settings().routine[11], ExerciseId::JumpingJacks);

        state.reset_routine();
        assert!(state.settings().is_classic_routine());
    }

    #[test]
    fn undo_steps_back_through_every_edit() {
        let (state, platform) = setup();
        assert!(!state.can_undo_routine());
        state.add_exercise(ExerciseId::PlieSquats);
        state.move_exercise_to(12, 3);
        state.remove_exercise(0);
        state.reset_routine();
        assert!(state.settings().is_classic_routine());

        state.undo_routine();
        assert_eq!(
            state.settings().routine[2],
            ExerciseId::PlieSquats,
            "reset undone"
        );
        state.undo_routine();
        assert_eq!(
            state.settings().routine[0],
            ExerciseId::JumpingJacks,
            "remove undone"
        );
        state.undo_routine();
        assert_eq!(
            state.settings().routine[12],
            ExerciseId::PlieSquats,
            "move undone"
        );
        state.undo_routine();
        assert!(state.settings().is_classic_routine(), "add undone");
        assert!(!state.can_undo_routine());
        state.undo_routine();
        assert!(
            state.settings().is_classic_routine(),
            "nothing left to undo"
        );
        // The undone routine is what is saved.
        assert!(AppState::new(platform.clone())
            .settings()
            .is_classic_routine());
    }

    #[test]
    fn edits_that_change_nothing_are_not_undo_steps() {
        let (state, _) = setup();
        state.move_exercise_to(3, 3);
        state.reset_routine();
        state.move_exercise_to(40, 0);
        assert!(!state.can_undo_routine());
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
    fn switching_tabs_closes_the_add_menu() {
        let (state, _) = setup();
        state.toggle_add_menu();
        state.set_settings_tab(SettingsTab::Voice);
        assert!(!state.add_menu_open());
        assert_eq!(state.settings_tab(), SettingsTab::Voice);
    }
}
