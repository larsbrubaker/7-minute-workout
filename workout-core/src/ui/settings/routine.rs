//! Settings ▸ Routine: the exercises of one round, each a tile with its picture. Tap a tile to
//! change that exercise; ▲ ▼ move it; ✕ removes it. "Add an exercise" appends one, and "Reset
//! to the classic circuit" brings back the standard twelve.
//!
//! Changing or adding opens the exercise picker in place of the list (`AppState::picking`):
//! every exercise in the library, the classic circuit first, with a picture and form cue.

use std::sync::Arc;

use agg_gui::{
    Button, DrawCtx, Event, EventResult, FlexColumn, HAnchor, Insets, Rect, Size, Widget,
    WidgetBase,
};

use crate::exercises::{Exercise, ExerciseId, LIBRARY};
use crate::figure::{motion, paint_scene, Motion};
use crate::fonts::{fa, Fonts};
use crate::plan::format_clock;
use crate::settings::MAX_ROUTINE;
use crate::state::{AppState, Pick};
use crate::theme;
use crate::widget_common;

use super::super::home::{accent_button_theme, section_label};
use super::super::kit::{
    fill_round_rect, fit_size, text_left, text_width, wrap_lines, ClickTracker, IconButton,
};
use super::{note, wide_button};

const BUTTON: f64 = 32.0;
const BUTTON_GAP: f64 = 6.0;

/// One exercise as a tappable tile: picture, number, name, focus, and (in the picker) its
/// cue. Trailing child buttons sit at the right and take their own taps: with three (up,
/// down, remove), up and down stack in one column so a phone keeps room for the name.
pub struct ExerciseTile {
    bounds: Rect,
    children: Vec<Box<dyn Widget>>,
    base: WidgetBase,
    fonts: Fonts,
    exercise: Exercise,
    motion: Motion,
    /// 1-based position, shown before the focus tag.
    number: Option<usize>,
    /// Show the form cue (picker tiles).
    detail: bool,
    /// Outline it (the exercise being replaced).
    selected: bool,
    on_click: Box<dyn FnMut()>,
    click: ClickTracker,
}

impl ExerciseTile {
    pub fn new(fonts: Fonts, id: ExerciseId, on_click: impl FnMut() + 'static) -> Self {
        Self {
            bounds: Rect::default(),
            children: Vec::new(),
            base: WidgetBase::new()
                .with_h_anchor(HAnchor::STRETCH)
                .with_margin(Insets::from_sides(0.0, 0.0, 0.0, 8.0)),
            fonts,
            exercise: *id.info(),
            motion: motion(id),
            number: None,
            detail: false,
            selected: false,
            on_click: Box::new(on_click),
            click: ClickTracker::default(),
        }
    }

    pub fn numbered(mut self, n: usize) -> Self {
        self.number = Some(n);
        self
    }

    pub fn detailed(mut self) -> Self {
        self.detail = true;
        self
    }

    pub fn selected(mut self, on: bool) -> Self {
        self.selected = on;
        self
    }

    pub fn with_button(mut self, b: IconButton) -> Self {
        self.children.push(Box::new(b));
        self
    }

    /// Columns of trailing buttons: the first two share one when there are three.
    fn button_columns(&self) -> usize {
        match self.children.len() {
            3 => 2,
            n => n,
        }
    }

    /// Width the trailing buttons take.
    fn buttons_width(&self) -> f64 {
        match self.button_columns() {
            0 => 0.0,
            n => n as f64 * (BUTTON + BUTTON_GAP) + 6.0,
        }
    }
}

impl Widget for ExerciseTile {
    widget_common!("ExerciseTile");

    fn layout(&mut self, available: Size) -> Size {
        let h = if self.detail { 88.0 } else { 74.0 };
        let n = self.children.len();
        let stacked = n == 3;
        let right = available.width - 10.0 - BUTTON;
        let mid = (h - BUTTON) / 2.0;
        for (i, child) in self.children.iter_mut().enumerate() {
            child.layout(Size::new(BUTTON, BUTTON));
            let (x, y) = if stacked {
                // Up over down in the left column, remove on its own at the right.
                match i {
                    0 => (right - BUTTON - BUTTON_GAP, mid + BUTTON / 2.0 + 2.0),
                    1 => (right - BUTTON - BUTTON_GAP, mid - BUTTON / 2.0 - 2.0),
                    _ => (right, mid),
                }
            } else {
                let from_right = (n - 1 - i) as f64;
                (right - from_right * (BUTTON + BUTTON_GAP), mid)
            };
            child.set_bounds(Rect::new(x, y, BUTTON, BUTTON));
        }
        Size::new(available.width, h)
    }

