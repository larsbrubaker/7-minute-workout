//! The finish screen: a confetti burst, a trophy, what you did (time, exercises, streak, a new
//! best), and buttons back home or to the history.

use std::sync::Arc;

use agg_gui::confetti::ConfettiSystem;
use agg_gui::{
    Button, DrawCtx, Event, EventResult, FlexColumn, HAnchor, Insets, Rect, Size, VAnchor, Widget,
    WidgetBase,
};
use web_time::Instant;

use crate::fonts::{fa, Fonts};
use crate::history::format_duration;
use crate::state::{AppState, Screen};
use crate::theme;
use crate::widget_common;

use super::home::{accent_button_theme, quiet_button_theme};
use super::kit::{fill_round_rect, fit_size, text_centered};

/// Trophy, headline, stats and confetti.
struct Celebration {
    bounds: Rect,
    children: Vec<Box<dyn Widget>>,
    base: WidgetBase,
    state: AppState,
    fonts: Fonts,
    confetti: Option<ConfettiSystem>,
    burst_done: bool,
    last: Option<Instant>,
}

impl Widget for Celebration {
    widget_common!("Celebration");

    fn layout(&mut self, available: Size) -> Size {
        available
    }

    fn needs_draw(&self) -> bool {
        self.confetti
            .as_ref()
            .is_some_and(ConfettiSystem::is_active)
    }

    fn paint(&mut self, ctx: &mut dyn DrawCtx) {
        let (w, h) = (self.bounds.width, self.bounds.height);
        let Some(outcome) = self.state.outcome() else {
            return;
        };
        let rec = &outcome.record;
        let cx = w / 2.0;

        // Trophy. The block (trophy, headline, tiles, best-streak line) is centred vertically.
        let r = (h * 0.11).clamp(40.0, 64.0);
        let block = r * 2.7 + 290.0;
        let top = h - ((h - block) / 2.0).max(30.0);
        let ty = top - r;
        let color = if rec.completed {
            theme::GOLD
        } else {
            theme::REST
        };
        ctx.set_fill_color(color.with_alpha(0.14));
        ctx.begin_path();
        ctx.circle(cx, ty, r * 1.35);
        ctx.fill();
        ctx.set_fill_color(color.with_alpha(0.25));
        ctx.begin_path();
        ctx.circle(cx, ty, r);
        ctx.fill();
        ctx.set_fill_color(color);
        let icon = if rec.completed { fa::TROPHY } else { fa::STAR };
        text_centered(ctx, &self.fonts.bold, r * 0.95, &icon.to_string(), cx, ty);

        let headline = if rec.completed {
            "Workout complete!"
        } else {
            "Nice effort!"
        };
        let hy = ty - r * 1.35 - 30.0;
        ctx.set_fill_color(theme::TEXT);
        let size = fit_size(ctx, &self.fonts.bold, headline, w - 32.0, 34.0, 20.0);
        text_centered(ctx, &self.fonts.bold, size, headline, cx, hy);
        let sub = if rec.completed {
            "Every exercise, start to finish. Great job."
        } else {
            "Every rep counts. Come back tomorrow for the full seven."
        };
        ctx.set_fill_color(theme::TEXT_DIM);
        let sub_size = fit_size(ctx, &self.fonts.ui, sub, w - 32.0, 16.0, 11.0);
        text_centered(ctx, &self.fonts.ui, sub_size, sub, cx, hy - 32.0);

        // Stat tiles.
        let tiles = [
            (
                fa::CLOCK_O,
                format_duration(u64::from(rec.duration_secs)),
                "time",
            ),
            (
                fa::BOLT,
                format!("{}/{}", rec.exercises_done, rec.exercises_total),
                "exercises",
            ),
            (fa::FIRE, outcome.streak.to_string(), "day streak"),
        ];
        let tw = ((w - 32.0 - 20.0) / 3.0).min(150.0);
        let total = tw * 3.0 + 20.0;
        let x0 = cx - total / 2.0;
        let tile_h = 96.0;
        let tile_y = hy - 64.0 - tile_h;
        for (i, (icon, value, label)) in tiles.iter().enumerate() {
            let x = x0 + i as f64 * (tw + 10.0);
            fill_round_rect(ctx, Rect::new(x, tile_y, tw, tile_h), 16.0, theme::CARD);
            ctx.set_fill_color(if i == 2 { theme::GOLD } else { theme::WORK });
            text_centered(
                ctx,
                &self.fonts.bold,
                16.0,
                &icon.to_string(),
                x + tw / 2.0,
                tile_y + tile_h - 22.0,
            );
            ctx.set_fill_color(theme::TEXT);
            let vs = fit_size(ctx, &self.fonts.bold, value, tw - 12.0, 24.0, 12.0);
            text_centered(
                ctx,
                &self.fonts.bold,
                vs,
                value,
                x + tw / 2.0,
                tile_y + tile_h / 2.0 - 4.0,
            );
            ctx.set_fill_color(theme::TEXT_DIM);
            text_centered(
                ctx,
                &self.fonts.ui,
                12.0,
                label,
                x + tw / 2.0,
                tile_y + 16.0,
            );
        }
        if outcome.new_best {
            ctx.set_fill_color(theme::GOLD);
            let text = format!("{}  New best streak: {} days!", fa::STAR, outcome.streak);
            text_centered(ctx, &self.fonts.bold, 16.0, &text, cx, tile_y - 26.0);
        }

        // Confetti over everything, once.
        let now = Instant::now();
        let dt = self
            .last
            .map(|l| now.saturating_duration_since(l).as_secs_f64().min(0.05))
            .unwrap_or(0.0);
        self.last = Some(now);
        if !self.burst_done && w > 0.0 && rec.completed {
            self.burst_done = true;
            let area = Rect::new(0.0, h * 0.55, w, h * 0.45);
            self.confetti = Some(ConfettiSystem::burst(area, 160, &theme::CONFETTI, 7));
        }
        if let Some(c) = self.confetti.as_mut() {
            if c.tick(dt) {
                c.paint(ctx);
            } else {
                self.confetti = None;
            }
        }
    }

