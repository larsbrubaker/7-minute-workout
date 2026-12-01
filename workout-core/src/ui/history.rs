//! The History screen: stats tiles, a month calendar (workout days filled, today ringed, tap a
//! day to see its workouts, arrows to page months), the selected day's workouts and the most
//! recent workouts.

use std::sync::Arc;

use agg_gui::{
    Color, DrawCtx, Event, EventResult, FlexColumn, HAnchor, Insets, Rebuilder, Rect, Size, Widget,
    WidgetBase,
};

use crate::date::{Date, WEEKDAY_LETTERS};
use crate::fonts::{fa, Fonts};
use crate::history::{format_duration, WorkoutRecord};
use crate::state::AppState;
use crate::theme;
use crate::widget_common;

use super::home::{scroll_page, section_label};
use super::kit::{fill_round_rect, text_centered, text_left, text_right, ClickTracker};

/// The four headline numbers.
struct StatsTiles {
    bounds: Rect,
    children: Vec<Box<dyn Widget>>,
    base: WidgetBase,
    state: AppState,
    fonts: Fonts,
}

const TILE_H: f64 = 86.0;
const TILE_GAP: f64 = 10.0;

impl StatsTiles {
    fn columns(width: f64) -> usize {
        if width >= 560.0 {
            4
        } else {
            2
        }
    }
}

impl Widget for StatsTiles {
    widget_common!("StatsTiles");

    fn layout(&mut self, available: Size) -> Size {
        let rows = 4 / Self::columns(available.width);
        Size::new(
            available.width,
            rows as f64 * TILE_H + (rows as f64 - 1.0) * TILE_GAP,
        )
    }

    fn paint(&mut self, ctx: &mut dyn DrawCtx) {
        let stats = self.state.stats();
        let tiles: [(char, Color, String, &str); 4] = [
            (
                fa::BOLT,
                theme::WORK,
                stats.workouts.to_string(),
                "workouts",
            ),
            (
                fa::FIRE,
                theme::GOLD,
                stats.current_streak.to_string(),
                "day streak",
            ),
            (
                fa::TROPHY,
                theme::READY,
                stats.best_streak.to_string(),
                "best streak",
            ),
            (
                fa::CLOCK_O,
                theme::REST,
                format_duration(stats.active_secs),
                "active time",
            ),
        ];
        let cols = Self::columns(self.bounds.width);
        let tw = (self.bounds.width - (cols as f64 - 1.0) * TILE_GAP) / cols as f64;
        for (i, (icon, color, value, label)) in tiles.iter().enumerate() {
            let (col, row) = (i % cols, i / cols);
            let x = col as f64 * (tw + TILE_GAP);
            let y = self.bounds.height - (row as f64 + 1.0) * TILE_H - row as f64 * TILE_GAP;
            let r = Rect::new(x, y, tw, TILE_H);
            fill_round_rect(ctx, r, 16.0, theme::CARD);
            ctx.set_fill_color(*color);
            text_left(
                ctx,
                &self.fonts.bold,
                15.0,
                &icon.to_string(),
                x + 14.0,
                y + TILE_H - 22.0,
            );
            ctx.set_fill_color(theme::TEXT_DIM);
            text_left(
                ctx,
                &self.fonts.ui,
                12.0,
                label,
                x + 36.0,
                y + TILE_H - 22.0,
            );
            ctx.set_fill_color(theme::TEXT);
            let size = super::kit::fit_size(ctx, &self.fonts.bold, value, tw - 28.0, 28.0, 14.0);
            text_left(ctx, &self.fonts.bold, size, value, x + 14.0, y + 26.0);
        }
    }

    fn on_event(&mut self, _event: &Event) -> EventResult {
        EventResult::Ignored
    }
}

const CAL_HEADER: f64 = 48.0;
const CAL_WEEKDAYS: f64 = 26.0;
const CAL_PAD: f64 = 12.0;

/// What a point in the calendar is.
#[derive(Clone, Copy, Debug, PartialEq)]
enum CalendarHit {
    Previous,
    Next,
    Day(Date),
}

/// The month calendar.
pub struct CalendarView {
    bounds: Rect,
    children: Vec<Box<dyn Widget>>,
    base: WidgetBase,
    state: AppState,
    fonts: Fonts,
    click: ClickTracker,
}

