//! `AppState`: the one shared model behind every screen — which screen shows, the running
//! session, settings, history, the calendar's month and selected day — plus the glue that turns
//! session cues into speech and beeps through the [`Platform`].
//!
//! Split by topic: this file holds the screens, the workout and the history; `coach.rs` the
//! coach's voice (voice packs, browser voices, saying utterances); `routine.rs` editing the
//! routine and the Settings screen's tabs; `sync.rs` the player's account on a site with one.
//!
//! Widgets hold a cheap clone (`Rc` inside) and read it while painting; buttons call its
//! methods. Two counters tell the widget tree when to rebuild (agg-gui `Rebuilder`s key on
//! them): [`AppState::screen_version`] moves when the screen changes or the history changes,
//! [`AppState::detail_version`] for smaller in-screen changes (the calendar's selected day,
//! the clear-history confirmation). Everything else is read live at paint time, and every
//! mutation asks agg-gui for a layout and a redraw.

mod coach;
mod routine;
mod sync;

pub use routine::{SettingsTab, UNDO_DEPTH};
pub use sync::Keeping;

use std::cell::RefCell;
use std::rc::Rc;

use agg_gui::animation::{request_draw, request_layout};
use web_time::Instant;

use crate::date::{Date, YearMonth};
use crate::history::{History, Stats, WorkoutRecord};
use crate::persist;
use crate::plan::Plan;
use crate::platform::{LocalNow, Platform};
use crate::session::{Cue, Session};
use crate::settings::Settings;
use crate::voice::{SystemVoice, TakePicker, VoicePack};

/// Longest frame gap the workout clock trusts (a stalled tab must not skip an exercise).
const MAX_TICK: f64 = 0.5;

/// Which screen is showing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Screen {
    Home,
    Workout,
    Complete,
    History,
    Settings,
}

/// What the finish screen shows.
#[derive(Clone, Debug, PartialEq)]
pub struct Outcome {
    pub record: WorkoutRecord,
    /// The streak including this workout.
    pub streak: u32,
    /// This workout set a new best streak.
    pub new_best: bool,
}

struct Inner {
    screen: Screen,
    screen_version: u64,
    detail_version: u64,
    settings: Settings,
    history: History,
    session: Option<Session>,
    started: Option<LocalNow>,
    last_tick: Option<Instant>,
    outcome: Option<Outcome>,
    calendar_month: YearMonth,
    selected_day: Option<Date>,
    confirm_clear: bool,
    /// False while a saved blob failed to load (so it is not overwritten) and in demo mode.
    can_save: bool,
    load_error: Option<String>,
    settings_tab: SettingsTab,
    /// The Add menu under the routine is open (Settings ▸ Routine).
    add_menu_open: bool,
    /// Routines before each edit, newest last (Undo; this visit only).
    routine_undo: Vec<Vec<crate::exercises::ExerciseId>>,
    /// Recorded voices found in the voices folder (`None` until the index has loaded).
    voice_packs: Option<Vec<VoicePack>>,
    /// The browser's speech-synthesis voices.
    system_voices: Vec<SystemVoice>,
    takes: TakePicker,
    account: sync::AccountState,
    /// Showing the made-up history: nothing is saved or sent.
    demo: bool,
}

/// The saved data, or fresh data and why the saved could not be read.
fn load_or_default(blob: Option<String>) -> (persist::SaveData, Option<String>) {
    match blob.as_deref().map(persist::load) {
        None => (persist::SaveData::default(), None),
        Some(Ok(data)) => (data, None),
        Some(Err(err)) => (persist::SaveData::default(), Some(err)),
    }
}

/// See the module docs.
#[derive(Clone)]
pub struct AppState {
    inner: Rc<RefCell<Inner>>,
    platform: Rc<dyn Platform>,
}

