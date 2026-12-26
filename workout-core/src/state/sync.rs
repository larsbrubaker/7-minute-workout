//! `AppState`, the account: on a site with accounts, whose history this is and keeping it the
//! same there and here (`crate::sync` has the rules and the messages).
//!
//! The device keeps one saved copy per account and one for a guest. Signing in moves the
//! guest's workouts into the account (once); signing out shows the guest's copy again, so the
//! next person at this browser does not see them. Without a connection the last account's
//! copy is used, and its unsent changes go up when the site answers again.
//!
//! One request is on its way at a time, because two could arrive in the other order.

use std::time::Duration;

use web_time::Instant;

use super::{AppState, Inner};
use crate::history::History;
use crate::persist::{self, SaveData};
use crate::sync::{self, Outbox, Reply, Request};

/// A request unanswered for this long is given up on.
const GIVE_UP: Duration = Duration::from_secs(30);

/// Where the history is kept, for the screens to say.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Keeping {
    /// On this device; no site with accounts answered.
    #[default]
    Device,
    /// On this device, and signing in would keep it in an account.
    Guest,
    /// In the player's account.
    Account,
    /// In the player's account, except this many changes the site has not taken yet.
    Waiting(usize),
}

/// The account half of the state.
#[derive(Default)]
pub(super) struct AccountState {
    /// Whose history this is; `None` for a guest or off the site.
    pub(super) account: Option<String>,
    pub(super) outbox: Outbox,
    /// The site has answered, so there is one.
    answered: bool,
    in_flight: Option<Instant>,
    /// Something changed while a request was on its way.
    again: bool,
}

impl AccountState {
    /// As saved on this device, before the site has said who is signed in.
    pub(super) fn saved(account: Option<String>, outbox: Outbox) -> Self {
        Self {
            account,
            outbox,
            ..Self::default()
        }
    }
}

impl AppState {
    /// Where the history is kept.
    pub fn keeping(&self) -> Keeping {
        let inner = self.inner.borrow();
        let a = &inner.account;
        match (&a.account, a.outbox.len()) {
            (Some(_), 0) => Keeping::Account,
            (Some(_), n) => Keeping::Waiting(n),
            (None, _) if a.answered => Keeping::Guest,
            (None, _) => Keeping::Device,
        }
    }

    /// Open the site's sign-in page.
    pub fn sign_in(&self) {
        self.platform.open_sign_in();
    }

    /// The site is there (it loaded, the connection came back, the page was opened again):
    /// send what is waiting and fetch what other devices did.
    pub fn site_ready(&self) {
        self.sync();
    }

    /// Send the next request, or remember to once the one on its way is answered.
    pub(super) fn sync(&self) {
        let request = {
            let mut inner = self.inner.borrow_mut();
            if inner.demo {
                return;
            }
            let now = Instant::now();
            if inner
                .account
                .in_flight
                .is_some_and(|at| now.saturating_duration_since(at) < GIVE_UP)
            {
                inner.account.again = true;
                return;
            }
            inner.account.again = false;
            Request::new(
                inner.account.account.as_deref(),
                &inner.history,
                &inner.settings,
                &inner.account.outbox,
            )
        };
        // Serializing plain data cannot fail; without a message there is nothing to send.
        let Ok(message) = serde_json::to_string(&request) else {
            return;
        };
        if self.platform.send_sync(&message) {
            self.inner.borrow_mut().account.in_flight = Some(Instant::now());
        }
    }

    /// The site's answer to a request: its HTTP status (0 when it could not be reached) and
    /// body.
    pub fn site_replied(&self, status: u16, body: &str) {
        let again = {
            let mut inner = self.inner.borrow_mut();
            if inner.demo {
                return;
            }
            inner.account.in_flight = None;
            std::mem::take(&mut inner.account.again)
        };
        let more = match status {
            200 => match serde_json::from_str::<Reply>(body) {
                Ok(reply) => self.take_reply(reply),
                Err(_) => false,
            },
            401 => {
                self.signed_out();
                false
            }
            // Unreachable or refused: everything stays queued for the next `site_ready`.
            _ => false,
        };
        if more || again {
            self.sync();
        }
    }

    /// Take a reply in; returns whether there is more to send now.
    fn take_reply(&self, reply: Reply) -> bool {
        let switched = self.inner.borrow().account.account.as_deref() != Some(&reply.account);
        if switched {
            self.switch_to(&reply.account);
        }
        let (more, settings_changed) = {
            let mut guard = self.inner.borrow_mut();
            let inner: &mut Inner = &mut guard;
            inner.account.answered = true;
            let before = (inner.history.clone(), inner.settings.clone());
            let waiting = inner.account.outbox.len();
            sync::merge(
                reply,
                &mut inner.history,
                &mut inner.settings,
                &mut inner.account.outbox,
            );
            let left = inner.account.outbox.len();
            if switched || before != (inner.history.clone(), inner.settings.clone()) {
                Self::bump_screen(inner);
            } else if waiting != left {
                Self::bump_detail(inner);
            }
            // Only progress (or an account just opened) sends again at once: changes the site
            // does not take must not make a loop of requests.
            (
                left > 0 && (switched || left != waiting),
                before.1 != inner.settings,
            )
        };
        if settings_changed || switched {
            self.apply_coach();
        }
        self.save();
        more
    }