impl CalendarView {
    pub fn new(state: AppState, fonts: Fonts) -> Self {
        Self {
            bounds: Rect::default(),
            children: Vec::new(),
            base: WidgetBase::new().with_h_anchor(HAnchor::STRETCH),
            state,
            fonts,
            click: ClickTracker::default(),
        }
    }

    fn row_height(width: f64) -> f64 {
        ((width - 2.0 * CAL_PAD) / 7.0).min(50.0)
    }

    fn cell_width(&self) -> f64 {
        (self.bounds.width - 2.0 * CAL_PAD) / 7.0
    }

    /// Top edge of the day grid.
    fn grid_top(&self) -> f64 {
        self.bounds.height - CAL_HEADER - CAL_WEEKDAYS
    }

    fn hit(&self, p: agg_gui::Point) -> Option<CalendarHit> {
        let h = self.bounds.height;
        if p.y > h - CAL_HEADER {
            if p.x < 56.0 {
                return Some(CalendarHit::Previous);
            }
            if p.x > self.bounds.width - 56.0 {
                return Some(CalendarHit::Next);
            }
            return None;
        }
        let month = self.state.calendar_month();
        let first = month.first_day();
        let lead = first.weekday() as i64;
        let rh = Self::row_height(self.bounds.width);
        let col = ((p.x - CAL_PAD) / self.cell_width()).floor();
        let row = ((self.grid_top() - p.y) / rh).floor();
        if !(0.0..7.0).contains(&col) || row < 0.0 {
            return None;
        }
        let index = row as i64 * 7 + col as i64 - lead;
        if index < 0 || index >= i64::from(month.day_count()) {
            return None;
        }
        Some(CalendarHit::Day(first.add_days(index)))
    }
}

impl Widget for CalendarView {
    widget_common!("CalendarView");

    fn layout(&mut self, available: Size) -> Size {
        let month = self.state.calendar_month();
        let lead = month.first_day().weekday();
        let rows = (lead + month.day_count()).div_ceil(7);
        let rh = Self::row_height(available.width);
        Size::new(
            available.width,
            CAL_HEADER + CAL_WEEKDAYS + rows as f64 * rh + CAL_PAD,
        )
    }

    fn paint(&mut self, ctx: &mut dyn DrawCtx) {
        let (w, h) = (self.bounds.width, self.bounds.height);
        fill_round_rect(ctx, Rect::new(0.0, 0.0, w, h), 18.0, theme::CARD);
        let month = self.state.calendar_month();
        let today = self.state.today();
        let selected = self.state.selected_day();
        let counts = self.state.with_history(|hist| hist.month_counts(month));

        // Header.
        let hy = h - CAL_HEADER / 2.0;
        ctx.set_fill_color(theme::TEXT);
        text_centered(ctx, &self.fonts.bold, 18.0, &month.label(), w / 2.0, hy);
        ctx.set_fill_color(theme::TEXT_DIM);
        text_centered(
            ctx,
            &self.fonts.bold,
            15.0,
            &fa::CHEVRON_LEFT.to_string(),
            30.0,
            hy,
        );
        text_centered(
            ctx,
            &self.fonts.bold,
            15.0,
            &fa::CHEVRON_RIGHT.to_string(),
            w - 30.0,
            hy,
        );
        let cw = self.cell_width();
        let wy = h - CAL_HEADER - CAL_WEEKDAYS / 2.0;
        ctx.set_fill_color(theme::TEXT_FAINT);
        for (i, letter) in WEEKDAY_LETTERS.iter().enumerate() {
            text_centered(
                ctx,
                &self.fonts.bold,
                12.0,
                letter,
                CAL_PAD + cw * (i as f64 + 0.5),
                wy,
            );
        }

        // Days.
        let first = month.first_day();
        let lead = first.weekday() as usize;
        let rh = Self::row_height(w);
        let r = (cw.min(rh) * 0.4).min(19.0);
        for d in 0..month.day_count() as usize {
            let slot = lead + d;
            let (col, row) = (slot % 7, slot / 7);
            let cx = CAL_PAD + cw * (col as f64 + 0.5);
            let cy = self.grid_top() - rh * (row as f64 + 0.5);
            let date = first.add_days(d as i64);
            let count = counts.get(d).copied().unwrap_or(0);
            if Some(date) == selected {
                let cell = Rect::new(cx - cw / 2.0 + 2.0, cy - rh / 2.0 + 2.0, cw - 4.0, rh - 4.0);
                fill_round_rect(ctx, cell, 10.0, theme::CARD_HI);
                ctx.set_stroke_color(theme::TEXT_DIM);
                ctx.set_line_width(1.5);
                ctx.begin_path();
                ctx.rounded_rect(cell.x, cell.y, cell.width, cell.height, 10.0);
                ctx.stroke();
            }
            if count > 0 {
                ctx.set_fill_color(theme::WORK);
                ctx.begin_path();
                ctx.circle(cx, cy, r);
                ctx.fill();
            }
            if date == today {
                ctx.set_stroke_color(theme::TEXT);
                ctx.set_line_width(2.0);
                ctx.begin_path();
                ctx.circle(cx, cy, r + 2.5);
                ctx.stroke();
            }
            let color = if count > 0 {
                Color::white()
            } else if date > today {
                theme::TEXT_FAINT
            } else {
                theme::TEXT_DIM
            };
            ctx.set_fill_color(color);
            text_centered(ctx, &self.fonts.bold, 14.0, &(d + 1).to_string(), cx, cy);
            if count > 1 {
                // A small badge for doubles.
                ctx.set_fill_color(theme::GOLD);
                ctx.begin_path();
                ctx.circle(cx + r * 0.75, cy + r * 0.75, 4.5);
                ctx.fill();
            }
        }
    }