    fn on_event(&mut self, _event: &Event) -> EventResult {
        EventResult::Ignored
    }
}

/// The finish screen.
pub fn build(state: &AppState, fonts: &Fonts) -> Box<dyn Widget> {
    let celebration = Celebration {
        bounds: Rect::default(),
        children: Vec::new(),
        base: WidgetBase::new()
            .with_h_anchor(HAnchor::STRETCH)
            .with_v_anchor(VAnchor::STRETCH),
        state: state.clone(),
        fonts: fonts.clone(),
        confetti: None,
        burst_done: false,
        last: None,
    };
    let s = state.clone();
    let done = Button::new(format!("{}  Done", fa::CHECK), Arc::clone(&fonts.bold))
        .with_font_size(19.0)
        .with_theme(accent_button_theme())
        .with_h_anchor(HAnchor::STRETCH)
        .with_min_size(Size::new(0.0, 58.0))
        .with_margin(Insets::from_sides(0.0, 0.0, 0.0, 10.0))
        .on_click(move || s.go(Screen::Home));
    let s = state.clone();
    let history = Button::new(
        format!("{}  See your history", fa::CALENDAR),
        Arc::clone(&fonts.bold),
    )
    .with_font_size(16.0)
    .with_theme(quiet_button_theme())
    .with_h_anchor(HAnchor::STRETCH)
    .with_min_size(Size::new(0.0, 50.0))
    .on_click(move || s.go(Screen::History));
    let buttons = FlexColumn::new()
        .with_h_anchor(HAnchor::STRETCH)
        .with_inner_padding(Insets::from_sides(20.0, 20.0, 0.0, 24.0))
        .add(Box::new(done))
        .add(Box::new(history));
    Box::new(
        FlexColumn::new()
            .with_h_anchor(HAnchor::STRETCH)
            .with_v_anchor(VAnchor::STRETCH)
            .add_flex(Box::new(celebration), 1.0)
            .add(Box::new(super::home::centered(Box::new(buttons), 460.0))),
    )
}
