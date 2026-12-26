//! The saved blob: settings plus history as one JSON document, versioned so a later format
//! can migrate it. The browser keeps it in `localStorage` (`workout-web`), one for a guest and
//! one per account signed in there, which also holds the changes the account has not confirmed
//! (`sync.rs`).
//!
//! A blob that does not parse is never thrown away silently by the app: [`load`] reports the
//! error, and `state.rs` then starts fresh *without saving over it* until the user records a
//! new workout, so a bad deploy cannot wipe someone's history on first load.

use serde::{Deserialize, Serialize};

use crate::history::History;
use crate::settings::Settings;
use crate::sync::Outbox;

/// Current format version.
pub const FORMAT_VERSION: u32 = 1;

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct SaveData {
    pub version: u32,
    pub settings: Settings,
    pub history: History,
    /// Changes waiting for the account this copy belongs to; always empty for a guest.
    #[serde(skip_serializing_if = "Outbox::is_empty")]
    pub outbox: Outbox,
}

/// Parse a saved blob.
pub fn load(blob: &str) -> Result<SaveData, String> {
    let mut data: SaveData = serde_json::from_str(blob).map_err(|e| e.to_string())?;
    if data.version > FORMAT_VERSION {
        return Err(format!(
            "saved data is format {} but this app reads up to {FORMAT_VERSION}",
            data.version
        ));
    }
    data.settings = data.settings.sanitized();
    data.version = FORMAT_VERSION;
    Ok(data)
}

/// Serialize for saving.
pub fn save(settings: &Settings, history: &History, outbox: &Outbox) -> String {
    let data = SaveData {
        version: FORMAT_VERSION,
        settings: settings.clone(),
        history: history.clone(),
        outbox: outbox.clone(),
    };
    // Serializing plain data cannot fail; fall back to an empty object rather than panic.
    serde_json::to_string(&data).unwrap_or_else(|_| "{}".to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::date::Date;
    use crate::history::WorkoutRecord;

    #[test]
    fn round_trip() {
        let mut history = History::default();
        history.add(WorkoutRecord {
            date: Date::new(2026, 11, 30).expect("valid"),
            start_minute: 420,
            duration_secs: 480,
            active_secs: 360,
            exercises_done: 12,
            exercises_total: 12,
            rounds: 1,
            completed: true,
        });
        let settings = Settings {
            rest_secs: 15,
            ..Settings::default()
        };
        let blob = save(&settings, &history, &Outbox::default());
        let back = load(&blob).expect("loads");
        assert_eq!(back.settings, settings);
        assert_eq!(back.history, history);
        assert!(blob.contains("\"2026-11-30\""));
    }

    #[test]
    fn garbage_and_future_formats_are_errors() {
        assert!(load("not json").is_err());
        assert!(load(r#"{"version": 99}"#).is_err());
        assert_eq!(load("{}").expect("empty is fine").history.records.len(), 0);
    }
}