    fn paint(&mut self, ctx: &mut dyn DrawCtx) {
        let (w, h) = (self.bounds.width, self.bounds.height);
        let card = Rect::new(0.0, 0.0, w, h);
        let fill = if self.click.is_pressed() {
            theme::CARD_HI
        } else {
            theme::CARD
        };
        fill_round_rect(ctx, card, 14.0, fill);
        if self.selected {
            ctx.set_stroke_color(theme::WORK);
            ctx.set_line_width(2.5);
            ctx.begin_path();
            ctx.rounded_rect(1.25, 1.25, w - 2.5, h - 2.5, 13.0);
            ctx.stroke();
        }
        let pic_w = if self.detail { 84.0 } else { 70.0 };
        let pic = Rect::new(6.0, 6.0, pic_w, h - 12.0);
        fill_round_rect(ctx, pic, 10.0, theme::CARD_HI);
        let style = theme::figure_style(theme::WORK);
        let skeleton = self.motion.hero_skeleton();
        paint_scene(
            ctx,
            pic,
            &self.exercise,
            &self.motion,
            &skeleton,
            &style,
            false,
            100.0,
        );

        let tx = pic.x + pic.width + 12.0;
        let text_w = (w - tx - self.buttons_width() - 8.0).max(20.0);
        let top = h - 18.0;
        let mut tag_x = tx;
        if let Some(n) = self.number {
            ctx.set_fill_color(theme::WORK);
            tag_x += text_left(ctx, &self.fonts.bold, 13.0, &n.to_string(), tx, top) + 8.0;
        }
        ctx.set_fill_color(theme::TEXT_DIM);
        text_left(
            ctx,
            &self.fonts.bold,
            11.0,
            &self.exercise.focus.to_uppercase(),
            tag_x,
            top,
        );
        ctx.set_fill_color(theme::TEXT);
        let name = self.exercise.name;
        let size = fit_size(ctx, &self.fonts.bold, name, text_w, 17.0, 14.0);
        let lines = if text_width(ctx, &self.fonts.bold, size, name) <= text_w || self.detail {
            vec![name.to_string()]
        } else {
            // Too long for one line on a narrow phone: two lines.
            wrap_lines(ctx, &self.fonts.bold, 14.0, name, text_w)
        };
        if lines.len() == 1 {
            text_left(ctx, &self.fonts.bold, size, name, tx, top - 22.0);
        } else {
            for (i, line) in lines.iter().take(2).enumerate() {
                text_left(
                    ctx,
                    &self.fonts.bold,
                    14.0,
                    line,
                    tx,
                    top - 20.0 - i as f64 * 17.0,
                );
            }
        }
        if self.detail {
            ctx.set_fill_color(theme::TEXT_DIM);
            let lines = wrap_lines(ctx, &self.fonts.ui, 12.5, self.exercise.cue, text_w);
            let mut y = top - 44.0;
            for line in lines.iter().take(2) {
                text_left(ctx, &self.fonts.ui, 12.5, line, tx, y);
                y -= 16.0;
            }
        }
    }

    fn on_event(&mut self, event: &Event) -> EventResult {
        let (w, h) = (self.bounds.width, self.bounds.height);
        let limit = w - self.buttons_width();
        let mut clicked = false;
        let result = self.click.handle(
            event,
            |p| p.x >= 0.0 && p.x < limit && p.y >= 0.0 && p.y <= h,
            &mut clicked,
        );
        if clicked {
            agg_gui::animation::request_draw();
            (self.on_click)();
        }
        result.unwrap_or(EventResult::Ignored)
    }
}