    /// Show `account`'s copy on this device, moving a guest's workouts into it.
    fn switch_to(&self, account: &str) {
        let saved = self
            .platform
            .load_account(account)
            .and_then(|blob| persist::load(&blob).ok());
        let guest = {
            let mut guard = self.inner.borrow_mut();
            let inner: &mut Inner = &mut guard;
            let was_guest = inner.account.account.is_none();
            let first_time = saved.is_none();
            let before = SaveData {
                settings: inner.settings.clone(),
                history: std::mem::take(&mut inner.history),
                ..SaveData::default()
            };
            let saved = saved.unwrap_or_default();
            inner.history = saved.history;
            inner.account.outbox = saved.outbox;
            // A guest's settings stay until the account's arrive with the reply being taken in.
            if !(was_guest && first_time) {
                inner.settings = saved.settings;
            }
            inner.account.account = Some(account.to_string());
            inner.routine_undo.clear();
            // Data that could not be read stays where it is.
            let readable = inner.can_save;
            inner.can_save = true;
            inner.load_error = None;
            if was_guest && readable {
                for r in &before.history.records {
                    let k = sync::key(r);
                    if !inner.history.records.iter().any(|h| sync::key(h) == k) {
                        inner.history.add(r.clone());
                    }
                    inner.account.outbox.added(k);
                }
                (!before.history.records.is_empty()).then_some(before.settings)
            } else {
                None
            }
        };
        // The account's copy first: a crash between the two repeats the move, which is harmless.
        self.save();
        if let Some(settings) = guest {
            self.platform.save(&persist::save(
                &settings,
                &History::default(),
                &Outbox::default(),
            ));
        }
        self.platform.set_last_account(Some(account));
    }

    /// Nobody is signed in: show the guest's copy. The account's stays saved, unsent changes
    /// included, for when they sign in again.
    fn signed_out(&self) {
        let had_account = {
            let mut inner = self.inner.borrow_mut();
            let first = !std::mem::replace(&mut inner.account.answered, true);
            if first {
                Self::bump_detail(&mut inner);
            }
            inner.account.account.is_some()
        };
        if !had_account {
            return;
        }
        self.platform.set_last_account(None);
        let (data, error) = super::load_or_default(self.platform.load());
        {
            let mut inner = self.inner.borrow_mut();
            inner.account.account = None;
            inner.account.outbox = Outbox::default();
            inner.settings = data.settings;
            inner.history = data.history;
            inner.can_save = error.is_none();
            inner.load_error = error;
            inner.routine_undo.clear();
            Self::bump_screen(&mut inner);
        }
        self.apply_coach();
    }
}

#[cfg(test)]
mod tests {
    use std::rc::Rc;

    use super::*;
    use crate::date::Date;
    use crate::history::WorkoutRecord;
    use crate::platform::RecordingPlatform;
    use crate::settings::Settings;

    fn rec(day: u32) -> WorkoutRecord {
        WorkoutRecord {
            date: Date::new(2026, 11, day).expect("valid"),
            start_minute: 420,
            duration_secs: 480,
            active_secs: 360,
            exercises_done: 12,
            exercises_total: 12,
            rounds: 1,
            completed: true,
        }
    }

    fn platform_with(records: &[WorkoutRecord]) -> Rc<RecordingPlatform> {
        let p = Rc::new(RecordingPlatform::new(
            Date::new(2026, 11, 30).expect("valid"),
        ));
        p.site.set(true);
        if !records.is_empty() {
            let mut h = History::default();
            for r in records {
                h.add(r.clone());
            }
            *p.blob.borrow_mut() =
                Some(persist::save(&Settings::default(), &h, &Outbox::default()));
        }
        p
    }

    /// A stand-in for the site's rules: answers the last request for the signed-in `account`.
    fn answer(
        state: &AppState,
        p: &RecordingPlatform,
        account: &str,
        site: &mut Vec<WorkoutRecord>,
    ) {
        let request = p.sent.borrow().last().cloned().expect("a request was sent");
        let request: serde_json::Value = serde_json::from_str(&request).expect("json");
        if request["account"] == account {
            let add: Vec<WorkoutRecord> =
                serde_json::from_value(request["add"].clone()).expect("workouts");
            let remove: Vec<sync::Key> =
                serde_json::from_value(request["remove"].clone()).expect("keys");
            site.retain(|r| !remove.contains(&sync::key(r)));
            site.extend(add);
        }
        let reply = serde_json::json!({
            "account": account, "workouts": site,
            "settings": Settings::default(), "applied": true,
        });
        state.site_replied(200, &reply.to_string());
    }

