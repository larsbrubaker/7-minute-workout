//! The seam between the core and the browser: everything the app needs from the outside world.
//!
//! `workout-web` implements [`Platform`] with speech synthesis, Web Audio, the screen wake lock,
//! `localStorage` and the JavaScript clock. The tests use [`RecordingPlatform`], which records
//! every call and keeps the saved blob in memory, so the whole app runs headless.

use std::cell::RefCell;

use crate::date::Date;
use crate::session::Beep;

/// The local date and time of day.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LocalNow {
    pub date: Date,
    /// Minutes after local midnight.
    pub minute: u32,
}

/// See the module docs.
pub trait Platform {
    /// Speak `text`; `interrupt` first cancels anything still being spoken.
    fn speak(&self, text: &str, interrupt: bool);
    /// Stop speaking.
    fn hush(&self);
    /// Play a short sound.
    fn beep(&self, beep: Beep);
    /// Hold (or release) a screen wake lock so the phone stays on during a workout.
    fn keep_awake(&self, on: bool);
    /// The local date and time.
    fn now(&self) -> LocalNow;
    /// The saved blob (history and settings), if any.
    fn load(&self) -> Option<String>;
    /// Save the blob.
    fn save(&self, blob: &str);
}

/// A platform for tests: records calls, stores the blob in memory, and reports a fixed "now"
/// that tests can move.
pub struct RecordingPlatform {
    pub calls: RefCell<Vec<String>>,
    pub blob: RefCell<Option<String>>,
    pub now: RefCell<LocalNow>,
}

impl RecordingPlatform {
    /// A platform whose clock reads `date` at 7:00.
    pub fn new(date: Date) -> Self {
        Self {
            calls: RefCell::new(Vec::new()),
            blob: RefCell::new(None),
            now: RefCell::new(LocalNow {
                date,
                minute: 7 * 60,
            }),
        }
    }

    /// The calls so far whose text starts with `prefix`.
    pub fn calls_starting(&self, prefix: &str) -> Vec<String> {
        self.calls
            .borrow()
            .iter()
            .filter(|c| c.starts_with(prefix))
            .cloned()
            .collect()
    }
}

impl Platform for RecordingPlatform {
    fn speak(&self, text: &str, interrupt: bool) {
        let mark = if interrupt { "!" } else { "" };
        self.calls.borrow_mut().push(format!("say{mark} {text}"));
    }
    fn hush(&self) {
        self.calls.borrow_mut().push("hush".into());
    }
    fn beep(&self, beep: Beep) {
        self.calls.borrow_mut().push(format!("beep {beep:?}"));
    }
    fn keep_awake(&self, on: bool) {
        self.calls.borrow_mut().push(format!("awake {on}"));
    }
    fn now(&self) -> LocalNow {
        *self.now.borrow()
    }
    fn load(&self) -> Option<String> {
        self.blob.borrow().clone()
    }
    fn save(&self, blob: &str) {
        *self.blob.borrow_mut() = Some(blob.to_string());
        self.calls.borrow_mut().push("save".into());
    }
}
