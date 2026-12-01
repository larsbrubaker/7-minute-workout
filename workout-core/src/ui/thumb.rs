//! An exercise picture that comes alive: it shows the exercise's hero pose, and plays the
//! motion while the pointer is over it (or after a tap on a phone), so a list of exercises
//! can be browsed by watching each one. Used by the home screen's rows, the routine editor
//! and the Add menu (`settings/routine.rs`).

use agg_gui::animation::request_draw;
use agg_gui::{DrawCtx, Rect};
use web_time::Instant;

use crate::exercises::{Exercise, ExerciseId};
use crate::figure::{motion, paint_scene, Motion};
use crate::theme;

/// See the module docs.
pub struct Thumb {
    pub exercise: Exercise,
    motion: Motion,
    /// When it started playing; `None` while still.
    since: Option<Instant>,
}

impl Thumb {
    pub fn new(id: ExerciseId) -> Self {
        Self {
            exercise: *id.info(),
            motion: motion(id),
            since: None,
        }
    }

    pub fn id(&self) -> ExerciseId {
        self.exercise.id
    }

    pub fn is_playing(&self) -> bool {
        self.since.is_some()
    }

    /// Start or stop the motion; returns whether that changed anything.
    pub fn set_playing(&mut self, on: bool) -> bool {
        match (on, self.since.is_some()) {
            (true, false) => {
                self.since = Some(Instant::now());
                request_draw();
                true
            }
            (false, true) => {
                self.since = None;
                request_draw();
                true
            }
            _ => false,
        }
    }

    /// Paint the picture into `rect` (a rounded card, then the scene). While playing it asks
    /// for the next frame.
    pub fn paint(&self, ctx: &mut dyn DrawCtx, rect: Rect, max_scale: f64) {
        super::kit::fill_round_rect(ctx, rect, 10.0, theme::CARD_HI);
        let skeleton = match self.since {
            Some(t) => {
                request_draw();
                self.motion
                    .sample(self.motion.hero_time() + t.elapsed().as_secs_f64())
            }
            None => self.motion.hero_skeleton(),
        };
        let style = theme::figure_style(theme::WORK);
        paint_scene(
            ctx,
            rect,
            &self.exercise,
            &self.motion,
            &skeleton,
            &style,
            false,
            max_scale,
        );
    }
}
