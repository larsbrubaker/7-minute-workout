//! # WebAssembly shell for 7-Minute Workout
//!
//! `agg-gui-web-shell` owns the canvas, the GPU surface, the frame loop and DOM input. This
//! crate supplies the browser half of `workout_core::Platform`:
//!
//! - **voice** — the Web Speech API (`speechSynthesis`) with the voice the user chose, or an
//!   English one picked once the browser has loaded its voices;
//! - **voice packs** — recordings from `voices/<pack>/` (indexed in `voices/index.json` by
//!   the Vite build), fetched and decoded with Web Audio and scheduled back to back, so a
//!   sentence made of several recordings plays without gaps;
//! - **beeps** — short Web Audio oscillator tones;
//! - **wake lock** — `navigator.wakeLock` (re-taken when the page becomes visible again);
//! - **storage** — the history and settings blob in `localStorage` under [`STORAGE_KEY`];
//! - **account** — on greatfriendsgames.com the site's own script joins the page and carries
//!   history to and from the player's account. This crate only dispatches and hears events on
//!   `window`: `gfg:workouts` (a request) and `gfg:signin` out, `gfg:ready` and
//!   `gfg:workouts-reply` in. Anywhere else nobody answers and nothing leaves the browser.
//!   Each account has its own saved copy, `<STORAGE_KEY>.account.<account>`;
//! - **clock** — the local date and minute from JavaScript's `Date`.
//!
//! The browser's voice list and the voices index arrive after start-up; the JavaScript side
//! calls back into Rust ([`sw_watch_voices`]) whenever either changes, and the callback hands
//! them to the `AppState`, which redraws the Voice settings.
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

use std::cell::RefCell;
use std::rc::Rc;

use agg_gui_web_shell::agg_gui::App;
use agg_gui_web_shell::{
    start, LocalStorageSettings, RedrawPolicy, SettingsStore, WebShellConfig, WebShellControl,
    WebShellError, WebShellHost,
};
use wasm_bindgen::prelude::*;
use workout_core::date::Date;
use workout_core::session::Beep;
use workout_core::voice::{SystemVoice, VoicePack};
use workout_core::{build_app, install_theme_and_fonts, AppState, LocalNow, Platform, APP_TITLE};

/// `id` of the canvas in `web/index.html`.
const CANVAS_ID: &str = "workout-canvas";

/// The `localStorage` key of the saved blob.
pub const STORAGE_KEY: &str = "seven-minute-workout.v1";

/// The `localStorage` key naming the account last signed in here.
const ACCOUNT_KEY: &str = "seven-minute-workout.account";

/// Where an account's saved blob lives.
fn account_storage(account: &str) -> LocalStorageSettings {
    LocalStorageSettings::new(format!("{STORAGE_KEY}.account.{account}"))
}

#[wasm_bindgen(inline_js = r#"
let unlocked = false;
let audio = null;
let voice = null;
let wantedVoice = null;
let lock = null;
let wantLock = false;
let watcher = null;
let voiceIndex = null;

// Voice-pack playback: decoded recordings by URL, the sources playing, and a promise chain
// so queued sentences play in order. `gen` moves on every interrupt; stale work checks it.
const buffers = new Map();
let playing = [];
let chain = Promise.resolve();
let gen = 0;
let nextAt = 0;

function notify() {
  if (watcher) { try { watcher(); } catch (e) {} }
}

