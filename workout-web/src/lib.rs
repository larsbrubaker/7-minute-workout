//! # WebAssembly shell for 7-Minute Workout
//!
//! `agg-gui-web-shell` owns the canvas, the GPU surface, the frame loop and DOM input. This
//! crate supplies the browser half of `workout_core::Platform`:
//!
//! - **voice** — the Web Speech API (`speechSynthesis`), with an English voice picked once
//!   the browser has loaded its voices;
//! - **beeps** — short Web Audio oscillator tones;
//! - **wake lock** — `navigator.wakeLock` (re-taken when the page becomes visible again);
//! - **storage** — the history and settings blob in `localStorage` under [`STORAGE_KEY`];
//! - **clock** — the local date and minute from JavaScript's `Date`.
//!
//! Mobile browsers only allow speech and audio after a user gesture, and the shell handles a
//! tap in its animation-frame tick, not inside the DOM event. So [`sw_install`] (below) adds
//! capture-phase `pointerdown` / `touchend` / `keydown` listeners that, on the first gesture,
//! speak an empty utterance and resume the audio context: from then on the coach can talk.
//!
//! `?demo` in the page URL shows a made-up month of history (and saves nothing), for trying
//! the History screen and for screenshots. When the page is hidden (phone locked, tab
//! switched) a running workout pauses, since the frame loop that drives its clock stops.
//!
//! On native targets the crate is empty (a workspace member only so fmt and clippy cover it).

#![cfg(target_arch = "wasm32")]

use std::rc::Rc;

use agg_gui_web_shell::agg_gui::App;
use agg_gui_web_shell::{
    start, LocalStorageSettings, RedrawPolicy, SettingsStore, WebShellConfig, WebShellControl,
    WebShellError, WebShellHost,
};
use wasm_bindgen::prelude::*;
use workout_core::date::Date;
use workout_core::session::Beep;
use workout_core::{build_app, install_theme_and_fonts, AppState, LocalNow, Platform, APP_TITLE};

/// `id` of the canvas in `web/index.html`.
const CANVAS_ID: &str = "workout-canvas";

/// The `localStorage` key of the saved blob.
pub const STORAGE_KEY: &str = "seven-minute-workout.v1";

#[wasm_bindgen(inline_js = r#"
let unlocked = false;
let audio = null;
let voice = null;
let lock = null;
let wantLock = false;

function pickVoice() {
  try {
    const voices = window.speechSynthesis.getVoices();
    const en = voices.filter((v) => /^en/i.test(v.lang));
    const preferred = /Samantha|Google US English|Aria|Jenny|Ava|Allison|Natural/i;
    voice = en.find((v) => preferred.test(v.name) && v.localService !== false)
      || en.find((v) => preferred.test(v.name))
      || en.find((v) => /en[-_]US/i.test(v.lang))
      || en[0] || null;
  } catch (e) { voice = null; }
}

function ctx() {
  if (!audio) {
    const AC = window.AudioContext || window.webkitAudioContext;
    if (!AC) return null;
    try { audio = new AC(); } catch (e) { return null; }
  }
  if (audio.state === 'suspended') { audio.resume().catch(() => {}); }
  return audio;
}

function takeLock() {
  if (!wantLock || lock || !navigator.wakeLock || document.visibilityState !== 'visible') return;
  navigator.wakeLock.request('screen').then((l) => {
    lock = l;
    l.addEventListener('release', () => { lock = null; });
  }).catch(() => {});
}

export function sw_install() {
  const unlock = () => {
    if (unlocked) return;
    unlocked = true;
    ctx();
    try {
      const u = new SpeechSynthesisUtterance(' ');
      u.volume = 0;
      window.speechSynthesis.speak(u);
    } catch (e) {}
  };
  for (const t of ['pointerdown', 'touchend', 'keydown', 'click']) {
    window.addEventListener(t, unlock, { capture: true, passive: true });
  }
  if ('speechSynthesis' in window) {
    pickVoice();
    window.speechSynthesis.addEventListener?.('voiceschanged', pickVoice);
  }
  document.addEventListener('visibilitychange', takeLock);
}

export function sw_speak(text, interrupt) {
  if (!('speechSynthesis' in window)) return;
  const s = window.speechSynthesis;
  if (interrupt) s.cancel();
  const u = new SpeechSynthesisUtterance(text);
  if (voice) { u.voice = voice; u.lang = voice.lang; } else { u.lang = 'en-US'; }
  u.rate = 1.05;
  u.pitch = 1.0;
  u.volume = 1.0;
  // Chrome sometimes stays paused after a cancel.
  if (s.paused) s.resume();
  s.speak(u);
}

