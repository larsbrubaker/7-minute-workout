//! A running workout: walks the [`Plan`] in real time and says what the coach should say and
//! when to beep, as [`Cue`]s.
//!
//! The session owns no clock: [`Session::advance`] takes the seconds since the last call (the
//! workout view passes frame deltas), so the whole timeline, cues included, is unit-tested by
//! feeding it time. `state.rs` turns the cues into calls on the `Platform` (speech synthesis,
//! a recorded voice pack, Web Audio beeps), honouring the voice and beep settings.
//!
//! Each spoken cue is a [`voice::Utterance`]: the sentence for speech synthesis plus the same
//! words as voice-pack phrases (line keys from [`voice::LINES`], each about the exercise on
//! screen so a pack can record its own take for that exercise).
//!
//! What the coach says:
//! - get ready: "Get ready. First up: jumping jacks."
//! - each exercise start: a start beep and "Begin!" (with the name when there was no rest
//!   announcing it);
//! - halfway: "Switch sides" for one-sided exercises, otherwise "Halfway there";
//! - "Ten seconds left" in exercises of 40 s or more;
//!
//! The countdown words, "Halfway there", "Ten seconds left" and the encouragement each have
//! their own switch (`plan::Calls`); "Switch sides", the exercise names and "Begin!" are always
//! said, since a workout needs them.
//! - with Encouragement on, a cheer two-thirds of the way through each exercise of 20 s or
//!   more (and a quarter of the way in at 40 s or more), and "Last one!" as the final exercise
//!   starts;
//! - the last three seconds of every segment: a tick and "3", "2", "1";
//! - each rest: a stop beep and "Rest. Next up: wall sit." ("Round one done…" between rounds);
//! - the end: a fanfare and "Workout complete! Great job."

use crate::exercises::{Exercise, ExerciseId};
use crate::plan::{Plan, Segment, SegmentKind};
use crate::voice::{self, Phrase, Utterance};

/// A sound the shell plays.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Beep {
    /// A countdown tick (3, 2, 1).
    Tick,
    /// An exercise starts.
    Go,
    /// An exercise ends; rest begins.
    Stop,
    /// The workout is done.
    Fanfare,
}

/// One thing the coach does.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Cue {
    /// Say `utterance`; `interrupt` cuts off whatever is still being said (countdowns must
    /// land on their second).
    Say {
        utterance: Utterance,
        interrupt: bool,
    },
    Beep(Beep),
    /// Stop talking (pause).
    Hush,
}

/// Say `text`, recorded as `phrases`.
fn say(text: impl Into<String>, phrases: Vec<Phrase>, interrupt: bool) -> Cue {
    Cue::Say {
        utterance: Utterance::new(text, phrases),
        interrupt,
    }
}

/// Say general line `key` (its script text) about `ex`.
fn say_line(key: &'static str, ex: ExerciseId, interrupt: bool) -> Cue {
    let text = voice::line_by_key(key).map_or(key, |l| l.text);
    say(text, vec![Phrase::about(key, ex)], interrupt)
}

/// What the device voice says for a cheer (a voice pack plays its own `encourage` takes).
pub const ENCOURAGEMENTS: [&str; 12] = [
    "You've got this!",
    "Keep it up, looking strong!",
    "Breathe. You're doing great.",
    "Stay with it!",
    "Nice form. Keep going!",
    "Push through, almost there!",
    "That's the way!",
    "Strong work!",
    "You're tougher than this exercise.",
    "Keep moving, you're crushing it!",
    "Every second counts!",
    "Look at you go!",
];

/// The voice-pack key of a countdown number.
fn count_key(n: u32) -> &'static str {
    match n {
        3 => "three",
        2 => "two",
        _ => "one",
    }
}

/// Spoken form of a small number.
pub fn number_word(n: u32) -> &'static str {
    const WORDS: [&str; 11] = [
        "zero", "one", "two", "three", "four", "five", "six", "seven", "eight", "nine", "ten",
    ];
    WORDS.get(n as usize).copied().unwrap_or("many")
}