    #[test]
    fn signing_in_moves_the_guests_workouts_into_the_account_once() {
        let p = platform_with(&[rec(1), rec(2)]);
        let state = AppState::new(p.clone());
        state.site_ready();
        assert!(p.sent.borrow()[0].contains(r#""account":null,"add":[]"#));
        let mut site = vec![rec(5)];
        answer(&state, &p, "ann", &mut site);
        assert_eq!(state.stats().workouts, 3);
        assert_eq!(state.keeping(), Keeping::Waiting(2));
        // The next request went out by itself and the account now has all three.
        answer(&state, &p, "ann", &mut site);
        assert_eq!(site.len(), 3);
        assert_eq!(state.keeping(), Keeping::Account);
        let guest = persist::load(&p.blob.borrow().clone().expect("saved")).expect("reads");
        assert!(guest.history.records.is_empty(), "moved, not copied");
        assert_eq!(p.sent.borrow().len(), 2, "nothing left to send");
    }

    #[test]
    fn one_persons_workouts_never_reach_anothers_account() {
        let p = platform_with(&[rec(1)]);
        let state = AppState::new(p.clone());
        state.site_ready();
        let mut ann = Vec::new();
        answer(&state, &p, "ann", &mut ann);
        // Ann's workout is still unsent when Bob signs in at the same browser.
        let mut bob = Vec::new();
        answer(&state, &p, "bob", &mut bob);
        assert_eq!(state.stats().workouts, 0);
        state.site_ready();
        answer(&state, &p, "bob", &mut bob);
        assert!(bob.is_empty());
        // Ann comes back: hers was kept, and goes to her.
        state.site_ready();
        answer(&state, &p, "ann", &mut ann);
        answer(&state, &p, "ann", &mut ann);
        assert_eq!(ann.len(), 1);
        assert_eq!(state.stats().workouts, 1);
    }

    #[test]
    fn signing_out_hides_the_history_and_signing_in_brings_it_back() {
        let p = platform_with(&[rec(1)]);
        let state = AppState::new(p.clone());
        state.site_ready();
        let mut ann = Vec::new();
        answer(&state, &p, "ann", &mut ann);
        answer(&state, &p, "ann", &mut ann);
        state.site_ready();
        state.site_replied(401, "{}");
        assert_eq!(state.stats().workouts, 0);
        assert_eq!(state.keeping(), Keeping::Guest);
        assert!(p.last.borrow().is_none());
        state.site_ready();
        answer(&state, &p, "ann", &mut ann);
        assert_eq!(state.stats().workouts, 1);
        assert_eq!(ann.len(), 1);
    }

    #[test]
    fn offline_changes_wait_across_a_reload() {
        let p = platform_with(&[]);
        let state = AppState::new(p.clone());
        state.site_ready();
        let mut ann = vec![rec(1), rec(2)];
        answer(&state, &p, "ann", &mut ann);
        state.clear_history_tapped();
        state.clear_history_tapped();
        state.site_replied(0, "");
        assert_eq!(state.keeping(), Keeping::Waiting(2));
        // The page is closed and opened again, still offline.
        let state = AppState::new(p.clone());
        assert_eq!(state.stats().workouts, 0);
        assert_eq!(state.keeping(), Keeping::Waiting(2));
        state.site_ready();
        answer(&state, &p, "ann", &mut ann);
        assert!(ann.is_empty());
        assert_eq!(state.keeping(), Keeping::Account);
    }

    #[test]
    fn one_request_at_a_time_and_a_refusal_is_not_hammered() {
        let p = platform_with(&[]);
        let state = AppState::new(p.clone());
        state.site_ready();
        let mut ann = Vec::new();
        answer(&state, &p, "ann", &mut ann);
        let sent = p.sent.borrow().len();
        state.update_settings(|s| s.rest_secs = 15);
        state.update_settings(|s| s.rest_secs = 20);
        assert_eq!(p.sent.borrow().len(), sent + 1);
        state.site_replied(500, "");
        assert_eq!(p.sent.borrow().len(), sent + 2, "the later change");
        state.site_replied(500, "");
        assert_eq!(p.sent.borrow().len(), sent + 2);
        assert_eq!(state.settings().rest_secs, 20);
    }

    #[test]
    fn unreadable_guest_data_is_left_alone_by_signing_in() {
        let p = platform_with(&[]);
        *p.blob.borrow_mut() = Some("{corrupt".into());
        let state = AppState::new(p.clone());
        state.site_ready();
        answer(&state, &p, "ann", &mut vec![rec(3)]);
        assert_eq!(state.stats().workouts, 1);
        assert_eq!(p.blob.borrow().as_deref(), Some("{corrupt"));
    }

    #[test]
    fn off_the_site_nothing_changes() {
        let p = platform_with(&[rec(1)]);
        p.site.set(false);
        let state = AppState::new(p.clone());
        state.site_ready();
        assert_eq!(state.keeping(), Keeping::Device);
        assert_eq!(state.stats().workouts, 1);
    }

    #[test]
    fn the_demo_never_talks_to_the_site() {
        let p = platform_with(&[]);
        let state = AppState::new(p.clone());
        state.use_demo_history();
        state.site_ready();
        state.site_replied(200, r#"{"account":"ann","workouts":[]}"#);
        assert!(p.sent.borrow().is_empty());
        assert!(state.stats().workouts > 10);
    }
}
