//! The bottom tab bar (Workout, History, Settings), thumb-reachable on a phone. Hidden while a
//! workout runs or the finish screen shows: it then takes no height and ignores input.

use agg_gui::{DrawCtx, Event, EventResult, HAnchor, Point, Rect, Size, Widget, WidgetBase};

use crate::fonts::{fa, Fonts};
use crate::state::{AppState, Screen};
use crate::theme;
use crate::widget_common;

use super::kit::{text_centered, ClickTracker};

/// Height of the bar.
pub const TAB_BAR_HEIGHT: f64 = 66.0;

const TABS: [(Screen, char, &str); 3] = [
    (Screen::Home, fa::HEARTBEAT, "Workout"),
    (Screen::History, fa::CALENDAR, "History"),
    (Screen::Settings, fa::COG, "Settings"),
];

/// See the module docs.
pub struct TabBar {
    bounds: Rect,
    children: Vec<Box<dyn Widget>>,
    base: WidgetBase,
    state: AppState,
    fonts: Fonts,
    click: ClickTracker,
}

impl TabBar {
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

    /// Whether the bar shows on the current screen.
    fn shown(&self) -> bool {
        matches!(
            self.state.screen(),
            Screen::Home | Screen::History | Screen::Settings
        )
    }

    /// Width of the tab group (capped so tabs stay together on a wide screen) and its left
    /// edge.
    fn group(&self) -> (f64, f64) {
        let w = self.bounds.width.min(480.0);
        ((self.bounds.width - w) / 2.0, w)
    }

    fn tab_at(&self, p: Point) -> Option<Screen> {
        let (x0, w) = self.group();
        let i = ((p.x - x0) / (w / TABS.len() as f64)).floor();
        if (0.0..TABS.len() as f64).contains(&i) {
            Some(TABS[i as usize].0)
        } else {
            None
        }
    }
}

impl Widget for TabBar {
    widget_common!("TabBar");

    fn layout(&mut self, available: Size) -> Size {
        let h = if self.shown() { TAB_BAR_HEIGHT } else { 0.0 };
        Size::new(available.width, h)
    }

    fn paint(&mut self, ctx: &mut dyn DrawCtx) {
        if !self.shown() {
            return;
        }
        let (w, h) = (self.bounds.width, self.bounds.height);
        ctx.set_fill_color(theme::CARD);
        ctx.begin_path();
        ctx.rect(0.0, 0.0, w, h);
        ctx.fill();
        ctx.set_fill_color(theme::LINE);
        ctx.begin_path();
        ctx.rect(0.0, h - 1.0, w, 1.0);
        ctx.fill();
        let current = self.state.screen();
        let (x0, gw) = self.group();
        let tw = gw / TABS.len() as f64;
        for (i, (screen, icon, label)) in TABS.iter().enumerate() {
            let cx = x0 + tw * (i as f64 + 0.5);
            let active = *screen == current;
            let color = if active { theme::WORK } else { theme::TEXT_DIM };
            ctx.set_fill_color(color);
            text_centered(ctx, &self.fonts.bold, 20.0, &icon.to_string(), cx, h * 0.62);
            text_centered(ctx, &self.fonts.bold, 11.5, label, cx, h * 0.25);
        }
    }

    fn on_event(&mut self, event: &Event) -> EventResult {
        if !self.shown() {
            return EventResult::Ignored;
        }
        let (w, h) = (self.bounds.width, self.bounds.height);
        let mut clicked = false;
        let result = self.click.handle(
            event,
            |p| p.x >= 0.0 && p.y >= 0.0 && p.x <= w && p.y <= h,
            &mut clicked,
        );
        if clicked {
            if let Event::MouseUp { pos, .. } = event {
                if let Some(screen) = self.tab_at(*pos) {
                    self.state.go(screen);
                }
            }
        }
        match result {
            Some(EventResult::Consumed) if matches!(event, Event::MouseMove { .. }) => {
                EventResult::Ignored
            }
            Some(r) => r,
            None => EventResult::Ignored,
        }
    }
}