/// See the module docs.
#[derive(Clone, Debug)]
pub struct Session {
    plan: Plan,
    seg: usize,
    elapsed: f64,
    paused: bool,
    finished: bool,
    /// Per segment: an exercise that ran to its end.
    completed: Vec<bool>,
    active_secs: f64,
    total_secs: f64,
}

impl Session {
    /// A session at the start of `plan`, with the cues of its first segment.
    pub fn start(plan: Plan) -> (Self, Vec<Cue>) {
        let completed = vec![false; plan.segments.len()];
        let session = Self {
            plan,
            seg: 0,
            elapsed: 0.0,
            paused: false,
            finished: false,
            completed,
            active_secs: 0.0,
            total_secs: 0.0,
        };
        let cues = session.enter_cues(false);
        (session, cues)
    }

    pub fn plan(&self) -> &Plan {
        &self.plan
    }
    pub fn segment_index(&self) -> usize {
        self.seg
    }
    pub fn segment(&self) -> &Segment {
        &self.plan.segments[self.seg]
    }
    /// The exercise on screen: the current one, or the one coming up.
    pub fn featured(&self) -> &'static Exercise {
        self.segment().featured()
    }
    pub fn is_paused(&self) -> bool {
        self.paused
    }
    pub fn is_finished(&self) -> bool {
        self.finished
    }
    /// Seconds into the current segment.
    pub fn elapsed(&self) -> f64 {
        self.elapsed
    }
    /// Seconds into the featured exercise's motion: the exercise's own clock while it runs, so
    /// the figure starts moving when the timer does and freezes on pause; 0 (its starting pose)
    /// while getting ready or resting, so it waits instead of demonstrating ahead of time.
    pub fn figure_time(&self) -> f64 {
        if self.segment().is_exercise() {
            self.elapsed
        } else {
            0.0
        }
    }
    /// Seconds left in the current segment.
    pub fn remaining(&self) -> f64 {
        (self.segment().duration - self.elapsed).max(0.0)
    }
    /// 0..1 through the current segment.
    pub fn fraction(&self) -> f64 {
        let d = self.segment().duration;
        if d > 0.0 {
            (self.elapsed / d).clamp(0.0, 1.0)
        } else {
            1.0
        }
    }
    /// Seconds left in the whole workout.
    pub fn total_remaining(&self) -> f64 {
        self.plan.total_secs() - self.plan.start_of(self.seg) - self.elapsed
    }
    /// 0..1 through the whole workout.
    pub fn overall_fraction(&self) -> f64 {
        let total = self.plan.total_secs();
        if total > 0.0 {
            ((self.plan.start_of(self.seg) + self.elapsed) / total).clamp(0.0, 1.0)
        } else {
            1.0
        }
    }
    /// 1-based number of the exercise on screen among all of the workout's exercises.
    pub fn exercise_number(&self) -> usize {
        self.plan.exercises_before(self.seg) + 1
    }
    /// Exercises run to their end.
    pub fn exercises_done(&self) -> usize {
        self.completed.iter().filter(|&&c| c).count()
    }
    /// Whether segment `i` was an exercise that ran to its end.
    pub fn segment_completed(&self, i: usize) -> bool {
        self.completed.get(i).copied().unwrap_or(false)
    }
    /// Seconds spent in exercise segments.
    pub fn active_secs(&self) -> f64 {
        self.active_secs
    }
    /// Seconds the session has run (pauses excluded).
    pub fn total_secs(&self) -> f64 {
        self.total_secs
    }

    /// Pause or resume.
    pub fn toggle_pause(&mut self) -> Vec<Cue> {
        if self.finished {
            return Vec::new();
        }
        self.paused = !self.paused;
        if self.paused {
            vec![Cue::Hush]
        } else {
            vec![say_line("resume", self.featured().id, true)]
        }
    }

    /// Pause (no-op when already paused or finished). Returns whether it paused.
    pub fn pause(&mut self) -> bool {
        if self.paused || self.finished {
            return false;
        }
        self.paused = true;
        true
    }

    /// Move the clock on by `dt` seconds, crossing into later segments as needed.
    pub fn advance(&mut self, mut dt: f64) -> Vec<Cue> {
        let mut cues = Vec::new();
        if self.paused || self.finished || !dt.is_finite() {
            return cues;
        }
        // Below this a leftover is rounding noise (adding it to `elapsed` could change nothing
        // and loop forever).
        const EPSILON: f64 = 1e-9;
        while dt > EPSILON && !self.finished {
            let duration = self.segment().duration;
            let e0 = self.elapsed;
            let step = (duration - e0).max(0.0).min(dt);
            let e1 = if step < dt { duration } else { e0 + step };
            self.threshold_cues(e0, e1, &mut cues);
            if self.segment().is_exercise() {
                self.active_secs += step;
            }
            self.total_secs += step;
            self.elapsed = e1;
            dt -= step;
            if self.elapsed >= duration - EPSILON {
                if self.segment().is_exercise() {
                    self.completed[self.seg] = true;
                }
                self.next_segment(&mut cues);
            }
        }
        cues
    }

    /// Skip to the start of the next exercise (passing any rest); past the last one, finish.
    pub fn skip_next(&mut self) -> Vec<Cue> {
        let mut cues = Vec::new();
        if self.finished {
            return cues;
        }
        let next =
            (self.seg + 1..self.plan.segments.len()).find(|&i| self.plan.segments[i].is_exercise());
        match next {
            Some(i) => {
                self.seg = i;
                self.elapsed = 0.0;
                cues.extend(self.enter_cues(true));
            }
            None => self.finish(&mut cues),
        }
        cues
    }

    /// Restart the current exercise, or (in its first seconds, or while resting) go back to the
    /// previous one.
    pub fn skip_back(&mut self) -> Vec<Cue> {
        if self.finished {
            return Vec::new();
        }
        let restart_current = self.segment().is_exercise() && self.elapsed > 3.0;
        if !restart_current {
            let prev = (0..self.seg)
                .rev()
                .find(|&i| self.plan.segments[i].is_exercise());
            if let Some(i) = prev {
                self.seg = i;
                self.completed[i] = false;
            }
        }
        self.elapsed = 0.0;
        self.enter_cues(true)
    }

    fn next_segment(&mut self, cues: &mut Vec<Cue>) {
        if self.seg + 1 >= self.plan.segments.len() {
            self.finish(cues);
        } else {
            self.seg += 1;
            self.elapsed = 0.0;
            let after_rest = self.seg > 0 && !self.plan.segments[self.seg - 1].is_exercise();
            cues.extend(self.enter_cues(!after_rest));
        }
    }

    fn finish(&mut self, cues: &mut Vec<Cue>) {
        self.finished = true;
        self.elapsed = self.segment().duration;
        cues.push(Cue::Beep(Beep::Fanfare));
        cues.push(say_line("complete", self.featured().id, true));
    }

    /// The cues for entering the current segment. `name_exercise` makes an exercise start say
    /// the exercise's name (no rest announced it).
    fn enter_cues(&self, name_exercise: bool) -> Vec<Cue> {
        let segment = self.segment();
        let ex = segment.featured();
        let id = ex.id;
        match segment.kind {
            SegmentKind::GetReady { .. } => {
                let (text, key) = match self.plan.rounds {
                    2 => ("Get ready for two rounds.", "get-ready-2-rounds"),
                    3 => ("Get ready for three rounds.", "get-ready-3-rounds"),
                    4 => ("Get ready for four rounds.", "get-ready-4-rounds"),
                    5.. => ("Get ready for five rounds.", "get-ready-5-rounds"),
                    _ => ("Get ready.", "get-ready"),
                };
                vec![say(
                    format!("{text} First up: {}.", ex.spoken),
                    vec![Phrase::about(key, id), Phrase::about("first-up", id)],
                    true,
                )]
            }
            SegmentKind::Exercise { .. } => {
                let last = self.plan.calls.encourage && self.seg + 1 == self.plan.segments.len();
                let go = if last { "last-go" } else { "go" };
                let cue = if name_exercise {
                    let go_text = if last { "Last one! Begin!" } else { "Begin!" };
                    say(
                        format!("{}. {go_text}", ex.spoken),
                        vec![Phrase::name(id), Phrase::about(go, id)],
                        true,
                    )
                } else {
                    say_line(go, id, true)
                };
                vec![Cue::Beep(Beep::Go), cue]
            }
            SegmentKind::Rest {
                round_break, round, ..
            } => {
                let (text, key) = if round_break {
                    let key = match round {
                        1 => "round-1-done",
                        2 => "round-2-done",
                        3 => "round-3-done",
                        _ => "round-4-done",
                    };
                    (
                        format!("Round {} done! Take a minute.", number_word(round)),
                        key,
                    )
                } else {
                    ("Rest.".to_string(), "rest")
                };
                vec![
                    Cue::Beep(Beep::Stop),
                    say(
                        format!("{text} Next up: {}.", ex.spoken),
                        vec![Phrase::about(key, id), Phrase::about("next-up", id)],
                        true,
                    ),
                ]
            }
        }
    }

    /// Cues for the marks crossed going from `e0` to `e1` seconds into the current segment.
    fn threshold_cues(&self, e0: f64, e1: f64, cues: &mut Vec<Cue>) {
        let segment = self.segment();
        let d = segment.duration;
        let crossed = |t: f64| e0 < t && t <= e1;
        if segment.is_exercise() {
            let ex = segment.featured();
            if d >= 10.0 && crossed(d / 2.0) {
                if ex.switch_sides {
                    cues.push(Cue::Beep(Beep::Tick));
                    cues.push(say_line("switch-sides", ex.id, true));
                } else if d >= 20.0 && self.plan.calls.halfway {
                    cues.push(say_line("halfway", ex.id, false));
                }
            }
            if self.plan.calls.ten_seconds && d >= 40.0 && crossed(d - 10.0) {
                cues.push(say_line("ten-seconds", ex.id, false));
            }
            if self.plan.calls.encourage {
                let marks = [(0.7, 20.0), (0.25, 40.0)];
                for (k, (at, min)) in marks.into_iter().enumerate() {
                    if d >= min && crossed(d * at) {
                        // Vary the device voice's line by where in the workout this is.
                        let text = ENCOURAGEMENTS[(self.seg * 5 + k * 7) % ENCOURAGEMENTS.len()];
                        cues.push(say(text, vec![Phrase::about("encourage", ex.id)], false));
                    }
                }
            }
        }
        let id = segment.featured().id;
        for k in [3u32, 2, 1] {
            let t = d - f64::from(k);
            if t >= 1.0 && crossed(t) {
                cues.push(Cue::Beep(Beep::Tick));
                if self.plan.calls.countdown {
                    cues.push(say(
                        number_word(k),
                        vec![Phrase::about(count_key(k), id)],
                        true,
                    ));
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::settings::Settings;

    fn classic() -> (Session, Vec<Cue>) {
        Session::start(Plan::from_settings(&Settings::default()))
    }

    /// The classic workout with Encouragement off: only the essential calls.
    fn quiet() -> (Session, Vec<Cue>) {
        Session::start(Plan::from_settings(&Settings {
            encouragement: false,
            ..Settings::default()
        }))
    }

    fn spoken(cues: &[Cue]) -> Vec<String> {
        cues.iter()
            .filter_map(|c| match c {
                Cue::Say { utterance, .. } => Some(utterance.text.clone()),
                _ => None,
            })
            .collect()
    }

    /// Run the session in 1/60 s frames for `secs` seconds, collecting every cue.
    fn run(session: &mut Session, secs: f64) -> Vec<Cue> {
        let mut cues = Vec::new();
        let frames = (secs * 60.0).round() as usize;
        for _ in 0..frames {
            cues.extend(session.advance(1.0 / 60.0));
        }
        cues
    }

    #[test]
    fn start_announces_the_first_exercise() {
        let (s, cues) = classic();
        assert_eq!(spoken(&cues), ["Get ready. First up: Jumping jacks."]);
        assert_eq!(s.remaining(), 10.0);
        assert_eq!(s.exercise_number(), 1);
    }

    #[test]
    fn the_get_ready_counts_down_then_says_go() {
        let (mut s, _) = classic();
        let cues = run(&mut s, 10.5);
        assert_eq!(spoken(&cues), ["three", "two", "one", "Begin!"]);
        assert!(cues.contains(&Cue::Beep(Beep::Go)));
        assert!(s.segment().is_exercise());
    }

    #[test]
    fn an_exercise_calls_halfway_and_rest_names_the_next() {
        let (mut s, _) = quiet();
        run(&mut s, 10.5);
        let cues = run(&mut s, 30.0);
        assert_eq!(
            spoken(&cues),
            [
                "Halfway there.",
                "three",
                "two",
                "one",
                "Rest. Next up: Wall sit."
            ]
        );
        assert!(cues.contains(&Cue::Beep(Beep::Stop)));
        assert_eq!(s.exercises_done(), 1);
    }

    #[test]
    fn the_side_plank_says_switch_sides() {
        let (mut s, _) = quiet();
        // Everything up to the side plank, plus 16 s into it.
        let to_side_plank = s.plan().start_of(s.plan().segments.len() - 1);
        run(&mut s, to_side_plank + 0.5);
        assert_eq!(s.featured().name, "Side Plank");
        let cues = run(&mut s, 16.0);
        assert_eq!(spoken(&cues), ["Switch sides."]);
    }

    #[test]
    fn a_full_workout_completes_every_exercise_on_time() {
        let (mut s, _) = classic();
        let cues = run(&mut s, 480.0 + 1.0);
        assert!(s.is_finished());
        assert_eq!(s.exercises_done(), 12);
        assert!((s.active_secs() - 360.0).abs() < 1e-6);
        assert!((s.total_secs() - 480.0).abs() < 1e-6);
        assert_eq!(
            spoken(&cues).last().map(String::as_str),
            Some("Workout complete! Great job.")
        );
        assert!(cues.contains(&Cue::Beep(Beep::Fanfare)));
        // Every exercise was announced by name.
        let all = spoken(&cues).join(" | ");
        for id in crate::exercises::CLASSIC.iter().skip(1) {
            let ex = id.info();
            assert!(all.contains(ex.spoken), "never announced {}", ex.spoken);
        }
    }

    #[test]
    fn a_big_time_step_crosses_several_segments() {
        let (mut s, _) = classic();
        let cues = s.advance(10.0 + 30.0 + 10.0 + 1.0);
        assert_eq!(s.featured().name, "Wall Sit");
        assert!(s.segment().is_exercise());
        assert!((s.elapsed() - 1.0).abs() < 1e-9);
        assert!(spoken(&cues).contains(&"Rest. Next up: Wall sit.".to_string()));
    }

    #[test]
    fn rounding_leftovers_do_not_hang_the_clock() {
        // Frame deltas that do not sum exactly to a segment's length once left a remainder too
        // small to move `elapsed`, and `advance` looped forever.
        let (mut s, _) = classic();
        for _ in 0..1000 {
            s.advance(0.1 + 1e-17);
            s.advance(1e-17);
        }
        assert!(s.total_secs() > 99.0);
    }

    #[test]
    fn pause_stops_the_clock() {
        let (mut s, _) = classic();
        assert_eq!(s.toggle_pause(), vec![Cue::Hush]);
        assert!(s.advance(5.0).is_empty());
        assert_eq!(s.elapsed(), 0.0);
        assert_eq!(spoken(&s.toggle_pause()), ["Resume."]);
        s.advance(2.0);
        assert_eq!(s.elapsed(), 2.0);
    }

    #[test]
    fn skipping_moves_between_exercises() {
        let (mut s, _) = classic();
        let cues = s.skip_next();
        assert_eq!(spoken(&cues), ["Jumping jacks. Begin!"]);
        let cues = s.skip_next();
        assert_eq!(spoken(&cues), ["Wall sit. Begin!"]);
        assert_eq!(s.exercises_done(), 0, "skipped exercises are not done");
        s.advance(5.0);
        s.skip_back();
        assert_eq!(s.featured().name, "Wall Sit");
        assert_eq!(s.elapsed(), 0.0);
        s.skip_back();
        assert_eq!(s.featured().name, "Jumping Jacks");
    }

    #[test]
    fn skipping_past_the_last_exercise_finishes() {
        let (mut s, _) = classic();
        for _ in 0..12 {
            s.skip_next();
        }
        assert!(!s.is_finished());
        let cues = s.skip_next();
        assert!(s.is_finished());
        assert!(cues.contains(&Cue::Beep(Beep::Fanfare)));
    }

    #[test]
    fn no_rest_names_each_exercise_as_it_starts() {
        let settings = Settings {
            rest_secs: 0,
            ..Settings::default()
        };
        let (mut s, _) = Session::start(Plan::from_settings(&settings));
        run(&mut s, 10.5);
        let cues = run(&mut s, 30.0);
        assert_eq!(
            spoken(&cues).last().map(String::as_str),
            Some("Wall sit. Begin!")
        );
    }

    #[test]
    fn every_spoken_cue_has_phrases_a_voice_pack_can_play() {
        // Every phrase is a scripted line or an exercise name, about the exercise on screen.
        let settings = Settings {
            rounds: 2,
            work_secs: 45,
            ..Settings::default()
        };
        let (mut s, mut cues) = Session::start(Plan::from_settings(&settings));
        cues.extend(s.toggle_pause());
        cues.extend(s.toggle_pause());
        let total = s.plan().total_secs();
        cues.extend(run(&mut s, total + 1.0));
        let mut keys = std::collections::BTreeSet::new();
        for cue in &cues {
            if let Cue::Say { utterance, .. } = cue {
                assert!(!utterance.phrases.is_empty(), "{}", utterance.text);
                for p in &utterance.phrases {
                    assert!(p.exercise.is_some());
                    assert!(
                        p.key == voice::NAME || voice::line_by_key(p.key).is_some(),
                        "unscripted {}",
                        p.key
                    );
                    keys.insert(p.key);
                }
            }
        }
        for key in [
            "get-ready-2-rounds",
            "first-up",
            "go",
            "halfway",
            "encourage",
            "last-go",
            "switch-sides",
            "ten-seconds",
            "three",
            "rest",
            "next-up",
            "round-1-done",
            "complete",
            "resume",
        ] {
            assert!(keys.contains(key), "{key} never said");
        }
    }

    #[test]
    fn the_figure_moves_only_while_an_exercise_runs() {
        let (mut s, _) = classic();
        // Getting ready: the figure holds its starting pose.
        run(&mut s, 5.0);
        assert_eq!(s.figure_time(), 0.0);
        // The exercise starts: the figure's clock is the exercise's own.
        run(&mut s, 5.0 + 2.0);
        assert!(s.segment().is_exercise());
        assert!((s.figure_time() - 2.0).abs() < 0.05, "{}", s.figure_time());
        // Paused: it freezes.
        s.toggle_pause();
        s.advance(3.0);
        assert!((s.figure_time() - 2.0).abs() < 0.05);
        s.toggle_pause();
        // Resting before the next exercise: still again.
        run(&mut s, 28.0 + 2.0);
        assert!(!s.segment().is_exercise());
        assert_eq!(s.figure_time(), 0.0);
    }

    #[test]
    fn encouragement_cheers_mid_exercise_and_calls_the_last_one() {
        let (mut s, _) = classic();
        run(&mut s, 10.5);
        let cues = run(&mut s, 30.0);
        let said = spoken(&cues);
        assert_eq!(said[0], "Halfway there.");
        assert!(ENCOURAGEMENTS.contains(&said[1].as_str()), "{said:?}");
        assert_eq!(&said[2..5], ["three", "two", "one"]);
        // Different exercises get different device-voice cheers.
        let all: Vec<String> = spoken(&run(&mut s, 400.0));
        let cheers: std::collections::BTreeSet<_> = all
            .iter()
            .filter(|t| ENCOURAGEMENTS.contains(&t.as_str()))
            .collect();
        assert!(cheers.len() >= 4, "{cheers:?}");
        // The final exercise starts with "Last one!".
        let (mut s, _) = classic();
        let mut last = Vec::new();
        for _ in 0..12 {
            last = s.skip_next();
        }
        assert_eq!(spoken(&last), ["Side plank. Last one! Begin!"]);
    }

    #[test]
    fn encouragement_off_says_only_the_essentials() {
        let (mut s, _) = quiet();
        let cues = run(&mut s, 481.0);
        let said = spoken(&cues);
        assert!(said.iter().all(|t| !ENCOURAGEMENTS.contains(&t.as_str())));
        assert!(said.iter().all(|t| !t.contains("Last one")));
    }

    #[test]
    fn each_optional_call_has_its_own_switch() {
        let settings = Settings {
            say_countdown: false,
            say_halfway: false,
            say_ten_seconds: false,
            encouragement: false,
            work_secs: 45,
            ..Settings::default()
        };
        let (mut s, _) = Session::start(Plan::from_settings(&settings));
        let total = s.plan().total_secs();
        let cues = run(&mut s, total + 1.0);
        let said = spoken(&cues);
        for gone in ["three", "two", "one", "Halfway there.", "Ten seconds left."] {
            assert!(!said.iter().any(|t| t == gone), "{gone} still said");
        }
        // The countdown still ticks (beeps are their own setting), and the essentials stay.
        assert!(cues.iter().filter(|c| **c == Cue::Beep(Beep::Tick)).count() > 20);
        assert!(said.iter().any(|t| t == "Switch sides."));
        assert!(said.iter().any(|t| t == "Rest. Next up: Wall sit."));
        assert!(said.iter().any(|t| t == "Begin!"));
    }

    #[test]
    fn long_exercises_get_two_cheers() {
        let settings = Settings {
            work_secs: 45,
            ..Settings::default()
        };
        let (mut s, _) = Session::start(Plan::from_settings(&settings));
        run(&mut s, 10.5);
        let cues = run(&mut s, 45.0);
        let cheers = spoken(&cues)
            .iter()
            .filter(|t| ENCOURAGEMENTS.contains(&t.as_str()))
            .count();
        assert_eq!(cheers, 2);
    }

    #[test]
    fn rounds_are_announced() {
        let settings = Settings {
            rounds: 2,
            ..Settings::default()
        };
        let (mut s, cues) = Session::start(Plan::from_settings(&settings));
        assert_eq!(
            spoken(&cues),
            ["Get ready for two rounds. First up: Jumping jacks."]
        );
        let to_break = s.plan().start_of(24) + 0.5;
        let cues = run(&mut s, to_break);
        assert!(spoken(&cues)
            .contains(&"Round one done! Take a minute. Next up: Jumping jacks.".to_string()));
    }
}
