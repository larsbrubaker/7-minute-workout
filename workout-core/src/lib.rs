//! # workout-core
//!
//! The target-agnostic heart of 7-Minute Workout, a browser workout coach built on agg-gui.
//! The web shell (`workout-web`) makes a [`Platform`] (speech, beeps, wake lock, storage,
//! clock), an [`AppState`] over it, and calls [`build_app`]; the headless tests do the same
//! with [`platform::RecordingPlatform`].
//!
//! Modules, bottom up:
//! - [`date`] — civil dates for the history and calendar.
//! - [`exercises`] — the exercise library and the classic twelve-exercise circuit.
//! - [`voice`] — the coach's lines, recorded voice packs, the recording script.
//! - [`settings`] — the routine, interval lengths, rounds, the coach, beeps, wake lock.
//! - [`plan`] — the timed segment list a workout walks.
//! - [`session`] — the running workout and the coach's cues.
//! - [`history`] — logged workouts, stats and streaks.
//! - [`persist`] — the saved JSON blob.
//! - [`sync`] — keeping the history in the player's account on a site that has them.
//! - [`platform`] — the seam to the browser.
//! - [`state`] — `AppState`: screens, session, settings, history; cues to platform calls.
//! - [`figure`] — the animated exercise illustrations.
//! - [`theme`], [`fonts`] — colours, faces, Font Awesome code points.
//! - [`ui`] — the widget tree.
//!
//! Rules that hold across the crate: all UI is agg-gui (no HTML); the core reads no clock but
//! `web_time::Instant` for frame deltas and asks the platform for the date; files stay under
//! 800 lines (`tests/file_line_count.rs`).

pub mod date;
pub mod exercises;
pub mod figure;
pub mod fonts;
pub mod history;
pub mod persist;
pub mod plan;
pub mod platform;
pub mod session;
pub mod settings;
pub mod state;
pub mod sync;
pub mod theme;
pub mod ui;
pub mod voice;

use agg_gui::App;

pub use fonts::{install_theme_and_fonts, Fonts};
pub use platform::{LocalNow, Platform};
pub use state::{AppState, Screen};

/// The product name.
pub const APP_TITLE: &str = "7 Minute Workout";

/// Build the whole app over `state`. Call [`install_theme_and_fonts`] first.
pub fn build_app(state: &AppState, fonts: &Fonts) -> App {
    App::new(ui::build_root(state, fonts))
}