impl AppState {
    /// The state, loaded from the platform's saved blob.
    pub fn new(platform: Rc<dyn Platform>) -> Self {
        let today = platform.now().date;
        // The last account signed in here, until the site says who is.
        let account = platform.last_account();
        let (data, load_error) = load_or_default(match &account {
            Some(account) => platform.load_account(account),
            None => platform.load(),
        });
        let inner = Inner {
            screen: Screen::Home,
            screen_version: 0,
            detail_version: 0,
            settings: data.settings,
            history: data.history,
            session: None,
            started: None,
            last_tick: None,
            outcome: None,
            calendar_month: YearMonth::of(today),
            selected_day: Some(today),
            confirm_clear: false,
            can_save: load_error.is_none(),
            load_error,
            settings_tab: SettingsTab::Routine,
            add_menu_open: false,
            routine_undo: Vec::new(),
            voice_packs: None,
            system_voices: Vec::new(),
            takes: TakePicker::default(),
            account: sync::AccountState::saved(account, data.outbox),
            demo: false,
        };
        let state = Self {
            inner: Rc::new(RefCell::new(inner)),
            platform,
        };
        state.apply_coach();
        state
    }

    /// Replace the history with a made-up month of workouts and stop saving (the `?demo`
    /// page parameter: screenshots and trying the History screen without a real history).
    pub fn use_demo_history(&self) {
        let today = self.today();
        let mut history = History::default();
        let mut seed: u64 = 0x5eed_7a11;
        for back in (1..75i64).rev() {
            seed = seed.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
            let roll = (seed >> 33) % 100;
            // The last few days always have one, so the demo shows a live streak.
            if roll < 58 || back <= 4 {
                let full = roll < 50;
                history.add(WorkoutRecord {
                    date: today.add_days(-back),
                    start_minute: 6 * 60 + (seed >> 20) as u32 % 180,
                    duration_secs: if full { 480 } else { 260 },
                    active_secs: if full { 360 } else { 180 },
                    exercises_done: if full { 12 } else { 6 },
                    exercises_total: 12,
                    rounds: 1,
                    completed: full,
                });
            }
        }
        let mut inner = self.inner.borrow_mut();
        inner.history = history;
        inner.can_save = false;
        inner.demo = true;
        Self::bump_screen(&mut inner);
    }

    // ---- reading -------------------------------------------------------------------------

    pub fn screen(&self) -> Screen {
        self.inner.borrow().screen
    }
    pub fn screen_version(&self) -> u64 {
        self.inner.borrow().screen_version
    }
    pub fn detail_version(&self) -> u64 {
        self.inner.borrow().detail_version
    }
    pub fn settings(&self) -> Settings {
        self.inner.borrow().settings.clone()
    }
    pub fn today(&self) -> Date {
        self.platform.now().date
    }
    pub fn now(&self) -> LocalNow {
        self.platform.now()
    }
    pub fn stats(&self) -> Stats {
        let today = self.today();
        self.inner.borrow().history.stats(today)
    }
    /// Read the history.
    pub fn with_history<R>(&self, f: impl FnOnce(&History) -> R) -> R {
        f(&self.inner.borrow().history)
    }
    /// Read the running session, if any.
    pub fn with_session<R>(&self, f: impl FnOnce(&Session) -> R) -> Option<R> {
        self.inner.borrow().session.as_ref().map(f)
    }
    pub fn outcome(&self) -> Option<Outcome> {
        self.inner.borrow().outcome.clone()
    }
    pub fn calendar_month(&self) -> YearMonth {
        self.inner.borrow().calendar_month
    }
    pub fn selected_day(&self) -> Option<Date> {
        self.inner.borrow().selected_day
    }
    pub fn confirm_clear(&self) -> bool {
        self.inner.borrow().confirm_clear
    }
    /// Why the saved data could not be read (shown on Settings), if it could not.
    pub fn load_error(&self) -> Option<String> {
        self.inner.borrow().load_error.clone()
    }
    /// The plan the current settings make (the home screen's duration).
    pub fn plan(&self) -> Plan {
        Plan::from_settings(&self.inner.borrow().settings)
    }

    // ---- navigation ----------------------------------------------------------------------

    fn bump_screen(inner: &mut Inner) {
        inner.screen_version += 1;
        request_layout();
        request_draw();
    }

    fn bump_detail(inner: &mut Inner) {
        inner.detail_version += 1;
        request_layout();
        request_draw();
    }

    /// Show `screen` (the tab bar). Leaving a running workout this way is not possible: the
    /// tab bar hides during one.
    pub fn go(&self, screen: Screen) {
        let mut inner = self.inner.borrow_mut();
        if inner.screen == screen {
            return;
        }
        if screen == Screen::History {
            let today = self.platform.now().date;
            inner.calendar_month = YearMonth::of(today);
        }
        inner.confirm_clear = false;
        inner.add_menu_open = false;
        inner.screen = screen;
        Self::bump_screen(&mut inner);
    }

