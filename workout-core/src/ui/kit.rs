//! Small building blocks shared by the screens: the boilerplate macro for the app's custom
//! widgets, text helpers (centred / wrapped text), a live-text label, a round icon button
//! whose icon can change, and the press-and-release click tracking those use.
//!
//! Custom widgets here are for what stock agg-gui widgets cannot do (text that follows the
//! model every frame, icons that flip between play and pause); layout is still stock
//! `FlexColumn` / `FlexRow` / `ScrollView`.

use std::sync::Arc;

use agg_gui::text::Font;
use agg_gui::{
    Color, DrawCtx, Event, EventResult, HAnchor, Insets, MouseButton, Rect, Size, VAnchor, Widget,
    WidgetBase,
};

/// Implements the `Widget` methods every custom widget here shares. The struct needs fields
/// `bounds: Rect`, `children: Vec<Box<dyn Widget>>` and `base: WidgetBase`.
#[macro_export]
macro_rules! widget_common {
    ($name:literal) => {
        fn type_name(&self) -> &'static str {
            $name
        }
        fn as_any(&self) -> Option<&dyn std::any::Any> {
            Some(self)
        }
        fn as_any_mut(&mut self) -> Option<&mut dyn std::any::Any> {
            Some(self)
        }
        fn bounds(&self) -> agg_gui::Rect {
            self.bounds
        }
        fn set_bounds(&mut self, bounds: agg_gui::Rect) {
            self.bounds = bounds;
        }
        fn children(&self) -> &[Box<dyn agg_gui::Widget>] {
            &self.children
        }
        fn children_mut(&mut self) -> &mut Vec<Box<dyn agg_gui::Widget>> {
            &mut self.children
        }
        fn margin(&self) -> agg_gui::Insets {
            self.base.margin
        }
        fn h_anchor(&self) -> agg_gui::HAnchor {
            self.base.h_anchor
        }
        fn v_anchor(&self) -> agg_gui::VAnchor {
            self.base.v_anchor
        }
        fn min_size(&self) -> agg_gui::Size {
            self.base.min_size
        }
        fn max_size(&self) -> agg_gui::Size {
            self.base.max_size
        }
        fn widget_base(&self) -> Option<&agg_gui::WidgetBase> {
            Some(&self.base)
        }
        fn widget_base_mut(&mut self) -> Option<&mut agg_gui::WidgetBase> {
            Some(&mut self.base)
        }
    };
}

/// Draw `text` horizontally centred on `cx` with its baseline vertically centred on `cy`.
pub fn text_centered(
    ctx: &mut dyn DrawCtx,
    font: &Arc<Font>,
    size: f64,
    text: &str,
    cx: f64,
    cy: f64,
) {
    ctx.set_font(Arc::clone(font));
    ctx.set_font_size(size);
    if let Some(m) = ctx.measure_text(text) {
        let baseline = cy - (m.ascent - m.descent) / 2.0;
        ctx.fill_text(text, cx - m.width / 2.0, baseline);
    }
}

/// Draw `text` with its left edge at `x` and its baseline vertically centred on `cy`.
pub fn text_left(
    ctx: &mut dyn DrawCtx,
    font: &Arc<Font>,
    size: f64,
    text: &str,
    x: f64,
    cy: f64,
) -> f64 {
    ctx.set_font(Arc::clone(font));
    ctx.set_font_size(size);
    match ctx.measure_text(text) {
        Some(m) => {
            ctx.fill_text(text, x, cy - (m.ascent - m.descent) / 2.0);
            m.width
        }
        None => 0.0,
    }
}

/// Draw `text` with its right edge at `x`, baseline centred on `cy`.
pub fn text_right(ctx: &mut dyn DrawCtx, font: &Arc<Font>, size: f64, text: &str, x: f64, cy: f64) {
    ctx.set_font(Arc::clone(font));
    ctx.set_font_size(size);
    if let Some(m) = ctx.measure_text(text) {
        ctx.fill_text(text, x - m.width, cy - (m.ascent - m.descent) / 2.0);
    }
}