    fn on_event(&mut self, event: &Event) -> EventResult {
        let (w, h) = (self.bounds.width, self.bounds.height);
        let mut clicked = false;
        let result = self.click.handle(
            event,
            |p| p.x >= 0.0 && p.y >= 0.0 && p.x <= w && p.y <= h,
            &mut clicked,
        );
        if clicked {
            if let Event::MouseUp { pos, .. } = event {
                match self.hit(*pos) {
                    Some(CalendarHit::Previous) => self.state.calendar_step(-1),
                    Some(CalendarHit::Next) => self.state.calendar_step(1),
                    Some(CalendarHit::Day(day)) => self.state.select_day(day),
                    None => {}
                }
            }
        }
        match result {
            // Hover changes need no repaint here.
            Some(EventResult::Consumed) if matches!(event, Event::MouseMove { .. }) => {
                EventResult::Ignored
            }
            Some(r) => r,
            None => EventResult::Ignored,
        }
    }
}

/// One logged workout as a row.
pub struct WorkoutRow {
    bounds: Rect,
    children: Vec<Box<dyn Widget>>,
    base: WidgetBase,
    fonts: Fonts,
    record: WorkoutRecord,
    show_date: bool,
}

impl WorkoutRow {
    pub fn new(fonts: Fonts, record: WorkoutRecord, show_date: bool) -> Self {
        Self {
            bounds: Rect::default(),
            children: Vec::new(),
            base: WidgetBase::new()
                .with_h_anchor(HAnchor::STRETCH)
                .with_margin(Insets::from_sides(0.0, 0.0, 0.0, 8.0)),
            fonts,
            record,
            show_date,
        }
    }
}

impl Widget for WorkoutRow {
    widget_common!("WorkoutRow");

    fn layout(&mut self, available: Size) -> Size {
        Size::new(available.width, 62.0)
    }

