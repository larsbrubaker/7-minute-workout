//! The workout screen: the live view ([`WorkoutView`]: progress strip, phase, exercise name and
//! form cue, the animated figure and the countdown ring) above the control row (end, back,
//! pause / resume, skip, voice).
//!
//! `WorkoutView` drives the clock: each paint calls `AppState::tick`, which advances the
//! session and plays its cues, and while the workout runs it asks for the next frame. The
//! layout adapts: on a tall phone the figure sits above the ring; on a wide screen they sit
//! side by side.

use std::sync::Arc;

use agg_gui::animation::request_draw;
use agg_gui::text::Font;
use agg_gui::{
    Color, DrawCtx, Event, EventResult, FlexColumn, HAnchor, LineCap, Rect, Size, SizedBox,
    VAnchor, Widget, WidgetBase,
};
use web_time::Instant;

use crate::figure::{motion, paint_room, paint_scene, Motion};
use crate::fonts::{fa, Fonts};
use crate::plan::{format_clock, SegmentKind};
use crate::session::Session;
use crate::state::AppState;
use crate::theme;
use crate::widget_common;

use super::kit::{
    fill_round_rect, fit_size, text_centered, text_left, text_right, wrap_lines, IconButton,
};

/// The phase colour of a segment.
pub fn phase_color(kind: SegmentKind) -> Color {
    match kind {
        SegmentKind::GetReady { .. } => theme::READY,
        SegmentKind::Exercise { .. } => theme::WORK,
        SegmentKind::Rest { .. } => theme::REST,
    }
}

/// Everything the view paints, copied out of the session so the state is not borrowed while
/// painting.
struct Snapshot {
    kind: SegmentKind,
    name: &'static str,
    cue: &'static str,
    id: crate::exercises::ExerciseId,
    exercise: crate::exercises::Exercise,
    remaining: f64,
    fraction: f64,
    total_remaining: f64,
    number: usize,
    count: usize,
    paused: bool,
    /// Where the figure is in its motion (`Session::figure_time`).
    figure_t: f64,
    mirror: bool,
    /// Per exercise segment: (completed, is current, fraction done).
    strip: Vec<(bool, bool, f64)>,
}

fn snapshot(s: &Session) -> Snapshot {
    let seg = s.segment();
    let ex = s.featured();
    let current = s.segment_index();
    let strip = s
        .plan()
        .segments
        .iter()
        .enumerate()
        .filter(|(_, g)| g.is_exercise())
        .map(|(i, _)| {
            let is_current = i == current;
            let frac = if is_current { s.fraction() } else { 0.0 };
            (s.segment_completed(i), is_current, frac)
        })
        .collect();
    Snapshot {
        kind: seg.kind,
        name: ex.name,
        cue: ex.cue,
        id: ex.id,
        exercise: *ex,
        remaining: s.remaining(),
        fraction: s.fraction(),
        total_remaining: s.total_remaining(),
        number: s.exercise_number().min(s.plan().exercise_count()),
        count: s.plan().exercise_count(),
        paused: s.is_paused(),
        figure_t: s.figure_time(),
        mirror: seg.is_exercise() && ex.switch_sides && s.fraction() >= 0.5,
        strip,
    }
}

/// See the module docs.
pub struct WorkoutView {
    bounds: Rect,
    children: Vec<Box<dyn Widget>>,
    base: WidgetBase,
    state: AppState,
    fonts: Fonts,
    motion: Option<(crate::exercises::ExerciseId, Motion)>,
}

impl WorkoutView {
    pub fn new(state: AppState, fonts: Fonts) -> Self {
        Self {
            bounds: Rect::default(),
            children: Vec::new(),
            base: WidgetBase::new()
                .with_h_anchor(HAnchor::STRETCH)
                .with_v_anchor(VAnchor::STRETCH),
            state,
            fonts,
            motion: None,
        }
    }

    fn motion_for(&mut self, id: crate::exercises::ExerciseId) -> &Motion {
        if self.motion.as_ref().map(|(m, _)| *m) != Some(id) {
            self.motion = Some((id, motion(id)));
        }
        // Just set above.
        &self.motion.as_ref().expect("motion cached").1
    }

