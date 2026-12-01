//! Settings ▸ Routine, all on one page: the exercises of a round as rows in an agg-gui
//! `ReorderList` (drag a row by its grip, or anywhere with a mouse, to move it; × removes it),
//! then Add exercise (a menu of every exercise; picking one adds it at the end), Undo and
//! back to the classic circuit.
//!
//! Every picture plays its exercise's motion while the pointer is over it (or after a tap
//! on a phone), via `ui::thumb::Thumb`.

use std::sync::Arc;

use agg_gui::{
    Button, DrawCtx, Event, EventResult, FlexColumn, FlexRow, HAnchor, Insets, MouseButton, Point,
    Rect, ReorderList, Size, Widget, WidgetBase,
};

use crate::exercises::{ExerciseId, LIBRARY};
use crate::fonts::{fa, Fonts};
use crate::plan::format_clock;
use crate::settings::MAX_ROUTINE;
use crate::state::AppState;
use crate::theme;
use crate::widget_common;

use super::super::home::{accent_button_theme, quiet_button_theme};
use super::super::kit::{
    fill_round_rect, fit_size, text_centered, text_left, text_width, wrap_lines, IconButton,
};
use super::super::thumb::Thumb;
use super::note;

/// Height of a routine row.
const ROW_H: f64 = 72.0;
/// Width of the grip strip at a row's left (a finger drag there moves the row).
pub const GRIP_W: f64 = 40.0;
const REMOVE: f64 = 36.0;

/// Whether `p` (local) is inside a `w` × `h` box.
fn inside(p: Point, w: f64, h: f64) -> bool {
    p.x >= 0.0 && p.x <= w && p.y >= 0.0 && p.y <= h
}

/// One exercise of the routine: grip, picture, number, focus, name and a remove button
/// (its only child). Presses it does not use bubble to the `ReorderList` around it.
struct RoutineRow {
    bounds: Rect,
    children: Vec<Box<dyn Widget>>,
    base: WidgetBase,
    fonts: Fonts,
    number: usize,
    thumb: Thumb,
}

impl RoutineRow {
    fn new(state: &AppState, fonts: &Fonts, index: usize, id: ExerciseId, removable: bool) -> Self {
        let s = state.clone();
        let remove = IconButton::new(
            Arc::clone(&fonts.bold),
            REMOVE,
            || fa::TIMES,
            move || s.remove_exercise(index),
        )
        .with_fill(|| theme::CARD_HI);
        let remove = if removable {
            remove
        } else {
            remove.with_icon_color(theme::TEXT_FAINT)
        };
        Self {
            bounds: Rect::default(),
            children: vec![Box::new(remove)],
            base: WidgetBase::new().with_h_anchor(HAnchor::STRETCH),
            fonts: fonts.clone(),
            number: index + 1,
            thumb: Thumb::new(id),
        }
    }
}

impl Widget for RoutineRow {
    widget_common!("RoutineRow");

    fn layout(&mut self, available: Size) -> Size {
        let w = available.width;
        for child in &mut self.children {
            child.layout(Size::new(REMOVE, REMOVE));
            child.set_bounds(Rect::new(
                w - REMOVE - 12.0,
                (ROW_H - REMOVE) / 2.0,
                REMOVE,
                REMOVE,
            ));
        }
        Size::new(w, ROW_H)
    }

    fn paint(&mut self, ctx: &mut dyn DrawCtx) {
        let (w, h) = (self.bounds.width, self.bounds.height);
        fill_round_rect(ctx, Rect::new(0.0, 0.0, w, h), 14.0, theme::CARD);
        // Grip: three bars, the conventional "drag me" mark.
        ctx.set_fill_color(theme::TEXT_FAINT);
        text_centered(
            ctx,
            &self.fonts.bold,
            16.0,
            &fa::BARS.to_string(),
            GRIP_W / 2.0 + 2.0,
            h / 2.0,
        );
        let pic = Rect::new(GRIP_W, 6.0, 72.0, h - 12.0);
        self.thumb.paint(ctx, pic, 100.0);

        let tx = pic.x + pic.width + 12.0;
        let text_w = (w - tx - REMOVE - 24.0).max(20.0);
        let top = h - 18.0;
        ctx.set_fill_color(theme::WORK);
        let nw = text_left(
            ctx,
            &self.fonts.bold,
            13.0,
            &self.number.to_string(),
            tx,
            top,
        );
        ctx.set_fill_color(theme::TEXT_DIM);
        let ex = self.thumb.exercise;
        text_left(
            ctx,
            &self.fonts.bold,
            11.0,
            &ex.focus.to_uppercase(),
            tx + nw + 8.0,
            top,
        );
        ctx.set_fill_color(theme::TEXT);
        let size = fit_size(ctx, &self.fonts.bold, ex.name, text_w, 17.0, 14.0);
        if text_width(ctx, &self.fonts.bold, size, ex.name) <= text_w {
            text_left(ctx, &self.fonts.bold, size, ex.name, tx, top - 22.0);
        } else {
            // Too long for one line on a narrow phone: two lines.
            let lines = wrap_lines(ctx, &self.fonts.bold, 14.0, ex.name, text_w);
            for (i, line) in lines.iter().take(2).enumerate() {
                let y = top - 20.0 - i as f64 * 17.0;
                text_left(ctx, &self.fonts.bold, 14.0, line, tx, y);
            }
        }
    }

