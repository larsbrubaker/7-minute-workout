//! The timed plan of one workout: a flat list of segments (get ready, then exercise / rest
//! alternating, with a longer break between rounds), built from the user's [`Settings`].
//!
//! `session.rs` walks this list in real time; the workout screen reads it for the progress bar
//! and the time left; the home screen reads [`Plan::total_secs`] for the duration it shows.

use crate::exercises::{exercise, Exercise, EXERCISES};
use crate::settings::{Settings, ROUND_BREAK_SECS};

/// What a stretch of the workout is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SegmentKind {
    /// Before the first exercise; `first` is the exercise about to start.
    GetReady { first: usize },
    /// Working: circuit position `index` (0 to 11) of `round` (1-based).
    Exercise { index: usize, round: u32 },
    /// Resting before `next`; `round_break` when a round just ended (`round` is the one that
    /// ended).
    Rest {
        next: usize,
        round_break: bool,
        round: u32,
    },
}

/// One timed stretch.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Segment {
    pub kind: SegmentKind,
    /// Length in seconds.
    pub duration: f64,
}

impl Segment {
    /// The exercise this segment shows: the one being done, or the one coming up.
    pub fn featured(&self) -> &'static Exercise {
        match self.kind {
            SegmentKind::GetReady { first } => exercise(first),
            SegmentKind::Exercise { index, .. } => exercise(index),
            SegmentKind::Rest { next, .. } => exercise(next),
        }
    }

    /// Whether this is a working segment.
    pub fn is_exercise(&self) -> bool {
        matches!(self.kind, SegmentKind::Exercise { .. })
    }
}

/// The whole workout.
#[derive(Clone, Debug, PartialEq)]
pub struct Plan {
    pub segments: Vec<Segment>,
    pub rounds: u32,
}

impl Plan {
    /// The plan `settings` describe.
    pub fn from_settings(settings: &Settings) -> Self {
        let s = settings.clone().sanitized();
        let n = EXERCISES.len();
        let mut segments = vec![Segment {
            kind: SegmentKind::GetReady { first: 0 },
            duration: f64::from(s.get_ready_secs),
        }];
        for round in 1..=s.rounds {
            for index in 0..n {
                segments.push(Segment {
                    kind: SegmentKind::Exercise { index, round },
                    duration: f64::from(s.work_secs),
                });
                let last_of_round = index + 1 == n;
                let last_overall = last_of_round && round == s.rounds;
                if last_overall {
                    continue;
                }
                let rest = if last_of_round {
                    ROUND_BREAK_SECS
                } else {
                    s.rest_secs
                };
                if rest > 0 {
                    segments.push(Segment {
                        kind: SegmentKind::Rest {
                            next: (index + 1) % n,
                            round_break: last_of_round,
                            round,
                        },
                        duration: f64::from(rest),
                    });
                }
            }
        }
        Self {
            segments,
            rounds: s.rounds,
        }
    }

    /// Length of the whole workout in seconds, get-ready included.
    pub fn total_secs(&self) -> f64 {
        self.segments.iter().map(|s| s.duration).sum()
    }

    /// Number of exercise segments (12 per round).
    pub fn exercise_count(&self) -> usize {
        self.segments.iter().filter(|s| s.is_exercise()).count()
    }

    /// Seconds from the start of the workout to the start of segment `i`.
    pub fn start_of(&self, i: usize) -> f64 {
        self.segments.iter().take(i).map(|s| s.duration).sum()
    }

    /// How many exercise segments come before segment `i` (so the exercise at `i`, if it is
    /// one, is number `exercises_before(i) + 1`).
    pub fn exercises_before(&self, i: usize) -> usize {
        self.segments
            .iter()
            .take(i)
            .filter(|s| s.is_exercise())
            .count()
    }
}

/// `m:ss` for a number of seconds (rounded up, so a countdown shows 0:01 until it ends).
pub fn format_clock(secs: f64) -> String {
    let total = secs.max(0.0).ceil() as u64;
    format!("{}:{:02}", total / 60, total % 60)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_classic_plan_is_twelve_by_thirty_with_ten_second_rests() {
        let plan = Plan::from_settings(&Settings::default());
        assert_eq!(plan.exercise_count(), 12);
        // get ready + 12 exercises + 11 rests
        assert_eq!(plan.segments.len(), 24);
        assert_eq!(plan.total_secs(), 10.0 + 12.0 * 30.0 + 11.0 * 10.0);
        assert!(matches!(
            plan.segments[0].kind,
            SegmentKind::GetReady { first: 0 }
        ));
        assert!(matches!(
            plan.segments.last().map(|s| s.kind),
            Some(SegmentKind::Exercise { index: 11, .. })
        ));
    }

    #[test]
    fn rounds_are_separated_by_a_long_break() {
        let settings = Settings {
            rounds: 2,
            ..Settings::default()
        };
        let plan = Plan::from_settings(&settings);
        assert_eq!(plan.exercise_count(), 24);
        let breaks: Vec<_> = plan
            .segments
            .iter()
            .filter(|s| {
                matches!(
                    s.kind,
                    SegmentKind::Rest {
                        round_break: true,
                        ..
                    }
                )
            })
            .collect();
        assert_eq!(breaks.len(), 1);
        assert_eq!(breaks[0].duration, f64::from(ROUND_BREAK_SECS));
        assert_eq!(breaks[0].featured().name, "Jumping Jacks");
    }

    #[test]
    fn no_rest_means_back_to_back_exercises() {
        let settings = Settings {
            rest_secs: 0,
            ..Settings::default()
        };
        let plan = Plan::from_settings(&settings);
        assert_eq!(plan.segments.len(), 13);
        assert_eq!(plan.exercises_before(13), 12);
    }

    #[test]
    fn clock_format() {
        assert_eq!(format_clock(470.0), "7:50");
        assert_eq!(format_clock(0.2), "0:01");
        assert_eq!(format_clock(0.0), "0:00");
        assert_eq!(format_clock(-3.0), "0:00");
    }
}