/// A small round button on a tile.
fn tile_button(
    fonts: &Fonts,
    icon: char,
    enabled: bool,
    on_click: impl FnMut() + 'static,
) -> IconButton {
    let b = IconButton::new(Arc::clone(&fonts.bold), BUTTON, move || icon, on_click)
        .with_fill(|| theme::CARD_HI);
    if enabled {
        b
    } else {
        b.with_icon_color(theme::TEXT_FAINT)
    }
}

/// The routine list.
fn routine_list(state: &AppState, fonts: &Fonts) -> FlexColumn {
    let settings = state.settings();
    let n = settings.routine.len();
    let mut column = FlexColumn::new().add(note(
        fonts,
        "Tap an exercise to change it. The arrows move it; the cross removes it.",
    ));
    for (i, &id) in settings.routine.iter().enumerate() {
        let s = state.clone();
        let mut tile = ExerciseTile::new(fonts.clone(), id, move || {
            s.open_picker(Some(Pick::Replace(i)));
        })
        .numbered(i + 1);
        let s = state.clone();
        tile = tile.with_button(tile_button(fonts, fa::CHEVRON_UP, i > 0, move || {
            s.move_exercise(i, -1)
        }));
        let s = state.clone();
        tile = tile.with_button(tile_button(fonts, fa::CHEVRON_DOWN, i + 1 < n, move || {
            s.move_exercise(i, 1)
        }));
        let s = state.clone();
        tile = tile.with_button(tile_button(fonts, fa::TIMES, n > 1, move || {
            s.remove_exercise(i)
        }));
        column = column.add(Box::new(tile));
    }
    let plan = state.plan();
    column = column.add(note(
        fonts,
        &format!(
            "{n} exercises · {} with your timing",
            format_clock(plan.total_secs())
        ),
    ));
    if n < MAX_ROUTINE {
        let s = state.clone();
        column = column.add(Box::new(
            Button::new(
                format!("{}  Add an exercise", fa::PLUS),
                Arc::clone(&fonts.bold),
            )
            .with_font_size(16.0)
            .with_theme(accent_button_theme())
            .with_h_anchor(HAnchor::STRETCH)
            .with_min_size(Size::new(0.0, 52.0))
            .with_margin(Insets::from_sides(0.0, 0.0, 4.0, 10.0))
            .on_click(move || s.open_picker(Some(Pick::Append))),
        ));
    }
    if !settings.is_classic_routine() {
        let s = state.clone();
        column = column.add(Box::new(wide_button(
            fonts,
            format!("{}  Reset to the classic circuit", fa::UNDO),
            move || s.reset_routine(),
        )));
    }
    column
}

/// The exercise picker, for `pick`.
fn picker(state: &AppState, fonts: &Fonts, pick: Pick) -> FlexColumn {
    let routine = state.settings().routine;
    let (title, current) = match pick {
        Pick::Replace(i) => {
            let name = routine.get(i).map(|id| id.info().name).unwrap_or("");
            (
                format!("Change exercise {}: {name}", i + 1),
                routine.get(i).copied(),
            )
        }
        Pick::Append => (
            format!("Add exercise {} to the end", routine.len() + 1),
            None,
        ),
    };
    let s = state.clone();
    let mut column = FlexColumn::new()
        .add(note(fonts, &title))
        .add(Box::new(wide_button(
            fonts,
            format!("{}  Cancel", fa::TIMES),
            move || s.open_picker(None),
        )));
    let tile = |id: ExerciseId| {
        let s = state.clone();
        ExerciseTile::new(fonts.clone(), id, move || s.pick_exercise(id))
            .detailed()
            .selected(Some(id) == current)
    };
    column = column.add(section_label(fonts, "THE CLASSIC CIRCUIT"));
    for ex in LIBRARY.iter().filter(|e| e.id.is_classic()) {
        column = column.add(Box::new(tile(ex.id)));
    }
    column = column.add(section_label(fonts, "MORE EXERCISES"));
    for ex in LIBRARY.iter().filter(|e| !e.id.is_classic()) {
        column = column.add(Box::new(tile(ex.id)));
    }
    column
}

/// The Routine tab.
pub fn build(state: &AppState, fonts: &Fonts) -> FlexColumn {
    match state.picking() {
        Some(pick) => picker(state, fonts, pick),
        None => routine_list(state, fonts),
    }
}
