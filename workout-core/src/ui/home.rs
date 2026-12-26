//! The home screen: a greeting header with the streak and this week's days, the athlete going
//! through the routine (`hero.rs`), the big Start button with the plan's length, and the exercises of the routine with their pictures.

use std::sync::Arc;

use agg_gui::widgets::button_theme::ButtonTheme;
use agg_gui::{
    Button, Color, DrawCtx, Event, EventResult, FlexColumn, HAnchor, Insets, Label, Rect,
    ScrollView, Size, Widget, WidgetBase,
};

use crate::date::WEEKDAY_LETTERS;
use crate::exercises::{Exercise, ExerciseId};
use crate::fonts::{fa, Fonts};
use crate::plan::format_clock;
use crate::state::AppState;
use crate::theme;
use crate::widget_common;

use super::kit::{
    fill_round_rect, text_centered, text_left, text_right, text_width, wrap_lines, LiveLabel,
};

/// Widest the home and history content grows on a desktop.
pub const CONTENT_MAX_WIDTH: f64 = 720.0;

/// "Good morning" etc. for a minute of the day.
pub fn greeting(minute: u32) -> &'static str {
    match minute / 60 {
        5..=11 => "Good morning",
        12..=16 => "Good afternoon",
        17..=21 => "Good evening",
        _ => "Hello, night owl",
    }
}

/// Greeting, title, streak badge and the week strip.
struct HomeHeader {
    bounds: Rect,
    children: Vec<Box<dyn Widget>>,
    base: WidgetBase,
    state: AppState,
    fonts: Fonts,
}

impl Widget for HomeHeader {
    widget_common!("HomeHeader");

    fn layout(&mut self, available: Size) -> Size {
        Size::new(available.width, 196.0)
    }

    fn paint(&mut self, ctx: &mut dyn DrawCtx) {
        let (w, h) = (self.bounds.width, self.bounds.height);
        let now = self.state.now();
        let today = now.date;
        let stats = self.state.stats();
        ctx.set_fill_color(theme::TEXT_DIM);
        text_left(
            ctx,
            &self.fonts.ui,
            15.0,
            greeting(now.minute),
            4.0,
            h - 14.0,
        );
        // Streak badge, top right (measured first so the title can leave room for it).
        let streak = stats.current_streak;
        let badge_text = format!("{} {}", fa::FIRE, streak);
        let bw = text_width(ctx, &self.fonts.bold, 20.0, &badge_text) + 28.0;

        ctx.set_fill_color(theme::TEXT);
        let title = "7 Minute Workout";
        let title_size =
            super::kit::fit_size(ctx, &self.fonts.bold, title, w - bw - 18.0, 30.0, 18.0);
        text_left(ctx, &self.fonts.bold, title_size, title, 2.0, h - 44.0);
        ctx.set_fill_color(theme::TEXT_DIM);
        text_left(
            ctx,
            &self.fonts.ui,
            14.0,
            &today.long_label(),
            4.0,
            h - 72.0,
        );

        let badge = Rect::new(w - bw - 2.0, h - 62.0, bw, 40.0);
        let lit = streak > 0;
        fill_round_rect(
            ctx,
            badge,
            20.0,
            if lit {
                theme::GOLD.with_alpha(0.16)
            } else {
                theme::CARD
            },
        );
        ctx.set_fill_color(if lit { theme::GOLD } else { theme::TEXT_FAINT });
        text_centered(
            ctx,
            &self.fonts.bold,
            20.0,
            &badge_text,
            badge.x + bw / 2.0,
            badge.y + 20.0,
        );
        ctx.set_fill_color(theme::TEXT_DIM);
        text_right(
            ctx,
            &self.fonts.ui,
            12.0,
            "day streak",
            w - 4.0,
            badge.y - 11.0,
        );

        // This week.
        let card = Rect::new(0.0, 0.0, w, 92.0);
        fill_round_rect(ctx, card, 18.0, theme::CARD);
        ctx.set_fill_color(theme::TEXT_DIM);
        text_left(
            ctx,
            &self.fonts.bold,
            12.0,
            "THIS WEEK",
            16.0,
            card.height - 18.0,
        );
        let week = self.state.with_history(|h| h.week_strip(today));
        let done = week.iter().filter(|&&d| d).count();
        text_right(
            ctx,
            &self.fonts.ui,
            12.0,
            &format!("{done} of 7 days"),
            w - 16.0,
            card.height - 18.0,
        );
        let start = today.start_of_week();
        let cell = (w - 32.0) / 7.0;
        let r = (cell * 0.36).min(17.0);
        for (i, worked) in week.iter().enumerate() {
            let cx = 16.0 + cell * (i as f64 + 0.5);
            let cy = 34.0;
            let day = start.add_days(i as i64);
            let is_today = day == today;
            if *worked {
                ctx.set_fill_color(theme::WORK);
                ctx.begin_path();
                ctx.circle(cx, cy, r);
                ctx.fill();
                ctx.set_fill_color(theme::BG);
                text_centered(
                    ctx,
                    &self.fonts.bold,
                    r * 0.9,
                    &fa::CHECK.to_string(),
                    cx,
                    cy,
                );
            } else {
                ctx.set_fill_color(theme::CARD_HI);
                ctx.begin_path();
                ctx.circle(cx, cy, r);
                ctx.fill();
                ctx.set_fill_color(if day > today {
                    theme::TEXT_FAINT
                } else {
                    theme::TEXT_DIM
                });
                text_centered(ctx, &self.fonts.bold, r * 0.8, WEEKDAY_LETTERS[i], cx, cy);
            }
            if is_today {
                ctx.set_stroke_color(theme::TEXT);
                ctx.set_line_width(2.0);
                ctx.begin_path();
                ctx.circle(cx, cy, r + 3.5);
                ctx.stroke();
            }
        }
    }

