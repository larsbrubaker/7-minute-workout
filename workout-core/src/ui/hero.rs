//! The home screen's moving picture: the athlete goes through the routine, a few seconds of each
//! exercise, in the same lit room as the workout screen.
//!
//! It plays for a while after the screen opens or the pointer moves over it, then holds still,
//! so a phone left on the home screen is not drawing all day.

use agg_gui::animation::request_draw;
use agg_gui::{DrawCtx, Event, EventResult, HAnchor, Insets, Rect, Size, Widget, WidgetBase};
use web_time::Instant;

use super::kit::{fill_round_rect, fit_size, text_left, text_right};
use crate::exercises::ExerciseId;
use crate::figure::{motion, paint_room, paint_scene, Motion};
use crate::fonts::Fonts;
use crate::theme;
use crate::widget_common;

/// Height of the picture.
pub const HERO_HEIGHT: f64 = 196.0;
/// About how long each exercise shows (it always ends on a whole loop).
const EACH_SECS: f64 = 3.0;
/// How long it plays before it holds still.
const PLAY_SECS: f64 = 30.0;

/// See the module docs.
pub struct RoutineHero {
    bounds: Rect,
    children: Vec<Box<dyn Widget>>,
    base: WidgetBase,
    fonts: Fonts,
    /// Each exercise's motion and how long it shows.
    acts: Vec<(ExerciseId, Motion, f64)>,
    /// Seconds played before `since`.
    played: f64,
    /// When it last started playing; `None` while still.
    since: Option<Instant>,
}

impl RoutineHero {
    pub fn new(fonts: Fonts, routine: &[ExerciseId]) -> Self {
        let acts = routine
            .iter()
            .map(|&id| {
                let m = motion(id);
                let period = m.period().max(0.1);
                let secs = period * (EACH_SECS / period).round().max(1.0);
                (id, m, secs)
            })
            .collect();
        Self {
            bounds: Rect::default(),
            children: Vec::new(),
            base: WidgetBase::new()
                .with_h_anchor(HAnchor::STRETCH)
                .with_margin(Insets::from_sides(0.0, 0.0, 14.0, 0.0)),
            fonts,
            acts,
            played: 0.0,
            since: Some(Instant::now()),
        }
    }

    /// The act showing `t` seconds in, and how far into it that is.
    fn act_at(&self, t: f64) -> Option<(usize, f64)> {
        let total: f64 = self.acts.iter().map(|a| a.2).sum();
        if total <= 0.0 {
            return None;
        }
        let mut t = t.rem_euclid(total);
        for (i, act) in self.acts.iter().enumerate() {
            if t < act.2 {
                return Some((i, t));
            }
            t -= act.2;
        }
        Some((0, 0.0))
    }
}

impl Widget for RoutineHero {
    widget_common!("RoutineHero");

    fn layout(&mut self, available: Size) -> Size {
        Size::new(available.width, HERO_HEIGHT)
    }

    fn paint(&mut self, ctx: &mut dyn DrawCtx) {
        if let Some(since) = self.since {
            let ran = since.elapsed().as_secs_f64();
            if ran >= PLAY_SECS {
                self.played += ran;
                self.since = None;
            } else {
                request_draw();
            }
        }
        let t = self.played + self.since.map_or(0.0, |s| s.elapsed().as_secs_f64());
        let Some((i, into)) = self.act_at(t) else {
            return;
        };
        let (id, m, secs) = &self.acts[i];
        let ex = id.info();
        let card = Rect::new(0.0, 0.0, self.bounds.width, self.bounds.height);
        // The caption runs along the bottom; the figure stands above it.
        let scene = Rect::new(0.0, 26.0, card.width, card.height - 28.0);
        paint_room(ctx, card, scene, 20.0, ex, m, theme::WORK, 150.0);
        paint_scene(
            ctx,
            scene,
            ex,
            m,
            &m.sample(m.hero_time() + into),
            &theme::figure_style(theme::WORK),
            false,
            150.0,
        );
        ctx.set_fill_color(theme::TEXT);
        let size = fit_size(
            ctx,
            &self.fonts.bold,
            ex.name,
            card.width - 90.0,
            14.0,
            10.0,
        );
        text_left(ctx, &self.fonts.bold, size, ex.name, 16.0, 20.0);
        ctx.set_fill_color(theme::TEXT_DIM);
        text_right(
            ctx,
            &self.fonts.ui,
            12.0,
            &format!("{} of {}", i + 1, self.acts.len()),
            card.width - 16.0,
            20.0,
        );
        let bar = card.width - 32.0;
        let done = (i as f64 + into / secs) / self.acts.len() as f64;
        fill_round_rect(
            ctx,
            Rect::new(16.0, 7.0, bar, 3.0),
            1.5,
            theme::TEXT.with_alpha(0.12),
        );
        fill_round_rect(
            ctx,
            Rect::new(16.0, 7.0, (bar * done).max(3.0), 3.0),
            1.5,
            theme::WORK,
        );
    }

    fn on_event(&mut self, event: &Event) -> EventResult {
        if let Event::MouseMove { pos } = event {
            let (w, h) = (self.bounds.width, self.bounds.height);
            let over = pos.x >= 0.0 && pos.x <= w && pos.y >= 0.0 && pos.y <= h;
            if over && self.since.is_none() {
                self.since = Some(Instant::now());
                request_draw();
            }
        }
        EventResult::Ignored
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::exercises::CLASSIC;

    #[test]
    fn it_shows_every_exercise_in_order_in_whole_loops() {
        let fonts = crate::install_theme_and_fonts(1.0).expect("fonts");
        let hero = RoutineHero::new(fonts, &CLASSIC);
        let mut t = 0.0;
        for (i, (id, m, secs)) in hero.acts.iter().enumerate() {
            assert_eq!(*id, CLASSIC[i]);
            assert_eq!(hero.act_at(t + 0.01).map(|a| a.0), Some(i));
            let loops = secs / m.period();
            assert!((loops - loops.round()).abs() < 1e-9 && loops >= 1.0);
            t += secs;
        }
        assert_eq!(hero.act_at(t + 0.01).map(|a| a.0), Some(0), "round again");
    }
}