    // ---- the workout ---------------------------------------------------------------------

    /// Start a workout with the current settings.
    pub fn start_workout(&self) {
        let (cues, keep_awake) = {
            let mut inner = self.inner.borrow_mut();
            let plan = Plan::from_settings(&inner.settings);
            let (session, cues) = Session::start(plan);
            inner.session = Some(session);
            inner.started = Some(self.platform.now());
            inner.last_tick = None;
            inner.outcome = None;
            inner.screen = Screen::Workout;
            Self::bump_screen(&mut inner);
            (cues, inner.settings.keep_awake)
        };
        if keep_awake {
            self.platform.keep_awake(true);
        }
        self.play(&cues);
    }

    /// Advance the running workout to `now` (the workout view calls this every frame).
    pub fn tick(&self, now: Instant) {
        let (cues, finished) = {
            let mut inner = self.inner.borrow_mut();
            let dt = match inner.last_tick {
                Some(last) => now.saturating_duration_since(last).as_secs_f64(),
                None => 0.0,
            };
            inner.last_tick = Some(now);
            let Some(session) = inner.session.as_mut() else {
                return;
            };
            let cues = session.advance(dt.min(MAX_TICK));
            (cues, session.is_finished())
        };
        self.play(&cues);
        if finished {
            self.finish();
        }
    }

    /// Run `f` on the session and play the cues it returns.
    fn session_action(&self, f: impl FnOnce(&mut Session) -> Vec<Cue>) {
        let (cues, finished) = {
            let mut inner = self.inner.borrow_mut();
            let Some(session) = inner.session.as_mut() else {
                return;
            };
            let cues = f(session);
            let finished = session.is_finished();
            // The next frame measures from now: no catch-up jump after a pause or skip.
            inner.last_tick = None;
            (cues, finished)
        };
        request_draw();
        self.play(&cues);
        if finished {
            self.finish();
        }
    }

    pub fn toggle_pause(&self) {
        self.session_action(Session::toggle_pause);
    }
    pub fn skip_next(&self) {
        self.session_action(Session::skip_next);
    }
    pub fn skip_back(&self) {
        self.session_action(Session::skip_back);
    }

    /// Pause because the page went to the background (the clock cannot run unseen).
    pub fn pause_for_background(&self) {
        let paused = {
            let mut inner = self.inner.borrow_mut();
            inner.last_tick = None;
            inner.session.as_mut().is_some_and(Session::pause)
        };
        if paused {
            self.platform.hush();
            request_draw();
        }
    }

    /// Whether a workout is running and not paused (the shell keeps frames coming).
    pub fn is_running(&self) -> bool {
        self.with_session(|s| !s.is_paused() && !s.is_finished())
            .unwrap_or(false)
    }

    /// End the workout early. A workout with at least one exercise done is logged.
    pub fn end_workout(&self) {
        let done = self.with_session(Session::exercises_done).unwrap_or(0);
        self.platform.hush();
        if done > 0 {
            self.finish();
        } else {
            let mut inner = self.inner.borrow_mut();
            inner.session = None;
            inner.screen = Screen::Home;
            Self::bump_screen(&mut inner);
            drop(inner);
            self.platform.keep_awake(false);
        }
    }

    /// Log the session and show the finish screen.
    fn finish(&self) {
        let today = self.platform.now().date;
        {
            let mut inner = self.inner.borrow_mut();
            let Some(session) = inner.session.take() else {
                return;
            };
            if session.exercises_done() == 0 {
                // Skipped straight through: nothing to log.
                inner.screen = Screen::Home;
                Self::bump_screen(&mut inner);
                drop(inner);
                self.platform.keep_awake(false);
                return;
            }
            let started = inner.started.unwrap_or_else(|| self.platform.now());
            let total = session.plan().exercise_count() as u32;
            let done = session.exercises_done() as u32;
            let record = WorkoutRecord {
                date: started.date,
                start_minute: started.minute,
                duration_secs: session.total_secs().round() as u32,
                active_secs: session.active_secs().round() as u32,
                exercises_done: done,
                exercises_total: total,
                rounds: session.plan().rounds,
                completed: done == total,
            };
            let best_before = inner.history.stats(today).best_streak;
            inner.history.add(record.clone());
            if inner.account.account.is_some() {
                inner.account.outbox.added(crate::sync::key(&record));
            }
            let stats = inner.history.stats(today);
            inner.outcome = Some(Outcome {
                record,
                streak: stats.current_streak,
                new_best: stats.best_streak > best_before && stats.best_streak > 1,
            });
            inner.can_save = !inner.demo;
            inner.load_error = None;
            inner.selected_day = Some(today);
            inner.calendar_month = YearMonth::of(today);
            inner.screen = Screen::Complete;
            Self::bump_screen(&mut inner);
        }
        self.save();
        self.sync();
        self.platform.keep_awake(false);
    }