    fn on_event(&mut self, _event: &Event) -> EventResult {
        EventResult::Ignored
    }
}

/// One exercise of the routine: picture (playing its motion while the pointer is over the
/// row), number, name, focus and cue.
pub struct ExerciseRow {
    bounds: Rect,
    children: Vec<Box<dyn Widget>>,
    base: WidgetBase,
    fonts: Fonts,
    index: usize,
    exercise: Exercise,
    thumb: super::thumb::Thumb,
}

impl ExerciseRow {
    /// Row for `id` at routine position `index` (0-based).
    pub fn new(fonts: Fonts, index: usize, id: ExerciseId) -> Self {
        let exercise = *id.info();
        Self {
            bounds: Rect::default(),
            children: Vec::new(),
            base: WidgetBase::new()
                .with_h_anchor(HAnchor::STRETCH)
                .with_margin(Insets::from_sides(0.0, 0.0, 0.0, 10.0)),
            fonts,
            index,
            exercise,
            thumb: super::thumb::Thumb::new(id),
        }
    }
}

impl Widget for ExerciseRow {
    widget_common!("ExerciseRow");

    fn layout(&mut self, available: Size) -> Size {
        Size::new(available.width, 104.0)
    }

    fn paint(&mut self, ctx: &mut dyn DrawCtx) {
        let (w, h) = (self.bounds.width, self.bounds.height);
        fill_round_rect(ctx, Rect::new(0.0, 0.0, w, h), 16.0, theme::CARD);
        let pic_w = if w < 420.0 { 92.0 } else { 112.0 };
        let pic = Rect::new(8.0, 8.0, pic_w, h - 16.0);
        self.thumb.paint(ctx, pic, 120.0);

        let tx = pic.x + pic.width + 14.0;
        let num = format!("{}", self.index + 1);
        ctx.set_fill_color(theme::WORK);
        let nw = text_left(ctx, &self.fonts.bold, 13.0, &num, tx, h - 20.0);
        ctx.set_fill_color(theme::TEXT_DIM);
        text_left(
            ctx,
            &self.fonts.bold,
            11.0,
            &self.exercise.focus.to_uppercase(),
            tx + nw + 8.0,
            h - 20.0,
        );
        ctx.set_fill_color(theme::TEXT);
        let name_size = super::kit::fit_size(
            ctx,
            &self.fonts.bold,
            self.exercise.name,
            w - tx - 12.0,
            18.0,
            13.0,
        );
        text_left(
            ctx,
            &self.fonts.bold,
            name_size,
            self.exercise.name,
            tx,
            h - 42.0,
        );
        ctx.set_fill_color(theme::TEXT_DIM);
        let lines = wrap_lines(ctx, &self.fonts.ui, 13.0, self.exercise.cue, w - tx - 12.0);
        let mut y = h - 66.0;
        for line in lines.iter().take(2) {
            text_left(ctx, &self.fonts.ui, 13.0, line, tx, y);
            y -= 17.0;
        }
    }

    fn on_event(&mut self, event: &Event) -> EventResult {
        if let Event::MouseMove { pos } = event {
            let (w, h) = (self.bounds.width, self.bounds.height);
            let over = pos.x >= 0.0 && pos.x <= w && pos.y >= 0.0 && pos.y <= h;
            self.thumb.set_playing(over);
        }
        EventResult::Ignored
    }
}

/// The accent button style (Start, Done).
pub fn accent_button_theme() -> ButtonTheme {
    ButtonTheme {
        background: theme::WORK,
        background_hovered: Color::from_rgb8(0xff, 0x70, 0x74),
        background_pressed: theme::WORK_DEEP,
        label_color: Color::white(),
        border_radius: 18.0,
        focus_ring_color: theme::WORK.with_alpha(0.5),
        focus_ring_width: 2.5,
    }
}

