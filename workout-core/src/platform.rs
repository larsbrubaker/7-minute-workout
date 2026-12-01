//! The seam between the core and the browser: everything the app needs from the outside world.
//!
//! `workout-web` implements [`Platform`] with speech synthesis, Web Audio (beeps and voice-pack
//! recordings), the screen wake lock, `localStorage` and the JavaScript clock. The tests use [`RecordingPlatform`], which records
//! every call and keeps the saved blob in memory, so the whole app runs headless.

use std::cell::{Cell, RefCell};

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
    /// Speak `text` with speech synthesis; `interrupt` first cancels anything still being said
    /// (spoken or played).
    fn speak(&self, text: &str, interrupt: bool);
    /// Play recordings (URLs relative to the page) one after another; `interrupt` first
    /// cancels anything still being said. If one cannot be fetched or decoded, speak `text`
    /// (the same words) instead.
    fn play_clips(&self, urls: &[String], text: &str, interrupt: bool);
    /// Fetch and decode recordings ahead of time so they play on the beat.
    fn preload_clips(&self, urls: &[String]);
    /// The speech-synthesis voice to use, by name; `None` lets the platform pick.
    fn use_system_voice(&self, name: Option<&str>);
    /// Stop speaking and playing.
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
    /// A random number in 0..1 (which take of a recording plays).
    fn random(&self) -> f64;
}

/// A platform for tests: records calls, stores the blob in memory, and reports a fixed "now"
/// that tests can move.
pub struct RecordingPlatform {
    pub calls: RefCell<Vec<String>>,
    pub blob: RefCell<Option<String>>,
    pub now: RefCell<LocalNow>,
    seed: Cell<u64>,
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
            seed: Cell::new(0x2545_f491),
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
    fn play_clips(&self, urls: &[String], _text: &str, interrupt: bool) {
        let mark = if interrupt { "!" } else { "" };
        self.calls
            .borrow_mut()
            .push(format!("clips{mark} {}", urls.join(" ")));
    }
    fn preload_clips(&self, urls: &[String]) {
        self.calls
            .borrow_mut()
            .push(format!("preload {}", urls.len()));
    }
    fn use_system_voice(&self, name: Option<&str>) {
        self.calls
            .borrow_mut()
            .push(format!("voice {}", name.unwrap_or("auto")));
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
    fn random(&self) -> f64 {
        // A fixed-seed LCG: repeatable tests.
        let s = self
            .seed
            .get()
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        self.seed.set(s);
        (s >> 11) as f64 / (1u64 << 53) as f64
    }
}