    fn play(&self, cues: &[Cue]) {
        let (voice, beeps) = {
            let inner = self.inner.borrow();
            (inner.settings.voice, inner.settings.beeps)
        };
        for cue in cues {
            match cue {
                Cue::Say {
                    utterance,
                    interrupt,
                } if voice => self.say(utterance, *interrupt),
                Cue::Beep(beep) if beeps => self.platform.beep(*beep),
                Cue::Hush => self.platform.hush(),
                _ => {}
            }
        }
    }

    // ---- settings ------------------------------------------------------------------------

    fn save(&self) {
        let inner = self.inner.borrow();
        if inner.can_save {
            let blob = persist::save(&inner.settings, &inner.history, &inner.account.outbox);
            let account = inner.account.account.clone();
            drop(inner);
            match account {
                Some(account) => self.platform.save_account(&account, &blob),
                None => self.platform.save(&blob),
            }
        }
    }

    /// Change the settings and save them.
    pub fn update_settings(&self, f: impl FnOnce(&mut Settings)) {
        {
            let mut inner = self.inner.borrow_mut();
            f(&mut inner.settings);
            inner.settings = inner.settings.clone().sanitized();
            inner.account.outbox.settings = inner.account.account.is_some();
        }
        request_draw();
        self.save();
        if self.inner.borrow().account.account.is_some() {
            self.sync();
        }
    }

    /// The workout screen's speaker button.
    pub fn toggle_voice(&self) {
        let on = !self.settings().voice;
        self.update_settings(|s| s.voice = on);
        if on {
            let id = self
                .with_session(|s| s.featured().id)
                .unwrap_or_else(|| self.settings().routine[0]);
            let utterance = crate::voice::Utterance::new(
                "Voice on.",
                vec![crate::voice::Phrase::about("voice-on", id)],
            );
            self.say(&utterance, true);
        } else {
            self.platform.hush();
        }
    }

    /// First tap arms the confirmation; the second clears.
    pub fn clear_history_tapped(&self) {
        let clear = {
            let mut inner = self.inner.borrow_mut();
            if inner.confirm_clear {
                inner.confirm_clear = false;
                let cleared = std::mem::take(&mut inner.history);
                if inner.account.account.is_some() {
                    inner.account.outbox.cleared(&cleared);
                }
                inner.outcome = None;
                inner.can_save = !inner.demo;
                inner.load_error = None;
                Self::bump_screen(&mut inner);
                true
            } else {
                inner.confirm_clear = true;
                Self::bump_detail(&mut inner);
                false
            }
        };
        if clear {
            self.save();
            self.sync();
        }
    }

    // ---- calendar ------------------------------------------------------------------------

    pub fn calendar_step(&self, months: i32) {
        let mut inner = self.inner.borrow_mut();
        inner.calendar_month = inner.calendar_month.add_months(months);
        Self::bump_detail(&mut inner);
    }