function pickVoice() {
  try {
    const voices = window.speechSynthesis.getVoices();
    const wanted = wantedVoice && voices.find((v) => v.name === wantedVoice);
    if (wanted) { voice = wanted; return; }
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

function load(url) {
  let p = buffers.get(url);
  if (!p) {
    const a = ctx();
    if (!a) return Promise.resolve(null);
    p = fetch(encodeURI(url))
      .then((r) => (r.ok ? r.arrayBuffer() : Promise.reject(new Error(String(r.status)))))
      // The callback form: older Safari has no promise-returning decodeAudioData.
      .then((bytes) => new Promise((ok, fail) => a.decodeAudioData(bytes, ok, fail)))
      .catch(() => { buffers.delete(url); return null; });
    buffers.set(url, p);
  }
  return p;
}

function stopClips() {
  gen += 1;
  for (const s of playing) { try { s.stop(); } catch (e) {} }
  playing = [];
  nextAt = 0;
  chain = Promise.resolve();
}

function cancelSpeech() {
  if ('speechSynthesis' in window) window.speechSynthesis.cancel();
}

function speakNow(text) {
  if (!('speechSynthesis' in window)) return;
  const s = window.speechSynthesis;
  const u = new SpeechSynthesisUtterance(text);
  if (voice) { u.voice = voice; u.lang = voice.lang; } else { u.lang = 'en-US'; }
  u.rate = 1.05;
  u.pitch = 1.0;
  u.volume = 1.0;
  // Chrome sometimes stays paused after a cancel.
  if (s.paused) s.resume();
  s.speak(u);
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
    window.speechSynthesis.addEventListener?.('voiceschanged', () => { pickVoice(); notify(); });
  }
  document.addEventListener('visibilitychange', takeLock);
  fetch('voices/index.json', { cache: 'no-cache' })
    .then((r) => (r.ok ? r.text() : '{"packs":[]}'))
    .catch(() => '{"packs":[]}')
    .then((t) => { voiceIndex = t; notify(); });
}

export function sw_watch_voices(cb) {
  watcher = cb;
  notify();
}

export function sw_voice_index() {
  return voiceIndex;
}

export function sw_system_voices() {
  try {
    return window.speechSynthesis.getVoices().map((v) => v.name + '\t' + v.lang).join('\n');
  } catch (e) { return ''; }
}

export function sw_use_voice(name) {
  wantedVoice = name || null;
  if ('speechSynthesis' in window) pickVoice();
}

export function sw_speak(text, interrupt) {
  if (interrupt) { stopClips(); cancelSpeech(); }
  speakNow(text);
}

export function sw_play(list, text, interrupt) {
  if (interrupt) { stopClips(); cancelSpeech(); }
  const urls = list.split('\n').filter((u) => u.length > 0);
  const mine = gen;
  chain = chain.then(async () => {
    const bufs = await Promise.all(urls.map(load));
    if (mine !== gen) return;
    if (bufs.some((b) => !b)) { speakNow(text); return; }
    const a = ctx();
    if (!a) { speakNow(text); return; }
    let t = Math.max(a.currentTime + 0.02, nextAt);
    for (const b of bufs) {
      const src = a.createBufferSource();
      src.buffer = b;
      src.connect(a.destination);
      src.onended = () => { playing = playing.filter((s) => s !== src); };
      src.start(t);
      playing.push(src);
      t += b.duration;
    }
    nextAt = t;
  });
}

export function sw_preload(list) {
  for (const u of list.split('\n')) { if (u) load(u); }
}

export function sw_hush() {
  stopClips();
  cancelSpeech();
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

let siteThere = false;

export function sw_watch_site(ready, reply) {
  window.addEventListener('gfg:ready', () => { siteThere = true; ready(); });
  window.addEventListener('gfg:workouts-reply', (e) => {
    siteThere = true;
    const d = e.detail || {};
    reply(Number(d.status) || 0, String(d.body ?? ''));
  });
}

// Dispatched whether or not the site's script has loaded: it may have said it is ready before
// this module was here to hear it, and its reply is then the first sign of it.
export function sw_send_sync(request) {
  window.dispatchEvent(new CustomEvent('gfg:workouts', { detail: request }));
  return siteThere;
}

export function sw_sign_in() {
  window.dispatchEvent(new CustomEvent('gfg:signin'));
}

export function sw_forget(key) {
  try { window.localStorage.removeItem(key); } catch (e) {}
}

export function sw_random() {
  return Math.random();
}

export function sw_url_param(name) {
  try { return new URLSearchParams(window.location.search).get(name); }
  catch (e) { return null; }
}
"#)]
extern "C" {
    fn sw_install();
    fn sw_watch_voices(cb: &Closure<dyn FnMut()>);
    fn sw_voice_index() -> Option<String>;
    fn sw_system_voices() -> String;
    fn sw_use_voice(name: Option<String>);
    fn sw_speak(text: &str, interrupt: bool);
    fn sw_play(list: &str, text: &str, interrupt: bool);
    fn sw_preload(list: &str);
    fn sw_hush();
    fn sw_tone(freq: f64, ms: f64, volume: f64, delay_ms: f64, kind: &str);
    fn sw_keep_awake(on: bool);
    fn sw_now() -> f64;
    fn sw_watch_site(ready: &Closure<dyn FnMut()>, reply: &Closure<dyn FnMut(f64, String)>);
    fn sw_send_sync(request: &str) -> bool;
    fn sw_sign_in();
    fn sw_forget(key: &str);
    fn sw_random() -> f64;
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
    fn play_clips(&self, urls: &[String], text: &str, interrupt: bool) {
        sw_play(&urls.join("\n"), text, interrupt);
    }
    fn preload_clips(&self, urls: &[String]) {
        sw_preload(&urls.join("\n"));
    }
    fn use_system_voice(&self, name: Option<&str>) {
        sw_use_voice(name.map(str::to_string));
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
    fn random(&self) -> f64 {
        sw_random()
    }
    fn load_account(&self, account: &str) -> Option<String> {
        account_storage(account).load()
    }
    fn save_account(&self, account: &str, blob: &str) {
        let _ = account_storage(account).save(blob);
    }
    fn last_account(&self) -> Option<String> {
        LocalStorageSettings::new(ACCOUNT_KEY).load()
    }
    fn set_last_account(&self, account: Option<&str>) {
        match account {
            Some(account) => {
                let _ = LocalStorageSettings::new(ACCOUNT_KEY).save(account);
            }
            None => sw_forget(ACCOUNT_KEY),
        }
    }
    fn send_sync(&self, request: &str) -> bool {
        sw_send_sync(request)
    }
    fn open_sign_in(&self) {
        sw_sign_in();
    }
}

/// Hand the browser's voices and the voices index to `state` whenever either changes.
fn watch_voices(state: &AppState) {
    let state = state.clone();
    let seen_index: RefCell<Option<String>> = RefCell::new(None);
    let seen_voices: RefCell<String> = RefCell::new(String::new());
    let cb = Closure::<dyn FnMut()>::new(move || {
        let voices = sw_system_voices();
        if *seen_voices.borrow() != voices {
            let list = voices
                .lines()
                .filter_map(|l| l.split_once('\t'))
                .map(|(name, lang)| SystemVoice {
                    name: name.to_string(),
                    lang: lang.to_string(),
                })
                .collect();
            state.set_system_voices(list);
            *seen_voices.borrow_mut() = voices;
        }
        if let Some(index) = sw_voice_index() {
            if seen_index.borrow().as_deref() != Some(index.as_str()) {
                state.set_voice_packs(VoicePack::parse_index(&index));
                *seen_index.borrow_mut() = Some(index);
            }
        }
    });
    sw_watch_voices(&cb);
    // Lives as long as the page.
    cb.forget();
}

/// Keep `state` in step with the player's account, if a site with accounts is there.
fn watch_site(state: &AppState) {
    let s = state.clone();
    let ready = Closure::<dyn FnMut()>::new(move || s.site_ready());
    let s = state.clone();
    let reply = Closure::<dyn FnMut(f64, String)>::new(move |status: f64, body: String| {
        s.site_replied(status as u16, &body);
    });
    sw_watch_site(&ready, &reply);
    // They live as long as the page.
    ready.forget();
    reply.forget();
    state.site_ready();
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
        watch_voices(&state);
        watch_site(&state);
        Ok((build_app(&state, &fonts), Host { state }))
    })
    .map_err(|err| JsValue::from_str(&err.to_string()))
}