/// Width of `text` at `size`.
pub fn text_width(ctx: &mut dyn DrawCtx, font: &Arc<Font>, size: f64, text: &str) -> f64 {
    ctx.set_font(Arc::clone(font));
    ctx.set_font_size(size);
    ctx.measure_text(text).map(|m| m.width).unwrap_or(0.0)
}

/// The largest size up to `max` at which `text` fits in `width` (not below `min`).
pub fn fit_size(
    ctx: &mut dyn DrawCtx,
    font: &Arc<Font>,
    text: &str,
    width: f64,
    max: f64,
    min: f64,
) -> f64 {
    let w = text_width(ctx, font, max, text);
    if w <= width || w <= 0.0 {
        max
    } else {
        (max * width / w).max(min)
    }
}

/// Break `text` into lines no wider than `width` at `size`.
pub fn wrap_lines(
    ctx: &mut dyn DrawCtx,
    font: &Arc<Font>,
    size: f64,
    text: &str,
    width: f64,
) -> Vec<String> {
    let mut lines = Vec::new();
    let mut line = String::new();
    for word in text.split_whitespace() {
        let candidate = if line.is_empty() {
            word.to_string()
        } else {
            format!("{line} {word}")
        };
        if !line.is_empty() && text_width(ctx, font, size, &candidate) > width {
            lines.push(std::mem::take(&mut line));
            line = word.to_string();
        } else {
            line = candidate;
        }
    }
    if !line.is_empty() {
        lines.push(line);
    }
    lines
}

/// Fill a rounded rectangle.
pub fn fill_round_rect(ctx: &mut dyn DrawCtx, r: Rect, radius: f64, color: Color) {
    ctx.set_fill_color(color);
    ctx.begin_path();
    ctx.rounded_rect(
        r.x,
        r.y,
        r.width,
        r.height,
        radius.min(r.height / 2.0).min(r.width / 2.0),
    );
    ctx.fill();
}

/// Press-then-release-inside click tracking for custom widgets.
#[derive(Default)]
pub struct ClickTracker {
    pressed: bool,
    pub hovered: bool,
}

impl ClickTracker {
    /// Feed an event; returns `Some(result)` when the tracker handled it and `clicked` is set
    /// on a completed click.
    pub fn handle(
        &mut self,
        event: &Event,
        inside: impl Fn(agg_gui::Point) -> bool,
        clicked: &mut bool,
    ) -> Option<EventResult> {
        match event {
            Event::MouseMove { pos } => {
                let h = inside(*pos);
                if h != self.hovered {
                    self.hovered = h;
                    return Some(EventResult::Consumed);
                }
                None
            }
            Event::MouseDown {
                button: MouseButton::Left,
                pos,
                ..
            } if inside(*pos) => {
                self.pressed = true;
                Some(EventResult::Consumed)
            }
            Event::MouseUp {
                button: MouseButton::Left,
                pos,
                ..
            } => {
                let was = self.pressed;
                self.pressed = false;
                if was && inside(*pos) {
                    *clicked = true;
                    Some(EventResult::Consumed)
                } else if was {
                    Some(EventResult::Consumed)
                } else {
                    None
                }
            }
            _ => None,
        }
    }

    pub fn is_pressed(&self) -> bool {
        self.pressed
    }
}

/// A one-line label whose text and colour come from closures, read every paint.
pub struct LiveLabel {
    bounds: Rect,
    children: Vec<Box<dyn Widget>>,
    base: WidgetBase,
    font: Arc<Font>,
    size: f64,
    text: Box<dyn Fn() -> String>,
    color: Box<dyn Fn() -> Color>,
    centered: bool,
}

impl LiveLabel {
    pub fn new(font: Arc<Font>, size: f64, text: impl Fn() -> String + 'static) -> Self {
        Self {
            bounds: Rect::default(),
            children: Vec::new(),
            base: WidgetBase::new().with_h_anchor(HAnchor::STRETCH),
            font,
            size,
            text: Box::new(text),
            color: Box::new(|| crate::theme::TEXT),
            centered: false,
        }
    }
    pub fn with_color(mut self, color: impl Fn() -> Color + 'static) -> Self {
        self.color = Box::new(color);
        self
    }
    pub fn centered(mut self) -> Self {
        self.centered = true;
        self
    }
    pub fn with_margin(mut self, m: Insets) -> Self {
        self.base.margin = m;
        self
    }
}