    pub fn select_day(&self, day: Date) {
        let mut inner = self.inner.borrow_mut();
        inner.selected_day = Some(day);
        Self::bump_detail(&mut inner);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::platform::RecordingPlatform;

    fn setup() -> (AppState, Rc<RecordingPlatform>) {
        let platform = Rc::new(RecordingPlatform::new(
            Date::new(2026, 11, 30).expect("valid"),
        ));
        (AppState::new(platform.clone()), platform)
    }

    #[test]
    fn a_full_workout_is_logged_and_saved() {
        let (state, platform) = setup();
        state.start_workout();
        assert_eq!(state.screen(), Screen::Workout);
        let t0 = Instant::now();
        let mut t = t0;
        for _ in 0..(481 * 20) {
            t += std::time::Duration::from_millis(50);
            state.tick(t);
        }
        assert_eq!(state.screen(), Screen::Complete);
        let outcome = state.outcome().expect("outcome");
        assert!(outcome.record.completed);
        assert_eq!(outcome.record.exercises_done, 12);
        assert_eq!(outcome.streak, 1);
        assert!(platform.blob.borrow().is_some());
        assert_eq!(
            platform.calls_starting("awake"),
            ["awake true", "awake false"]
        );
        assert!(!platform
            .calls_starting("say! Rest. Next up: Wall sit.")
            .is_empty());
        assert!(
            platform.calls_starting("clips").is_empty(),
            "no pack chosen"
        );

        // Reloading from the saved blob keeps the workout.
        let again = AppState::new(platform.clone());
        assert_eq!(again.stats().workouts, 1);
    }

    #[test]
    fn voice_and_beeps_follow_the_settings() {
        let (state, platform) = setup();
        state.update_settings(|s| {
            s.voice = false;
            s.beeps = false;
        });
        state.start_workout();
        state.skip_next();
        assert!(platform.calls_starting("say").is_empty());
        assert!(platform.calls_starting("beep").is_empty());
    }

    #[test]
    fn ending_early_without_an_exercise_logs_nothing() {
        let (state, _) = setup();
        state.start_workout();
        state.end_workout();
        assert_eq!(state.screen(), Screen::Home);
        assert_eq!(state.stats().workouts, 0);
    }

    #[test]
    fn ending_early_after_an_exercise_logs_a_partial_workout() {
        let (state, _) = setup();
        state.start_workout();
        let mut t = Instant::now();
        state.tick(t);
        for _ in 0..(45 * 10) {
            t += std::time::Duration::from_millis(100);
            state.tick(t);
        }
        state.end_workout();
        assert_eq!(state.screen(), Screen::Complete);
        let outcome = state.outcome().expect("outcome");
        assert!(!outcome.record.completed);
        assert_eq!(outcome.record.exercises_done, 1);
    }

    #[test]
    fn a_workout_in_the_demo_does_not_overwrite_the_real_history() {
        let (state, platform) = setup();
        *platform.blob.borrow_mut() = Some("the real history".to_string());
        state.use_demo_history();
        state.start_workout();
        let mut t = Instant::now();
        state.tick(t);
        for _ in 0..(45 * 10) {
            t += std::time::Duration::from_millis(100);
            state.tick(t);
        }
        state.end_workout();
        assert_eq!(state.screen(), Screen::Complete);
        assert_eq!(platform.blob.borrow().as_deref(), Some("the real history"));
    }

    #[test]
    fn a_long_frame_gap_does_not_skip_ahead() {
        let (state, _) = setup();
        state.start_workout();
        let t = Instant::now();
        state.tick(t);
        state.tick(t + std::time::Duration::from_secs(60));
        let elapsed = state.with_session(Session::elapsed).expect("running");
        assert!(elapsed <= MAX_TICK + 1e-9);
    }

    #[test]
    fn unreadable_saved_data_is_not_overwritten_by_settings_changes() {
        let platform = Rc::new(RecordingPlatform::new(
            Date::new(2026, 11, 30).expect("valid"),
        ));
        *platform.blob.borrow_mut() = Some("{corrupt".to_string());
        let state = AppState::new(platform.clone());
        assert!(state.load_error().is_some());
        state.update_settings(|s| s.rest_secs = 15);
        assert_eq!(platform.blob.borrow().as_deref(), Some("{corrupt"));
    }

    #[test]
    fn skipping_every_exercise_logs_nothing() {
        let (state, platform) = setup();
        state.start_workout();
        for _ in 0..13 {
            state.skip_next();
        }
        assert_eq!(state.screen(), Screen::Home);
        assert_eq!(state.stats().workouts, 0);
        assert!(platform.blob.borrow().is_none());
        assert_eq!(
            platform.calls_starting("awake").last().map(String::as_str),
            Some("awake false")
        );
    }

    #[test]
    fn clearing_history_takes_two_taps() {
        let (state, _) = setup();
        state.use_demo_history();
        assert!(state.stats().workouts > 10);
        state.clear_history_tapped();
        assert!(state.confirm_clear());
        assert!(state.stats().workouts > 10);
        state.clear_history_tapped();
        assert_eq!(state.stats().workouts, 0);
    }
}