    fn paint_strip(&self, ctx: &mut dyn DrawCtx, snap: &Snapshot, x: f64, y: f64, w: f64) {
        let n = snap.strip.len().max(1) as f64;
        let gap = if n > 20.0 { 2.0 } else { 4.0 };
        let seg_w = (w - gap * (n - 1.0)) / n;
        let h = 6.0;
        for (i, (done, current, frac)) in snap.strip.iter().enumerate() {
            let sx = x + i as f64 * (seg_w + gap);
            let r = Rect::new(sx, y, seg_w, h);
            fill_round_rect(ctx, r, 3.0, theme::CARD_HI);
            let fill = if *done {
                1.0
            } else if *current {
                *frac
            } else {
                0.0
            };
            if fill > 0.0 {
                let c = if *done {
                    theme::WORK
                } else {
                    phase_color(snap.kind)
                };
                fill_round_rect(ctx, Rect::new(sx, y, seg_w * fill, h), 3.0, c);
            }
        }
    }

    fn paint_ring(&self, ctx: &mut dyn DrawCtx, snap: &Snapshot, cx: f64, cy: f64, radius: f64) {
        let color = phase_color(snap.kind);
        let width = (radius * 0.13).max(6.0);
        // Glow, which beats on each of the last three seconds.
        let left_secs = snap.remaining.max(0.0);
        let beat = if left_secs < 3.0 && left_secs > 0.0 && !snap.paused {
            (left_secs.ceil() - left_secs) as f32
        } else {
            1.0
        };
        let beat = 1.0 - beat;
        for (grow, alpha) in [(1.5, 0.05), (1.1, 0.07)] {
            ctx.set_fill_color(color.with_alpha(alpha + 0.16 * beat));
            ctx.begin_path();
            ctx.circle(cx, cy, radius + width * grow);
            ctx.fill();
        }
        ctx.set_fill_color(theme::BG);
        ctx.begin_path();
        ctx.circle(cx, cy, radius);
        ctx.fill();
        ctx.set_line_cap(LineCap::Round);
        ctx.set_line_width(width);
        ctx.set_stroke_color(theme::CARD_HI);
        ctx.begin_path();
        ctx.circle(cx, cy, radius);
        ctx.stroke();
        let left = 1.0 - snap.fraction;
        if left > 0.001 {
            let start = std::f64::consts::FRAC_PI_2;
            let end = start - left * std::f64::consts::TAU;
            ctx.set_stroke_color(color);
            ctx.begin_path();
            ctx.arc_to(cx, cy, radius, start, end, false);
            ctx.stroke();
            // A bright bead at the moving end.
            ctx.set_fill_color(theme::TEXT);
            ctx.begin_path();
            ctx.circle(
                cx + radius * end.cos(),
                cy + radius * end.sin(),
                width * 0.26,
            );
            ctx.fill();
        }
        let secs = snap.remaining.max(0.0).ceil() as u64;
        ctx.set_fill_color(theme::TEXT);
        let digits = secs.to_string();
        text_centered(
            ctx,
            &self.fonts.bold,
            radius * 0.78,
            &digits,
            cx,
            cy + radius * 0.08,
        );
        let caption = if snap.paused {
            "PAUSED"
        } else {
            match snap.kind {
                SegmentKind::GetReady { .. } => "GET READY",
                SegmentKind::Exercise { .. } => "SECONDS",
                SegmentKind::Rest { .. } => "REST",
            }
        };
        ctx.set_fill_color(if snap.paused {
            theme::READY
        } else {
            theme::TEXT_DIM
        });
        text_centered(
            ctx,
            &self.fonts.bold,
            (radius * 0.14).clamp(10.0, 18.0),
            caption,
            cx,
            cy - radius * 0.45,
        );
    }

