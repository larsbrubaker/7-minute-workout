//! The workout log and the statistics the History screen shows: totals, streaks, the week strip
//! and which calendar days have workouts.
//!
//! A [`WorkoutRecord`] is written when a session finishes or is ended early with at least one
//! exercise done (`state.rs`). Everything here is pure over the record list and a "today" the
//! caller supplies, so streaks are tested across month and year boundaries.

use serde::{Deserialize, Serialize};

use crate::date::{Date, YearMonth};

/// One workout, as saved.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct WorkoutRecord {
    pub date: Date,
    /// Local start time, minutes after midnight.
    pub start_minute: u32,
    /// Wall time from start to end, pauses excluded, in seconds.
    pub duration_secs: u32,
    /// Seconds spent exercising.
    pub active_secs: u32,
    pub exercises_done: u32,
    pub exercises_total: u32,
    pub rounds: u32,
    /// Every exercise ran to its end.
    pub completed: bool,
}

impl WorkoutRecord {
    /// "7:42 AM".
    pub fn start_label(&self) -> String {
        let h = self.start_minute / 60 % 24;
        let m = self.start_minute % 60;
        let (h12, ampm) = match h {
            0 => (12, "AM"),
            1..=11 => (h, "AM"),
            12 => (12, "PM"),
            _ => (h - 12, "PM"),
        };
        format!("{h12}:{m:02} {ampm}")
    }
}

/// Summary numbers for the stats tiles.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Stats {
    pub workouts: u32,
    pub completed: u32,
    pub active_secs: u64,
    pub total_secs: u64,
    pub exercises: u32,
    /// Consecutive days with a workout, ending today (or yesterday, if today has none yet).
    pub current_streak: u32,
    pub best_streak: u32,
    /// Distinct days with a workout.
    pub active_days: u32,
}

/// Every saved workout, oldest first.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct History {
    pub records: Vec<WorkoutRecord>,
}

impl History {
    /// Log a workout, keeping the list in date order.
    pub fn add(&mut self, record: WorkoutRecord) {
        let at = self
            .records
            .partition_point(|r| (r.date, r.start_minute) <= (record.date, record.start_minute));
        self.records.insert(at, record);
    }

    /// Workouts on `date`, in time order.
    pub fn on(&self, date: Date) -> Vec<&WorkoutRecord> {
        self.records.iter().filter(|r| r.date == date).collect()
    }

    /// Number of workouts on `date`.
    pub fn count_on(&self, date: Date) -> usize {
        self.records.iter().filter(|r| r.date == date).count()
    }

    /// Workout counts for each day of `month` (index 0 is the 1st).
    pub fn month_counts(&self, month: YearMonth) -> Vec<u32> {
        let mut counts = vec![0u32; month.day_count() as usize];
        for r in &self.records {
            if YearMonth::of(r.date) == month {
                if let Some(c) = counts.get_mut((r.date.day - 1) as usize) {
                    *c += 1;
                }
            }
        }
        counts
    }

    /// Distinct workout days, sorted.
    fn days(&self) -> Vec<Date> {
        let mut days: Vec<Date> = self.records.iter().map(|r| r.date).collect();
        days.sort();
        days.dedup();
        days
    }

    /// The summary as of `today`.
    pub fn stats(&self, today: Date) -> Stats {
        let mut stats = Stats {
            workouts: self.records.len() as u32,
            ..Stats::default()
        };
        for r in &self.records {
            stats.completed += u32::from(r.completed);
            stats.active_secs += u64::from(r.active_secs);
            stats.total_secs += u64::from(r.duration_secs);
            stats.exercises += r.exercises_done;
        }
        let days = self.days();
        stats.active_days = days.len() as u32;
        // Best streak: longest run of consecutive days.
        let mut run = 0u32;
        let mut prev: Option<Date> = None;
        for &d in &days {
            run = match prev {
                Some(p) if p.days_until(d) == 1 => run + 1,
                _ => 1,
            };
            stats.best_streak = stats.best_streak.max(run);
            prev = Some(d);
        }
        // Current streak: the run that ends today, or yesterday (still alive until midnight).
        let has = |d: Date| days.binary_search(&d).is_ok();
        let mut day = if has(today) {
            today
        } else {
            today.add_days(-1)
        };
        while has(day) {
            stats.current_streak += 1;
            day = day.add_days(-1);
        }
        stats
    }