export function sw_hush() {
  if ('speechSynthesis' in window) window.speechSynthesis.cancel();
}

export function sw_tone(freq, ms, volume, delay_ms, type) {
  const a = ctx();
  if (!a) return;
  const t0 = a.currentTime + delay_ms / 1000;
  const o = a.createOscillator();
  const g = a.createGain();
  o.type = type;
  o.frequency.setValueAtTime(freq, t0);
  g.gain.setValueAtTime(0.0001, t0);
  g.gain.exponentialRampToValueAtTime(volume, t0 + 0.012);
  g.gain.exponentialRampToValueAtTime(0.0001, t0 + ms / 1000);
  o.connect(g);
  g.connect(a.destination);
  o.start(t0);
  o.stop(t0 + ms / 1000 + 0.05);
}

export function sw_keep_awake(on) {
  wantLock = on;
  if (on) { takeLock(); }
  else if (lock) { lock.release().catch(() => {}); lock = null; }
}

export function sw_now() {
  const d = new Date();
  return d.getFullYear() * 1e8 + (d.getMonth() + 1) * 1e6 + d.getDate() * 1e4
    + d.getHours() * 60 + d.getMinutes();
}

export function sw_url_param(name) {
  try { return new URLSearchParams(window.location.search).get(name); }
  catch (e) { return null; }
}
"#)]
extern "C" {
    fn sw_install();
    fn sw_speak(text: &str, interrupt: bool);
    fn sw_hush();
    fn sw_tone(freq: f64, ms: f64, volume: f64, delay_ms: f64, kind: &str);
    fn sw_keep_awake(on: bool);
    fn sw_now() -> f64;
    fn sw_url_param(name: &str) -> Option<String>;
}

/// The browser's `Platform`.
struct WebPlatform {
    storage: LocalStorageSettings,
}

impl Platform for WebPlatform {
    fn speak(&self, text: &str, interrupt: bool) {
        sw_speak(text, interrupt);
    }
    fn hush(&self) {
        sw_hush();
    }
    fn beep(&self, beep: Beep) {
        match beep {
            Beep::Tick => sw_tone(880.0, 140.0, 0.25, 0.0, "sine"),
            Beep::Go => sw_tone(1320.0, 420.0, 0.3, 0.0, "triangle"),
            Beep::Stop => sw_tone(520.0, 380.0, 0.28, 0.0, "triangle"),
            Beep::Fanfare => {
                for (i, f) in [784.0, 988.0, 1175.0, 1568.0].iter().enumerate() {
                    let long = if i == 3 { 600.0 } else { 160.0 };
                    sw_tone(*f, long, 0.28, i as f64 * 140.0, "triangle");
                }
            }
        }
    }
    fn keep_awake(&self, on: bool) {
        sw_keep_awake(on);
    }
    fn now(&self) -> LocalNow {
        let n = sw_now() as i64;
        let year = (n / 100_000_000) as i32;
        let month = (n / 1_000_000 % 100) as u32;
        let day = (n / 10_000 % 100) as u32;
        let minute = (n % 10_000) as u32;
        let date = Date::new(year, month, day).unwrap_or_else(|| Date::from_days_since_epoch(0));
        LocalNow { date, minute }
    }
    fn load(&self) -> Option<String> {
        self.storage.load()
    }
    fn save(&self, blob: &str) {
        // A full or blocked storage (private mode) just means nothing is kept.
        let _ = self.storage.save(blob);
    }
}

/// Pauses a running workout when the page goes to the background.
struct Host {
    state: AppState,
}

impl WebShellHost for Host {
    fn on_page_hide(&mut self, _app: &mut App) {
        self.state.pause_for_background();
    }

    fn on_idle(&mut self, _app: &mut App, _control: &mut WebShellControl<'_>) {}
}

#[wasm_bindgen(start)]
pub fn main() -> Result<(), JsValue> {
    sw_install();
    let config = WebShellConfig::new(CANVAS_ID)
        .with_app_name(APP_TITLE)
        .with_device_label("workout-web")
        .with_redraw_policy(RedrawPolicy::Reactive);
    start(config, |init| {
        let fonts = install_theme_and_fonts(init.device_scale()).map_err(WebShellError::app)?;
        let platform = Rc::new(WebPlatform {
            storage: LocalStorageSettings::new(STORAGE_KEY),
        });
        let state = AppState::new(platform);
        if sw_url_param("demo").is_some() {
            state.use_demo_history();
        }
        Ok((build_app(&state, &fonts), Host { state }))
    })
    .map_err(|err| JsValue::from_str(&err.to_string()))
}