    /// Phase pill, exercise title and cue, top-aligned at `top`; returns the bottom edge.
    fn paint_heading(
        &self,
        ctx: &mut dyn DrawCtx,
        snap: &Snapshot,
        x: f64,
        top: f64,
        w: f64,
        compact: bool,
    ) -> f64 {
        let color = phase_color(snap.kind);
        let label = match snap.kind {
            SegmentKind::GetReady { .. } => "GET READY · FIRST UP".to_string(),
            SegmentKind::Exercise { .. } => format!("EXERCISE {} OF {}", snap.number, snap.count),
            SegmentKind::Rest {
                round_break: true, ..
            } => "ROUND BREAK · NEXT UP".to_string(),
            SegmentKind::Rest { .. } => "REST · NEXT UP".to_string(),
        };
        let pill_size = 12.0;
        let tw = super::kit::text_width(ctx, &self.fonts.bold, pill_size, &label);
        let pill = Rect::new(x + (w - tw - 24.0) / 2.0, top - 26.0, tw + 24.0, 24.0);
        fill_round_rect(ctx, pill, 12.0, color.with_alpha(0.18));
        ctx.set_fill_color(color);
        text_centered(
            ctx,
            &self.fonts.bold,
            pill_size,
            &label,
            pill.x + pill.width / 2.0,
            pill.y + 12.0,
        );

        let max_title = if compact { 28.0 } else { 38.0 };
        let size = fit_size(ctx, &self.fonts.bold, snap.name, w - 16.0, max_title, 18.0);
        let title_cy = pill.y - 10.0 - size * 0.62;
        ctx.set_fill_color(theme::TEXT);
        text_centered(
            ctx,
            &self.fonts.bold,
            size,
            snap.name,
            x + w / 2.0,
            title_cy,
        );

        let cue_size = if compact { 14.0 } else { 16.0 };
        let mut y = title_cy - size * 0.62 - 6.0;
        ctx.set_fill_color(theme::TEXT_DIM);
        for line in wrap_lines(ctx, &self.fonts.ui, cue_size, snap.cue, w - 24.0)
            .iter()
            .take(2)
        {
            y -= cue_size * 1.35;
            text_centered(
                ctx,
                &self.fonts.ui,
                cue_size,
                line,
                x + w / 2.0,
                y + cue_size * 0.6,
            );
        }
        y
    }
}

impl Widget for WorkoutView {
    widget_common!("WorkoutView");

    fn layout(&mut self, available: Size) -> Size {
        available
    }

    fn needs_draw(&self) -> bool {
        self.state.is_running()
    }

    fn paint(&mut self, ctx: &mut dyn DrawCtx) {
        let now = Instant::now();
        self.state.tick(now);
        let Some(snap) = self.state.with_session(snapshot) else {
            return;
        };
        if !snap.paused {
            request_draw();
        }

        let (w, h) = (self.bounds.width, self.bounds.height);
        let pad = if w < 500.0 { 16.0 } else { 28.0 };
        let content_w = (w - 2.0 * pad).min(1100.0);
        let x0 = (w - content_w) / 2.0;

        // Top strip and time left.
        let strip_y = h - pad - 6.0;
        self.paint_strip(ctx, &snap, x0, strip_y, content_w);
        ctx.set_fill_color(theme::TEXT_DIM);
        let info_cy = strip_y - 16.0;
        text_left(
            ctx,
            &self.fonts.ui,
            13.0,
            &format!("{} / {}", snap.number, snap.count),
            x0,
            info_cy,
        );
        text_right(
            ctx,
            &self.fonts.ui,
            13.0,
            &format!("{} left", format_clock(snap.total_remaining)),
            x0 + content_w,
            info_cy,
        );

        let wide = w > h * 1.15 && w > 640.0;
        let compact = h < 620.0;
        let heading_bottom = self.paint_heading(ctx, &snap, x0, info_cy - 18.0, content_w, compact);

        // The figure keeps one look in every phase (the ring and pill show the phase).
        let style = theme::figure_style(theme::WORK);
        let exercise = snap.exercise;
        let mirror = snap.mirror;
        let figure_t = snap.figure_t;
        let body = Rect::new(x0, 8.0, content_w, (heading_bottom - 16.0).max(40.0));
        let (figure_rect, ring) = if wide {
            let ring_r = (body.height * 0.36).min(body.width * 0.17);
            let fig = Rect::new(body.x, body.y, body.width * 0.6, body.height);
            (
                fig,
                (
                    body.x + body.width * 0.8,
                    body.y + body.height / 2.0,
                    ring_r,
                ),
            )
        } else {
            let ring_r = (body.width * 0.27).min(body.height * 0.2).max(36.0);
            let ring_h = ring_r * 2.0 + ring_r * 0.4;
            let fig = Rect::new(
                body.x,
                body.y + ring_h,
                body.width,
                (body.height - ring_h).max(30.0),
            );
            (
                fig,
                (body.x + body.width / 2.0, body.y + ring_h / 2.0, ring_r),
            )
        };
        let m = self.motion_for(snap.id);
        paint_room(
            ctx,
            figure_rect,
            figure_rect,
            20.0,
            &exercise,
            m,
            phase_color(snap.kind),
            260.0,
        );
        let skeleton = m.sample(figure_t);
        paint_scene(
            ctx,
            figure_rect,
            &exercise,
            m,
            &skeleton,
            &style,
            mirror,
            260.0,
        );
        self.paint_ring(ctx, &snap, ring.0, ring.1, ring.2);
    }