    /// For each day of the week holding `today` (Sunday first), whether it has a workout.
    pub fn week_strip(&self, today: Date) -> [bool; 7] {
        let start = today.start_of_week();
        let mut out = [false; 7];
        for (i, slot) in out.iter_mut().enumerate() {
            *slot = self.count_on(start.add_days(i as i64)) > 0;
        }
        out
    }

    /// The most recent `n` workouts, newest first.
    pub fn recent(&self, n: usize) -> Vec<&WorkoutRecord> {
        self.records.iter().rev().take(n).collect()
    }
}

/// "1 h 05 min", "12 min", "45 s".
pub fn format_duration(secs: u64) -> String {
    if secs >= 3600 {
        format!("{} h {:02} min", secs / 3600, secs % 3600 / 60)
    } else if secs >= 60 {
        format!("{} min", (secs + 30) / 60)
    } else {
        format!("{secs} s")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn d(y: i32, m: u32, day: u32) -> Date {
        Date::new(y, m, day).expect("valid test date")
    }

    fn rec(date: Date, minute: u32) -> WorkoutRecord {
        WorkoutRecord {
            date,
            start_minute: minute,
            duration_secs: 470,
            active_secs: 360,
            exercises_done: 12,
            exercises_total: 12,
            rounds: 1,
            completed: true,
        }
    }

    #[test]
    fn records_stay_in_date_order() {
        let mut h = History::default();
        h.add(rec(d(2026, 11, 3), 600));
        h.add(rec(d(2026, 11, 1), 400));
        h.add(rec(d(2026, 11, 3), 300));
        let order: Vec<_> = h
            .records
            .iter()
            .map(|r| (r.date.day, r.start_minute))
            .collect();
        assert_eq!(order, [(1, 400), (3, 300), (3, 600)]);
        assert_eq!(h.recent(1)[0].start_minute, 600);
    }

    #[test]
    fn streaks_cross_month_and_year_ends() {
        let mut h = History::default();
        for day in [
            d(2025, 12, 30),
            d(2025, 12, 31),
            d(2026, 1, 1),
            d(2026, 1, 2),
        ] {
            h.add(rec(day, 420));
        }
        h.add(rec(d(2026, 1, 10), 420));
        h.add(rec(d(2026, 1, 11), 420));
        let s = h.stats(d(2026, 1, 11));
        assert_eq!(s.best_streak, 4);
        assert_eq!(s.current_streak, 2);
        // Yesterday's streak is still alive today…
        assert_eq!(h.stats(d(2026, 1, 12)).current_streak, 2);
        // …but not the day after.
        assert_eq!(h.stats(d(2026, 1, 13)).current_streak, 0);
    }

    #[test]
    fn two_workouts_in_a_day_count_once_for_streaks() {
        let mut h = History::default();
        h.add(rec(d(2026, 11, 29), 400));
        h.add(rec(d(2026, 11, 29), 1000));
        h.add(rec(d(2026, 11, 30), 400));
        let s = h.stats(d(2026, 11, 30));
        assert_eq!(s.workouts, 3);
        assert_eq!(s.active_days, 2);
        assert_eq!(s.current_streak, 2);
        assert_eq!(s.active_secs, 3 * 360);
    }

    #[test]
    fn month_counts_and_week_strip() {
        let mut h = History::default();
        h.add(rec(d(2026, 11, 29), 400)); // Sunday
        h.add(rec(d(2026, 11, 30), 400)); // Monday
        h.add(rec(d(2026, 11, 30), 900));
        h.add(rec(d(2026, 12, 1), 400));
        let counts = h.month_counts(YearMonth {
            year: 2026,
            month: 11,
        });
        assert_eq!(counts.len(), 30);
        assert_eq!(counts[28], 1);
        assert_eq!(counts[29], 2);
        assert_eq!(
            h.week_strip(d(2026, 12, 2)),
            [true, true, true, false, false, false, false]
        );
    }

    #[test]
    fn labels() {
        assert_eq!(rec(d(2026, 1, 1), 7 * 60 + 5).start_label(), "7:05 AM");
        assert_eq!(rec(d(2026, 1, 1), 0).start_label(), "12:00 AM");
        assert_eq!(rec(d(2026, 1, 1), 13 * 60).start_label(), "1:00 PM");
        assert_eq!(format_duration(45), "45 s");
        assert_eq!(format_duration(470), "8 min");
        assert_eq!(format_duration(3900), "1 h 05 min");
    }
}