/// A quiet secondary button style.
pub fn quiet_button_theme() -> ButtonTheme {
    ButtonTheme {
        background: theme::CARD,
        background_hovered: theme::CARD_HI,
        background_pressed: theme::LINE,
        label_color: theme::TEXT,
        border_radius: 14.0,
        focus_ring_color: theme::LINE,
        focus_ring_width: 2.0,
    }
}

/// A section heading ("THE CIRCUIT").
pub fn section_label(fonts: &Fonts, text: &str) -> Box<dyn Widget> {
    Box::new(
        Label::new(text, Arc::clone(&fonts.bold))
            .with_font_size(13.0)
            .with_color(theme::TEXT_DIM)
            .with_margin(Insets::from_sides(4.0, 0.0, 18.0, 10.0)),
    )
}

/// Centre `content` at most [`CONTENT_MAX_WIDTH`] wide inside a vertical scroll view.
pub fn scroll_page(content: FlexColumn) -> Box<dyn Widget> {
    let column = content
        .with_h_anchor(HAnchor::STRETCH)
        .with_max_size(Size::new(CONTENT_MAX_WIDTH, f64::MAX));
    let outer = FlexColumn::new()
        .with_h_anchor(HAnchor::STRETCH)
        .with_inner_padding(Insets::from_sides(16.0, 16.0, 18.0, 24.0))
        .add(Box::new(centered(Box::new(column), CONTENT_MAX_WIDTH)));
    Box::new(
        ScrollView::new(Box::new(outer))
            .with_fade_color(theme::BG)
            .horizontal(false),
    )
}

/// Holds one child at most `max_width` wide, centred.
pub struct CenterColumn {
    bounds: Rect,
    children: Vec<Box<dyn Widget>>,
    base: WidgetBase,
    max_width: f64,
}

/// `child` at most `max_width` wide, centred in whatever width it is given.
pub fn centered(child: Box<dyn Widget>, max_width: f64) -> CenterColumn {
    CenterColumn {
        bounds: Rect::default(),
        children: vec![child],
        base: WidgetBase::new().with_h_anchor(HAnchor::STRETCH),
        max_width,
    }
}

impl Widget for CenterColumn {
    widget_common!("CenterColumn");

    fn layout(&mut self, available: Size) -> Size {
        let w = available.width.min(self.max_width);
        let x = ((available.width - w) / 2.0).max(0.0);
        let mut h = 0.0;
        if let Some(child) = self.children.first_mut() {
            let s = child.layout(Size::new(w, available.height));
            child.set_bounds(Rect::new(x, 0.0, w, s.height));
            h = s.height;
        }
        Size::new(available.width, h)
    }

    fn paint(&mut self, _ctx: &mut dyn DrawCtx) {}

    fn on_event(&mut self, _event: &Event) -> EventResult {
        EventResult::Ignored
    }
}

/// The home screen.
pub fn build(state: &AppState, fonts: &Fonts) -> Box<dyn Widget> {
    let header = HomeHeader {
        bounds: Rect::default(),
        children: Vec::new(),
        base: WidgetBase::new().with_h_anchor(HAnchor::STRETCH),
        state: state.clone(),
        fonts: fonts.clone(),
    };
    let s = state.clone();
    let start = Button::new(
        format!("{}   Start Workout", fa::PLAY),
        Arc::clone(&fonts.bold),
    )
    .with_font_size(21.0)
    .with_theme(accent_button_theme())
    .with_h_anchor(HAnchor::STRETCH)
    .with_min_size(Size::new(0.0, 64.0))
    .with_margin(Insets::from_sides(0.0, 0.0, 14.0, 8.0))
    .on_click(move || s.start_workout());
    let s = state.clone();
    let summary = LiveLabel::new(Arc::clone(&fonts.ui), 14.0, move || {
        let settings = s.settings();
        let plan = s.plan();
        let rounds = if settings.rounds > 1 {
            format!(" × {} rounds", settings.rounds)
        } else {
            String::new()
        };
        format!(
            "{} exercises{rounds} · {} s work · {} s rest · {}",
            settings.routine.len(),
            settings.work_secs,
            settings.rest_secs,
            format_clock(plan.total_secs())
        )
    })
    .with_color(|| theme::TEXT_DIM)
    .centered();

    let settings = state.settings();
    let heading = if settings.is_classic_routine() {
        "THE CIRCUIT"
    } else {
        "YOUR ROUTINE"
    };
    let mut column = FlexColumn::new()
        .add(Box::new(header))
        .add(Box::new(super::hero::RoutineHero::new(
            fonts.clone(),
            &settings.routine,
        )))
        .add(Box::new(start))
        .add(Box::new(summary))
        .add(section_label(fonts, heading));
    for (i, &id) in settings.routine.iter().enumerate() {
        column = column.add(Box::new(ExerciseRow::new(fonts.clone(), i, id)));
    }
    scroll_page(column)
}