    fn paint(&mut self, ctx: &mut dyn DrawCtx) {
        let (w, h) = (self.bounds.width, self.bounds.height);
        let rec = &self.record;
        fill_round_rect(ctx, Rect::new(0.0, 0.0, w, h), 14.0, theme::CARD);
        let (icon, color) = if rec.completed {
            (fa::CHECK, theme::DONE)
        } else {
            (fa::CIRCLE_O_NOTCH, theme::READY)
        };
        ctx.set_fill_color(color.with_alpha(0.16));
        ctx.begin_path();
        ctx.circle(31.0, h / 2.0, 19.0);
        ctx.fill();
        ctx.set_fill_color(color);
        text_centered(
            ctx,
            &self.fonts.bold,
            15.0,
            &icon.to_string(),
            31.0,
            h / 2.0,
        );
        let title = if self.show_date {
            format!("{} · {}", rec.date.short_label(), rec.start_label())
        } else {
            rec.start_label()
        };
        ctx.set_fill_color(theme::TEXT);
        text_left(ctx, &self.fonts.bold, 15.0, &title, 62.0, h / 2.0 + 10.0);
        let rounds = if rec.rounds > 1 {
            format!(" · {} rounds", rec.rounds)
        } else {
            String::new()
        };
        let detail = if rec.completed {
            format!("Full workout{rounds}")
        } else {
            format!(
                "{} of {} exercises{rounds}",
                rec.exercises_done, rec.exercises_total
            )
        };
        ctx.set_fill_color(theme::TEXT_DIM);
        text_left(ctx, &self.fonts.ui, 13.0, &detail, 62.0, h / 2.0 - 10.0);
        ctx.set_fill_color(theme::TEXT);
        text_right(
            ctx,
            &self.fonts.bold,
            15.0,
            &format_duration(u64::from(rec.duration_secs)),
            w - 16.0,
            h / 2.0,
        );
    }

    fn on_event(&mut self, _event: &Event) -> EventResult {
        EventResult::Ignored
    }
}

/// A dim line of text in a card ("No workout this day").
fn note(fonts: &Fonts, text: String) -> Box<dyn Widget> {
    Box::new(
        super::kit::LiveLabel::new(Arc::clone(&fonts.ui), 14.0, move || text.clone())
            .with_color(|| theme::TEXT_DIM)
            .with_margin(Insets::from_sides(6.0, 0.0, 4.0, 8.0)),
    )
}

/// The selected day's heading and workouts.
fn day_detail(state: &AppState, fonts: &Fonts) -> Box<dyn Widget> {
    let mut col = FlexColumn::new().with_h_anchor(HAnchor::STRETCH);
    let Some(day) = state.selected_day() else {
        return Box::new(col);
    };
    let today = state.today();
    let heading = if day == today {
        format!("TODAY · {}", day.long_label().to_uppercase())
    } else {
        day.long_label().to_uppercase()
    };
    col = col.add(section_label(fonts, &heading));
    let records: Vec<WorkoutRecord> =
        state.with_history(|h| h.on(day).into_iter().cloned().collect());
    if records.is_empty() {
        let text = if day == today {
            "No workout yet today. Seven minutes is all it takes!"
        } else if day > today {
            "This day is still ahead."
        } else {
            "No workout this day."
        };
        col = col.add(note(fonts, text.to_string()));
    }
    for rec in records {
        col = col.add(Box::new(WorkoutRow::new(fonts.clone(), rec, false)));
    }
    Box::new(col)
}

/// The History screen.
pub fn build(state: &AppState, fonts: &Fonts) -> Box<dyn Widget> {
    let tiles = StatsTiles {
        bounds: Rect::default(),
        children: Vec::new(),
        base: WidgetBase::new().with_h_anchor(HAnchor::STRETCH),
        state: state.clone(),
        fonts: fonts.clone(),
    };
    let title = super::kit::LiveLabel::new(Arc::clone(&fonts.bold), 30.0, || "History".into())
        .with_margin(Insets::from_sides(2.0, 0.0, 6.0, 14.0));
    let (s, f) = (state.clone(), fonts.clone());
    let detail = Rebuilder::new(
        {
            let s = state.clone();
            move || s.detail_version()
        },
        move || day_detail(&s, &f),
    )
    .with_h_anchor(HAnchor::STRETCH);
    let mut column = FlexColumn::new()
        .add(Box::new(title))
        .add(Box::new(tiles))
        .add(section_label(fonts, "CALENDAR"))
        .add(Box::new(CalendarView::new(state.clone(), fonts.clone())))
        .add(Box::new(detail));
    let recent: Vec<WorkoutRecord> =
        state.with_history(|h| h.recent(10).into_iter().cloned().collect());
    column = column.add(section_label(fonts, "RECENT WORKOUTS"));
    if recent.is_empty() {
        column = column.add(note(
            fonts,
            "Your finished workouts will show up here.".to_string(),
        ));
    }
    for rec in recent {
        column = column.add(Box::new(WorkoutRow::new(fonts.clone(), rec, true)));
    }
    scroll_page(column)
}