    fn on_event(&mut self, event: &Event) -> EventResult {
        if let Event::MouseMove { pos } = event {
            self.thumb
                .set_playing(inside(*pos, self.bounds.width, self.bounds.height));
        }
        EventResult::Ignored
    }
}

/// Minimum width of a card in the Add menu.
const CARD_MIN_W: f64 = 150.0;
const CARD_GAP: f64 = 10.0;
const MENU_LABEL_H: f64 = 34.0;

/// The Add menu: every exercise as a card (picture over name), the classic circuit first.
/// Hovering a card plays its motion; clicking one adds it at the end of the routine.
struct AddMenu {
    bounds: Rect,
    children: Vec<Box<dyn Widget>>,
    base: WidgetBase,
    state: AppState,
    fonts: Fonts,
    cards: Vec<(Thumb, Rect)>,
    /// Section labels and where they sit (text centre y).
    labels: Vec<(&'static str, f64)>,
    pressed: Option<usize>,
}

impl AddMenu {
    fn new(state: &AppState, fonts: &Fonts) -> Self {
        Self {
            bounds: Rect::default(),
            children: Vec::new(),
            base: WidgetBase::new()
                .with_h_anchor(HAnchor::STRETCH)
                .with_margin(Insets::from_sides(0.0, 0.0, 0.0, 12.0)),
            state: state.clone(),
            fonts: fonts.clone(),
            cards: LIBRARY
                .iter()
                .map(|e| (Thumb::new(e.id), Rect::default()))
                .collect(),
            labels: Vec::new(),
            pressed: None,
        }
    }

    fn card_at(&self, p: Point) -> Option<usize> {
        self.cards.iter().position(|(_, r)| {
            p.x >= r.x && p.x <= r.x + r.width && p.y >= r.y && p.y <= r.y + r.height
        })
    }
}

impl Widget for AddMenu {
    widget_common!("AddMenu");

    fn layout(&mut self, available: Size) -> Size {
        let w = available.width;
        let pad = 10.0;
        let inner = w - 2.0 * pad;
        let cols = (((inner + CARD_GAP) / (CARD_MIN_W + CARD_GAP)).floor() as usize).max(2);
        let card_w = (inner - (cols - 1) as f64 * CARD_GAP) / cols as f64;
        let card_h = (card_w * 0.66).min(130.0) + 30.0;
        let classic: Vec<usize> = (0..LIBRARY.len())
            .filter(|&i| LIBRARY[i].id.is_classic())
            .collect();
        let more: Vec<usize> = (0..LIBRARY.len())
            .filter(|&i| !LIBRARY[i].id.is_classic())
            .collect();
        let groups = [("THE CLASSIC CIRCUIT", classic), ("MORE EXERCISES", more)];
        // Lay out top-down, then flip to Y-up once the height is known.
        let mut y = pad;
        let mut labels = Vec::new();
        let mut placed = vec![Rect::default(); LIBRARY.len()];
        for (label, items) in &groups {
            labels.push((*label, y + MENU_LABEL_H / 2.0));
            y += MENU_LABEL_H;
            for (k, &i) in items.iter().enumerate() {
                let (col, row) = (k % cols, k / cols);
                let x = pad + col as f64 * (card_w + CARD_GAP);
                let top = y + row as f64 * (card_h + CARD_GAP);
                placed[i] = Rect::new(x, top, card_w, card_h);
            }
            let rows = items.len().div_ceil(cols);
            y += rows as f64 * (card_h + CARD_GAP);
        }
        let h = y + pad - CARD_GAP;
        for (i, (_, rect)) in self.cards.iter_mut().enumerate() {
            let r = placed[i];
            *rect = Rect::new(r.x, h - r.y - r.height, r.width, r.height);
        }
        self.labels = labels.into_iter().map(|(l, c)| (l, h - c)).collect();
        Size::new(w, h)
    }

    fn paint(&mut self, ctx: &mut dyn DrawCtx) {
        let (w, h) = (self.bounds.width, self.bounds.height);
        fill_round_rect(ctx, Rect::new(0.0, 0.0, w, h), 16.0, theme::CARD);
        ctx.set_fill_color(theme::TEXT_DIM);
        for (label, cy) in &self.labels {
            text_left(ctx, &self.fonts.bold, 12.0, label, 14.0, *cy);
        }
        for (i, (thumb, r)) in self.cards.iter().enumerate() {
            let fill = if self.pressed == Some(i) {
                theme::LINE
            } else if thumb.is_playing() {
                theme::CARD_HI.lerp(agg_gui::Color::white(), 0.06)
            } else {
                theme::CARD_HI
            };
            fill_round_rect(ctx, *r, 12.0, fill);
            let pic = Rect::new(r.x + 4.0, r.y + 28.0, r.width - 8.0, r.height - 32.0);
            thumb.paint(ctx, pic, 110.0);
            ctx.set_fill_color(theme::TEXT);
            let name = thumb.exercise.name;
            let size = fit_size(ctx, &self.fonts.bold, name, r.width - 12.0, 14.0, 10.0);
            text_centered(
                ctx,
                &self.fonts.bold,
                size,
                name,
                r.x + r.width / 2.0,
                r.y + 15.0,
            );
        }
    }

