//! Keeping the history in a player's account when the app runs on a site that has accounts
//! (Great Friends Games): the messages, and the rules for merging what the site has with what
//! this device has. Pure; `state/sync.rs` applies it to the running app and the browser shell
//! carries the messages (`Platform::send_sync`, `workout-web`). Off such a site nothing answers
//! and the app keeps everything on the device, as it always has.
//!
//! One message does everything: [`Request`] carries this device's unsent changes for one
//! account, and the [`Reply`] is that account's whole history and settings afterwards. The
//! site applies the changes only when the request names the account that is signed in, so a
//! browser two people share never puts one's workouts in the other's account.
//!
//! The account's copy is the truth. A device keeps a cached copy per account plus an
//! [`Outbox`] of what the site has not confirmed. A change is confirmed by the reply's
//! *content* (the added workout is there, the removed one is gone), never by the request
//! having been sent, so a lost request, a lost reply or a repeat all come out right.
//!
//! A workout is identified by its day and start minute, so the same workout reaching the
//! account twice is stored once. When one is stopped and another started within a minute, the
//! one with more exercises done is kept, here and on the site.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::date::Date;
use crate::history::{History, WorkoutRecord};
use crate::settings::Settings;

/// Most workouts one request adds; the rest follow in the next one.
pub const MAX_ADD: usize = 200;
/// Most workouts one request removes.
pub const MAX_REMOVE: usize = 1000;

/// What identifies a workout: its local day and start minute.
pub type Key = (Date, u32);

/// The key of a record.
pub fn key(record: &WorkoutRecord) -> Key {
    (record.date, record.start_minute)
}

/// Changes made on this device that the account has not confirmed.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Outbox {
    pub add: Vec<Key>,
    pub remove: Vec<Key>,
    /// The settings changed here.
    pub settings: bool,
}

impl Outbox {
    pub fn is_empty(&self) -> bool {
        self.add.is_empty() && self.remove.is_empty() && !self.settings
    }

    /// How many changes are waiting (the settings count as one).
    pub fn len(&self) -> usize {
        self.add.len() + self.remove.len() + usize::from(self.settings)
    }

    /// A workout was logged.
    pub fn added(&mut self, k: Key) {
        self.remove.retain(|r| *r != k);
        if !self.add.contains(&k) {
            self.add.push(k);
        }
    }

    /// Every workout in `history` was cleared. Only those are removed from the account: a
    /// workout another device adds before this is sent was never on the screen, so it stays.
    pub fn cleared(&mut self, history: &History) {
        self.add.clear();
        for k in history.records.iter().map(key) {
            if !self.remove.contains(&k) {
                self.remove.push(k);
            }
        }
    }
}

/// What the app sends.
#[derive(Debug, Serialize)]
pub struct Request {
    /// The account these changes belong to; `None` asks who is signed in and changes nothing.
    pub account: Option<String>,
    pub add: Vec<WorkoutRecord>,
    pub remove: Vec<Key>,
    pub settings: Option<Settings>,
}

impl Request {
    /// The next request for `account`.
    pub fn new(
        account: Option<&str>,
        history: &History,
        settings: &Settings,
        outbox: &Outbox,
    ) -> Self {
        let Some(account) = account else {
            return Self {
                account: None,
                add: Vec::new(),
                remove: Vec::new(),
                settings: None,
            };
        };
        Self {
            account: Some(account.to_string()),
            add: history
                .records
                .iter()
                .filter(|r| outbox.add.contains(&key(r)))
                .take(MAX_ADD)
                .cloned()
                .collect(),
            remove: outbox.remove.iter().take(MAX_REMOVE).copied().collect(),
            settings: outbox.settings.then(|| settings.clone()),
        }
    }
}

/// What the site answers.
#[derive(Debug, Deserialize)]
pub struct Reply {
    /// The signed-in account.
    pub account: String,
    pub workouts: Vec<WorkoutRecord>,
    /// `None` until a device first saves its settings to the account.
    #[serde(default)]
    pub settings: Option<Settings>,
}

