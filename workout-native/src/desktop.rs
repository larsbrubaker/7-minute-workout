//! Local clock, per-user saves and the screen wake lock for the workout runner.
use crate::audio::{Audio, Cue};
use chrono::{Datelike, Timelike};
use std::{
    cell::RefCell,
    fs,
    io::{self, Write},
    path::{Path, PathBuf},
};
use workout_core::{date::Date, session::Beep, LocalNow, Platform, APP_TITLE};

pub struct Desktop {
    file: Option<PathBuf>,
    awake: RefCell<Option<keepawake::KeepAwake>>,
    audio: Audio,
    voice: RefCell<Option<String>>,
}

fn store(path: &Path, blob: &str) -> io::Result<()> {
    let dir = path.parent().ok_or(io::ErrorKind::InvalidInput)?;
    fs::create_dir_all(dir)?;
    let mut temp = tempfile::NamedTempFile::new_in(dir)?;
    temp.write_all(blob.as_bytes())?;
    temp.persist(path)?;
    Ok(())
}

impl Desktop {
    pub fn new() -> Self {
        Self {
            file: dirs::data_local_dir().map(|d| d.join("7MinuteWorkout/history.json")),
            awake: RefCell::default(),
            audio: Audio::new(),
            voice: RefCell::default(),
        }
    }
}

impl Platform for Desktop {
    fn now(&self) -> LocalNow {
        let n = chrono::Local::now();
        LocalNow {
            date: Date::new(n.year(), n.month(), n.day())
                .unwrap_or_else(|| Date::from_days_since_epoch(0)),
            minute: n.hour() * 60 + n.minute(),
        }
    }
    fn load(&self) -> Option<String> {
        fs::read_to_string(self.file.as_ref()?).ok()
    }
    fn save(&self, blob: &str) {
        if let Some(path) = &self.file {
            if let Err(e) = store(path, blob) {
                eprintln!("Could not save workout history: {e}");
            }
        }
    }
    fn random(&self) -> f64 {
        fastrand::f64()
    }
    fn keep_awake(&self, on: bool) {
        let mut lock = self.awake.borrow_mut();
        if !on {
            *lock = None;
        } else if lock.is_none() {
            *lock = keepawake::Builder::default()
                .app_name(APP_TITLE)
                .app_reverse_domain("io.github.larsbrubaker.workout")
                .reason("Workout in progress")
                .display(true)
                .create()
                .ok();
        }
    }
    fn speak(&self, text: &str, interrupt: bool) {
        self.play_clips(&[], text, interrupt);
    }
    fn use_system_voice(&self, name: Option<&str>) {
        self.voice.replace(name.map(String::from));
    }
    fn beep(&self, beep: Beep) {
        self.audio.send(Cue::Tone(beep));
    }
    fn hush(&self) {
        self.audio.send(Cue::Hush);
    }
    fn preload_clips(&self, urls: &[String]) {
        self.audio.send(Cue::Prepare(urls.to_vec()));
    }
    fn play_clips(&self, urls: &[String], text: &str, interrupt: bool) {
        if interrupt {
            self.hush();
        }
        self.audio.send(Cue::Play(
            urls.to_vec(),
            text.to_owned(),
            self.voice.borrow().clone(),
        ));
    }
}

#[test]
fn saves_replace_previous_session() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("app/history.json");
    store(&path, "previous session").unwrap();
    store(&path, "new").unwrap();
    assert_eq!(fs::read_to_string(path).unwrap(), "new");
}
