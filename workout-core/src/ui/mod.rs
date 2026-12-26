//! The widget tree: the current screen above the tab bar.
//!
//! The screen is a `Rebuilder` keyed on `AppState::screen_version`, so switching screens (or a
//! history change) builds that screen afresh from the state; within a screen, widgets read the
//! state live while painting. The tab bar hides during a workout and on the finish screen.
//!
//! - [`home`] — greeting, streak, week strip, Start, the circuit.
//! - [`workout`] — the live workout view and its controls.
//! - [`complete`] — the finish screen.
//! - [`history`] — stats, calendar, day details, recent workouts.
//! - [`settings`] — coaching, timing and data.
//! - [`tab_bar`] — the bottom navigation.
//! - [`kit`] — shared helpers and small custom widgets.
//! - [`thumb`] — exercise pictures that play their motion on hover.

pub mod complete;
pub mod hero;
pub mod history;
pub mod home;
pub mod kit;
pub mod settings;
pub mod tab_bar;
pub mod thumb;
pub mod workout;

use agg_gui::{FlexColumn, HAnchor, Rebuilder, VAnchor, Widget};

use crate::fonts::Fonts;
use crate::state::{AppState, Screen};
use crate::theme;

/// Build the screen `state` is on.
pub fn build_screen(state: &AppState, fonts: &Fonts) -> Box<dyn Widget> {
    match state.screen() {
        Screen::Home => home::build(state, fonts),
        Screen::Workout => workout::build(state, fonts),
        Screen::Complete => complete::build(state, fonts),
        Screen::History => history::build(state, fonts),
        Screen::Settings => settings::build(state, fonts),
    }
}

/// The root widget.
pub fn build_root(state: &AppState, fonts: &Fonts) -> Box<dyn Widget> {
    let (s, f) = (state.clone(), fonts.clone());
    let screen = Rebuilder::new(
        {
            let s = state.clone();
            move || s.screen_version()
        },
        move || build_screen(&s, &f),
    )
    .with_h_anchor(HAnchor::STRETCH)
    .with_v_anchor(VAnchor::STRETCH);
    let tab_bar = tab_bar::TabBar::new(state.clone(), fonts.clone());
    Box::new(
        FlexColumn::new()
            .with_background(theme::BG)
            .with_h_anchor(HAnchor::STRETCH)
            .with_v_anchor(VAnchor::STRETCH)
            .with_gap(0.0)
            .add_flex(Box::new(screen), 1.0)
            .add(Box::new(tab_bar)),
    )
}