    fn on_event(&mut self, event: &Event) -> EventResult {
        match event {
            Event::MouseMove { pos } => {
                let over = self.card_at(*pos);
                for (i, (thumb, _)) in self.cards.iter_mut().enumerate() {
                    thumb.set_playing(Some(i) == over);
                }
                EventResult::Ignored
            }
            Event::MouseDown {
                button: MouseButton::Left,
                pos,
                ..
            } => match self.card_at(*pos) {
                Some(i) => {
                    self.pressed = Some(i);
                    agg_gui::animation::request_draw();
                    EventResult::Consumed
                }
                None => EventResult::Ignored,
            },
            Event::MouseUp {
                button: MouseButton::Left,
                pos,
                ..
            } => {
                let Some(i) = self.pressed.take() else {
                    return EventResult::Ignored;
                };
                agg_gui::animation::request_draw();
                if self.card_at(*pos) == Some(i) {
                    self.state.add_exercise(LIBRARY[i].id);
                }
                EventResult::Consumed
            }
            _ => EventResult::Ignored,
        }
    }
}

/// A half-width quiet button, greyed out (and inert) when not `enabled`.
fn half_button(
    fonts: &Fonts,
    label: String,
    enabled: bool,
    mut on_click: impl FnMut() + 'static,
) -> Box<dyn Widget> {
    let mut t = quiet_button_theme();
    if !enabled {
        t.label_color = theme::TEXT_FAINT;
        t.background_hovered = t.background;
        t.background_pressed = t.background;
    }
    Box::new(
        Button::new(label, Arc::clone(&fonts.bold))
            .with_font_size(15.0)
            .with_theme(t)
            .with_h_anchor(HAnchor::STRETCH)
            .with_min_size(Size::new(0.0, 48.0))
            .on_click(move || {
                if enabled {
                    on_click();
                }
            }),
    )
}

/// The Routine tab.
pub fn build(state: &AppState, fonts: &Fonts) -> FlexColumn {
    let settings = state.settings();
    let n = settings.routine.len();
    let rows: Vec<Box<dyn Widget>> = settings
        .routine
        .iter()
        .enumerate()
        .map(|(i, &id)| Box::new(RoutineRow::new(state, fonts, i, id, n > 1)) as Box<dyn Widget>)
        .collect();
    let s = state.clone();
    let list = ReorderList::new(rows)
        .with_gap(8.0)
        .with_handle_width(GRIP_W)
        .on_reorder(move |from, to| s.move_exercise_to(from, to));

    let mut column = FlexColumn::new()
        .add(note(
            fonts,
            "Drag an exercise by its grip to move it; the cross removes it. Point at a picture to see the move.",
        ))
        .add(Box::new(list))
        .add(note(
            fonts,
            &format!(
                "{n} exercises · {} with your timing",
                format_clock(state.plan().total_secs())
            ),
        ));
    if n < MAX_ROUTINE {
        let open = state.add_menu_open();
        let caret = if open { fa::CARET_UP } else { fa::CARET_DOWN };
        let s = state.clone();
        column = column.add(Box::new(
            Button::new(
                format!("{}  Add exercise  {caret}", fa::PLUS),
                Arc::clone(&fonts.bold),
            )
            .with_font_size(16.0)
            .with_theme(accent_button_theme())
            .with_h_anchor(HAnchor::STRETCH)
            .with_min_size(Size::new(0.0, 52.0))
            .with_margin(Insets::from_sides(0.0, 0.0, 4.0, 10.0))
            .on_click(move || s.toggle_add_menu()),
        ));
        if open {
            column = column.add(Box::new(AddMenu::new(state, fonts)));
        }
    }
    let s = state.clone();
    let undo = half_button(
        fonts,
        format!("{}  Undo", fa::UNDO),
        state.can_undo_routine(),
        move || s.undo_routine(),
    );
    let s = state.clone();
    let reset = half_button(
        fonts,
        format!("{}  Classic circuit", fa::REFRESH),
        !settings.is_classic_routine(),
        move || s.reset_routine(),
    );
    column.add(Box::new(
        FlexRow::new()
            .with_h_anchor(HAnchor::STRETCH)
            .with_gap(10.0)
            .with_margin(Insets::from_sides(0.0, 0.0, 4.0, 10.0))
            .add_flex(undo, 1.0)
            .add_flex(reset, 1.0),
    ))
}