/// Bring this device's copy of an account up to date with `reply`, keeping changes the reply
/// does not show yet.
pub fn merge(reply: Reply, history: &mut History, settings: &mut Settings, outbox: &mut Outbox) {
    let mut kept: BTreeMap<Key, WorkoutRecord> =
        reply.workouts.into_iter().map(|r| (key(&r), r)).collect();
    outbox.remove.retain(|k| kept.contains_key(k));
    for k in &outbox.remove {
        kept.remove(k);
    }
    // An unsent workout is confirmed when the site has it, or a fuller one from that minute.
    let mut waiting = Vec::new();
    for r in &history.records {
        let k = key(r);
        let fuller = |site: &WorkoutRecord| site.exercises_done >= r.exercises_done;
        if outbox.add.contains(&k) && !kept.get(&k).is_some_and(fuller) {
            kept.insert(k, r.clone());
            if !waiting.contains(&k) {
                waiting.push(k);
            }
        }
    }
    outbox.add = waiting;
    *history = History::default();
    for r in kept.into_values() {
        history.add(r);
    }

    match reply.settings.map(Settings::sanitized) {
        Some(theirs) if outbox.settings => outbox.settings = theirs != *settings,
        Some(theirs) => *settings = theirs,
        // The account has none yet: give it this device's.
        None => outbox.settings = true,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rec(day: u32, minute: u32) -> WorkoutRecord {
        WorkoutRecord {
            date: Date::new(2026, 12, day).expect("valid"),
            start_minute: minute,
            duration_secs: 480,
            active_secs: 360,
            exercises_done: 12,
            exercises_total: 12,
            rounds: 1,
            completed: true,
        }
    }

    fn history(records: &[WorkoutRecord]) -> History {
        let mut h = History::default();
        for r in records {
            h.add(r.clone());
        }
        h
    }

    fn reply(records: &[WorkoutRecord], settings: Option<Settings>) -> Reply {
        Reply {
            account: "a".into(),
            workouts: records.to_vec(),
            settings,
        }
    }

    #[test]
    fn a_guest_request_carries_nothing_of_the_guests() {
        let outbox = Outbox {
            add: vec![key(&rec(1, 420))],
            remove: vec![],
            settings: true,
        };
        let r = Request::new(
            None,
            &history(&[rec(1, 420)]),
            &Settings::default(),
            &outbox,
        );
        assert_eq!(
            serde_json::to_string(&r).expect("json"),
            r#"{"account":null,"add":[],"remove":[],"settings":null}"#
        );
    }

    #[test]
    fn requests_have_the_shape_the_site_reads() {
        let outbox = Outbox {
            add: vec![key(&rec(2, 430))],
            remove: vec![key(&rec(1, 420))],
            settings: false,
        };
        let r = Request::new(
            Some("a"),
            &history(&[rec(2, 430), rec(3, 1)]),
            &Settings::default(),
            &outbox,
        );
        assert_eq!(
            serde_json::to_string(&r).expect("json"),
            r#"{"account":"a","add":[{"date":"2026-12-02","start_minute":430,"duration_secs":480,"active_secs":360,"exercises_done":12,"exercises_total":12,"rounds":1,"completed":true}],"remove":[["2026-12-01",420]],"settings":null}"#
        );
    }

    #[test]
    fn a_workout_waits_until_the_account_shows_it() {
        let mut h = history(&[rec(1, 420), rec(2, 420)]);
        let mut s = Settings::default();
        let mut o = Outbox::default();
        o.added(key(&rec(2, 420)));
        // A reply from before it arrived: still shown, still waiting.
        merge(
            reply(&[rec(1, 420)], Some(s.clone())),
            &mut h,
            &mut s,
            &mut o,
        );
        assert_eq!(h.records.len(), 2);
        assert_eq!(o.len(), 1);
        merge(
            reply(&[rec(1, 420), rec(2, 420)], Some(s.clone())),
            &mut h,
            &mut s,
            &mut o,
        );
        assert_eq!(h.records.len(), 2);
        assert!(o.is_empty());
    }

    #[test]
    fn a_full_workout_is_not_lost_to_one_stopped_in_the_same_minute() {
        let stopped = WorkoutRecord {
            exercises_done: 1,
            completed: false,
            ..rec(1, 420)
        };
        let full = rec(1, 420);
        let mut h = history(&[stopped.clone(), full.clone()]);
        let (mut s, mut o) = (Settings::default(), Outbox::default());
        o.added(key(&full));
        // The site has only the stopped one so far.
        merge(reply(&[stopped], Some(s.clone())), &mut h, &mut s, &mut o);
        assert_eq!(h, history(std::slice::from_ref(&full)));
        assert_eq!(o.len(), 1);
        merge(
            reply(std::slice::from_ref(&full), Some(s.clone())),
            &mut h,
            &mut s,
            &mut o,
        );
        assert_eq!(h, history(&[full]));
        assert!(o.is_empty());
    }

    #[test]
    fn another_devices_changes_arrive_both_ways() {
        // This device cached the 1st; elsewhere it was cleared and the 5th was logged.
        let mut h = history(&[rec(1, 420)]);
        let (mut s, mut o) = (Settings::default(), Outbox::default());
        merge(
            reply(&[rec(5, 60)], Some(s.clone())),
            &mut h,
            &mut s,
            &mut o,
        );
        assert_eq!(h, history(&[rec(5, 60)]));
        assert!(o.is_empty());
    }

    #[test]
    fn clearing_removes_only_what_was_on_the_screen() {
        let mut h = history(&[rec(1, 420), rec(2, 420)]);
        let (mut s, mut o) = (Settings::default(), Outbox::default());
        o.added(key(&rec(2, 420)));
        o.cleared(&h);
        h = History::default();
        assert!(o.add.is_empty());
        // Another device logged the 3rd meanwhile, and the removal has not arrived.
        merge(
            reply(&[rec(1, 420), rec(3, 420)], Some(s.clone())),
            &mut h,
            &mut s,
            &mut o,
        );
        assert_eq!(h, history(&[rec(3, 420)]));
        assert_eq!(o.remove, [key(&rec(1, 420))]);
        merge(
            reply(&[rec(3, 420)], Some(s.clone())),
            &mut h,
            &mut s,
            &mut o,
        );
        assert!(o.is_empty());
    }

    #[test]
    fn unsent_settings_win_and_others_are_taken() {
        let theirs = Settings {
            rest_secs: 20,
            ..Settings::default()
        };
        let mine = Settings {
            rest_secs: 5,
            ..Settings::default()
        };
        let (mut h, mut s) = (History::default(), mine.clone());
        let mut o = Outbox {
            settings: true,
            ..Outbox::default()
        };
        merge(reply(&[], Some(theirs.clone())), &mut h, &mut s, &mut o);
        assert_eq!(s, mine);
        assert!(o.settings, "not confirmed yet");
        merge(reply(&[], Some(mine.clone())), &mut h, &mut s, &mut o);
        assert!(o.is_empty());
        merge(reply(&[], Some(theirs.clone())), &mut h, &mut s, &mut o);
        assert_eq!(s, theirs);
        // An account without settings is given these.
        merge(reply(&[], None), &mut h, &mut s, &mut o);
        assert!(o.settings);
    }

    #[test]
    fn a_long_history_goes_up_in_pieces() {
        let mut h = History::default();
        let mut o = Outbox::default();
        for m in 0..450 {
            h.add(rec(1, m));
            o.added(key(&rec(1, m)));
        }
        let mut site: Vec<WorkoutRecord> = Vec::new();
        let mut s = Settings::default();
        let mut requests = 0;
        while !o.is_empty() {
            let r = Request::new(Some("a"), &h, &s, &o);
            site.extend(r.add);
            merge(reply(&site, Some(s.clone())), &mut h, &mut s, &mut o);
            requests += 1;
            assert!(requests < 10);
        }
        assert_eq!((requests, site.len(), h.records.len()), (3, 450, 450));
    }
}