impl Widget for LiveLabel {
    widget_common!("LiveLabel");

    fn layout(&mut self, available: Size) -> Size {
        Size::new(available.width, self.size * 1.45)
    }

    fn paint(&mut self, ctx: &mut dyn DrawCtx) {
        let text = (self.text)();
        ctx.set_fill_color((self.color)());
        let cy = self.bounds.height / 2.0;
        if self.centered {
            text_centered(
                ctx,
                &self.font,
                self.size,
                &text,
                self.bounds.width / 2.0,
                cy,
            );
        } else {
            text_left(ctx, &self.font, self.size, &text, 0.0, cy);
        }
    }

    fn on_event(&mut self, _event: &Event) -> EventResult {
        EventResult::Ignored
    }
}

/// A round button showing a Font Awesome icon chosen each paint.
pub struct IconButton {
    bounds: Rect,
    children: Vec<Box<dyn Widget>>,
    base: WidgetBase,
    font: Arc<Font>,
    diameter: f64,
    icon: Box<dyn Fn() -> char>,
    fill: Box<dyn Fn() -> Color>,
    icon_color: Color,
    on_click: Box<dyn FnMut()>,
    click: ClickTracker,
    /// Nudge for glyphs whose visual centre is off their advance (the play triangle).
    icon_dx: Box<dyn Fn() -> f64>,
}

impl IconButton {
    pub fn new(
        font: Arc<Font>,
        diameter: f64,
        icon: impl Fn() -> char + 'static,
        on_click: impl FnMut() + 'static,
    ) -> Self {
        Self {
            bounds: Rect::default(),
            children: Vec::new(),
            base: WidgetBase::new()
                .with_h_anchor(HAnchor::CENTER)
                .with_v_anchor(VAnchor::CENTER),
            font,
            diameter,
            icon: Box::new(icon),
            fill: Box::new(|| crate::theme::CARD_HI),
            icon_color: crate::theme::TEXT,
            on_click: Box::new(on_click),
            click: ClickTracker::default(),
            icon_dx: Box::new(|| 0.0),
        }
    }
    pub fn with_fill(mut self, fill: impl Fn() -> Color + 'static) -> Self {
        self.fill = Box::new(fill);
        self
    }
    pub fn with_icon_color(mut self, c: Color) -> Self {
        self.icon_color = c;
        self
    }
    pub fn with_icon_dx(mut self, dx: impl Fn() -> f64 + 'static) -> Self {
        self.icon_dx = Box::new(dx);
        self
    }
    pub fn with_margin(mut self, m: Insets) -> Self {
        self.base.margin = m;
        self
    }
}

impl Widget for IconButton {
    widget_common!("IconButton");

    fn layout(&mut self, _available: Size) -> Size {
        Size::new(self.diameter, self.diameter)
    }

    fn paint(&mut self, ctx: &mut dyn DrawCtx) {
        let r = self.diameter / 2.0;
        let mut fill = (self.fill)();
        if self.click.is_pressed() {
            fill = fill.lerp(Color::black(), 0.2);
        } else if self.click.hovered {
            fill = fill.lerp(Color::white(), 0.08);
        }
        ctx.set_fill_color(fill);
        ctx.begin_path();
        ctx.circle(r, r, r);
        ctx.fill();
        ctx.set_fill_color(self.icon_color);
        let icon = (self.icon)().to_string();
        text_centered(
            ctx,
            &self.font,
            self.diameter * 0.38,
            &icon,
            r + (self.icon_dx)() * self.diameter,
            r,
        );
    }

    fn hit_test(&self, p: agg_gui::Point) -> bool {
        let r = self.diameter / 2.0;
        (p.x - r).hypot(p.y - r) <= r + 4.0
    }

    fn on_event(&mut self, event: &Event) -> EventResult {
        let r = self.diameter / 2.0;
        let mut clicked = false;
        let result =
            self.click
                .handle(event, |p| (p.x - r).hypot(p.y - r) <= r + 4.0, &mut clicked);
        if clicked {
            (self.on_click)();
        }
        result.unwrap_or(EventResult::Ignored)
    }
}