    fn on_event(&mut self, _event: &Event) -> EventResult {
        EventResult::Ignored
    }
}

/// The control buttons, centred in a row with even gaps (narrowing the gaps on a small phone).
struct ControlRow {
    bounds: Rect,
    children: Vec<Box<dyn Widget>>,
    base: WidgetBase,
}

impl ControlRow {
    fn new(children: Vec<Box<dyn Widget>>) -> Self {
        Self {
            bounds: Rect::default(),
            children,
            base: WidgetBase::new().with_h_anchor(HAnchor::STRETCH),
        }
    }
}

impl Widget for ControlRow {
    widget_common!("ControlRow");

    fn layout(&mut self, available: Size) -> Size {
        let sizes: Vec<Size> = self
            .children
            .iter_mut()
            .map(|c| c.layout(available))
            .collect();
        let widths: f64 = sizes.iter().map(|s| s.width).sum();
        let height = sizes.iter().map(|s| s.height).fold(0.0, f64::max);
        let n = sizes.len().max(2) as f64;
        let gap = ((available.width - 16.0 - widths) / (n - 1.0)).clamp(4.0, 18.0);
        let total = widths + gap * (n - 1.0);
        let mut x = ((available.width - total) / 2.0).max(0.0);
        for (child, size) in self.children.iter_mut().zip(&sizes) {
            child.set_bounds(Rect::new(
                x,
                (height - size.height) / 2.0,
                size.width,
                size.height,
            ));
            x += size.width + gap;
        }
        Size::new(available.width, height)
    }

    fn paint(&mut self, _ctx: &mut dyn DrawCtx) {}

    fn on_event(&mut self, _event: &Event) -> EventResult {
        EventResult::Ignored
    }
}

/// The workout screen: [`WorkoutView`] over the control row.
pub fn build(state: &AppState, fonts: &Fonts) -> Box<dyn Widget> {
    let icons: Arc<Font> = Arc::clone(&fonts.bold);
    let s = state.clone();
    let end = IconButton::new(
        Arc::clone(&icons),
        52.0,
        || fa::TIMES,
        move || s.end_workout(),
    );
    let s = state.clone();
    let back = IconButton::new(
        Arc::clone(&icons),
        58.0,
        || fa::STEP_BACKWARD,
        move || s.skip_back(),
    );
    let s = state.clone();
    let s2 = state.clone();
    let s3 = state.clone();
    let play = IconButton::new(
        Arc::clone(&icons),
        78.0,
        move || {
            if s.with_session(Session::is_paused).unwrap_or(false) {
                fa::PLAY
            } else {
                fa::PAUSE
            }
        },
        move || s2.toggle_pause(),
    )
    .with_fill(move || {
        let kind = s3
            .with_session(|s| s.segment().kind)
            .unwrap_or(SegmentKind::GetReady {
                first: crate::exercises::ExerciseId::JumpingJacks,
            });
        phase_color(kind)
    })
    .with_icon_color(theme::BG);
    let s = state.clone();
    let play = play.with_icon_dx(move || {
        if s.with_session(Session::is_paused).unwrap_or(false) {
            0.03
        } else {
            0.0
        }
    });
    let s = state.clone();
    let next = IconButton::new(
        Arc::clone(&icons),
        58.0,
        || fa::STEP_FORWARD,
        move || s.skip_next(),
    );
    let s = state.clone();
    let s2 = state.clone();
    let voice = IconButton::new(
        Arc::clone(&icons),
        52.0,
        move || {
            if s.settings().voice {
                fa::VOLUME_UP
            } else {
                fa::VOLUME_OFF
            }
        },
        move || s2.toggle_voice(),
    );

    let controls = ControlRow::new(vec![
        Box::new(end),
        Box::new(back),
        Box::new(play),
        Box::new(next),
        Box::new(voice),
    ]);

    Box::new(
        FlexColumn::new()
            .with_h_anchor(HAnchor::STRETCH)
            .with_v_anchor(VAnchor::STRETCH)
            .add_flex(
                Box::new(WorkoutView::new(state.clone(), fonts.clone())),
                1.0,
            )
            .add(Box::new(controls))
            .add(Box::new(SizedBox::new().with_height(18.0))),
    )
}
