//! The Settings screen: a tab strip (Routine, Timing, Voice, More) over the chosen tab's
//! content. Every change saves at once through `AppState`.
//!
//! - Routine ([`routine`]) — the exercises of a round: change, add, move, remove, reset.
//! - Timing (here) — work, rest, get ready and rounds as segmented choices.
//! - Voice ([`voice`]) — voice and beep switches, and the coach's voice with previews.
//! - More (here) — keep the screen awake, your data (clear history, second tap confirms).
//!
//! The tab strip and its content are a `Rebuilder` keyed on `AppState::detail_version`, so a
//! tab switch or an edit rebuilds everything under the title.

mod routine;
mod voice;

use std::cell::Cell;
use std::rc::Rc;
use std::sync::Arc;

use agg_gui::{
    Button, FlexColumn, FlexRow, HAnchor, Insets, Label, Rebuilder, SegmentedControl, Size,
    ToggleSwitch, VAnchor, Widget,
};

use crate::fonts::{fa, Fonts};
use crate::plan::format_clock;
use crate::settings::{
    choice_index, Settings, GET_READY_CHOICES, REST_CHOICES, ROUND_BREAK_SECS, ROUND_CHOICES,
    WORK_CHOICES,
};
use crate::state::{AppState, Keeping, SettingsTab};
use crate::theme;

use super::home::{accent_button_theme, quiet_button_theme, scroll_page, section_label};
use super::kit::LiveLabel;

/// A labelled row: title and hint on the left, `control` on the right.
fn row(fonts: &Fonts, title: &str, hint: &str, control: Box<dyn Widget>) -> Box<dyn Widget> {
    let text = FlexColumn::new()
        .with_h_anchor(HAnchor::STRETCH)
        .add(Box::new(
            Label::new(title, Arc::clone(&fonts.bold))
                .with_font_size(16.0)
                .with_color(theme::TEXT),
        ))
        .add(Box::new(
            Label::new(hint, Arc::clone(&fonts.ui))
                .with_font_size(13.0)
                .with_color(theme::TEXT_DIM)
                .with_wrap(true)
                .with_h_anchor(HAnchor::STRETCH),
        ));
    Box::new(
        FlexRow::new()
            .with_h_anchor(HAnchor::STRETCH)
            .with_gap(12.0)
            .with_margin(Insets::from_sides(0.0, 0.0, 0.0, 14.0))
            .add_flex(Box::new(text), 1.0)
            .add(control),
    )
}

/// A toggle bound to one boolean setting.
fn toggle(
    state: &AppState,
    get: fn(&Settings) -> bool,
    set: fn(&mut Settings, bool),
) -> Box<dyn Widget> {
    let s = state.clone();
    Box::new(
        ToggleSwitch::new(get(&state.settings()))
            .with_v_anchor(VAnchor::CENTER)
            .on_change(move |on| s.update_settings(|st| set(st, on))),
    )
}

/// A small dim paragraph.
fn note(fonts: &Fonts, text: &str) -> Box<dyn Widget> {
    Box::new(
        Label::new(text, Arc::clone(&fonts.ui))
            .with_font_size(13.0)
            .with_color(theme::TEXT_DIM)
            .with_wrap(true)
            .with_h_anchor(HAnchor::STRETCH)
            .with_margin(Insets::from_sides(0.0, 0.0, 0.0, 10.0)),
    )
}

/// A titled segmented control choosing one of `choices` seconds (or rounds).
fn choice(
    state: &AppState,
    fonts: &Fonts,
    title: &str,
    choices: &'static [u32],
    unit: &str,
    get: fn(&Settings) -> u32,
    set: fn(&mut Settings, u32),
) -> Box<dyn Widget> {
    let selected = Rc::new(Cell::new(
        choice_index(choices, get(&state.settings())).unwrap_or(usize::MAX),
    ));
    let labels: Vec<String> = choices.iter().map(|c| format!("{c}{unit}")).collect();
    let s = state.clone();
    let control = SegmentedControl::new(labels, selected, Arc::clone(&fonts.bold))
        .with_font_size(14.0)
        .with_h_anchor(HAnchor::STRETCH)
        .with_min_size(Size::new(0.0, 38.0))
        .on_change(move |i| {
            if let Some(&value) = choices.get(i) {
                s.update_settings(|st| set(st, value));
            }
        });
    Box::new(
        FlexColumn::new()
            .with_h_anchor(HAnchor::STRETCH)
            .with_margin(Insets::from_sides(0.0, 0.0, 0.0, 16.0))
            .add(Box::new(
                Label::new(title, Arc::clone(&fonts.bold))
                    .with_font_size(16.0)
                    .with_color(theme::TEXT)
                    .with_margin(Insets::from_sides(0.0, 0.0, 0.0, 8.0)),
            ))
            .add(Box::new(control)),
    )
}

/// The clear-history button, which asks for a second tap.
fn clear_button(state: &AppState, fonts: &Fonts) -> Box<dyn Widget> {
    let confirming = state.confirm_clear();
    let label = if confirming {
        format!("{}  Tap again to erase every workout", fa::TRASH)
    } else {
        format!("{}  Clear workout history", fa::TRASH)
    };
    let mut t = quiet_button_theme();
    if confirming {
        t.background = theme::WORK_DEEP;
        t.background_hovered = theme::WORK;
        t.label_color = agg_gui::Color::white();
    }
    let s = state.clone();
    Box::new(
        Button::new(label, Arc::clone(&fonts.bold))
            .with_font_size(15.0)
            .with_theme(t)
            .with_h_anchor(HAnchor::STRETCH)
            .with_min_size(Size::new(0.0, 48.0))
            .on_click(move || s.clear_history_tapped()),
    )
}

/// The Timing tab.
fn timing_tab(state: &AppState, fonts: &Fonts) -> FlexColumn {
    let s = state.clone();
    let total = LiveLabel::new(Arc::clone(&fonts.ui), 14.0, move || {
        let n = s.settings().routine.len();
        format!(
            "{n} exercises · {} in all",
            format_clock(s.plan().total_secs())
        )
    })
    .with_color(|| theme::TEXT_DIM)
    .with_margin(Insets::from_sides(0.0, 0.0, 0.0, 16.0));
    FlexColumn::new()
        .add(Box::new(total))
        .add(choice(
            state,
            fonts,
            "Exercise",
            &WORK_CHOICES,
            " s",
            |s| s.work_secs,
            |s, v| s.work_secs = v,
        ))
        .add(choice(
            state,
            fonts,
            "Rest",
            &REST_CHOICES,
            " s",
            |s| s.rest_secs,
            |s, v| s.rest_secs = v,
        ))
        .add(choice(
            state,
            fonts,
            "Get ready",
            &GET_READY_CHOICES,
            " s",
            |s| s.get_ready_secs,
            |s, v| s.get_ready_secs = v,
        ))
        .add(choice(
            state,
            fonts,
            "Rounds",
            &ROUND_CHOICES,
            "×",
            |s| s.rounds,
            |s, v| s.rounds = v,
        ))
        .add(note(
            fonts,
            &format!("With more than one round, there is a {ROUND_BREAK_SECS}-second break between rounds."),
        ))
}

/// Where the history is kept, in a sentence or two.
pub fn keeping_note(keeping: Keeping) -> String {
    match keeping {
        Keeping::Device => {
            "Your history and settings stay on this device. Nothing is sent anywhere.".into()
        }
        Keeping::Guest => "Your history and settings stay on this device. Sign in to keep them in \
                           your Great Friends Games account and see them on all your devices."
            .into(),
        Keeping::Account => "Your history and settings are saved in your Great Friends Games \
                             account, so they are on every device you sign in on."
            .into(),
        Keeping::Waiting(n) => format!(
            "Your history is in your Great Friends Games account. {n} {} on this device still \
             waiting to be saved there.",
            if n == 1 { "change is" } else { "changes are" }
        ),
    }
}

/// The More tab.
fn more_tab(state: &AppState, fonts: &Fonts) -> FlexColumn {
    let mut column = FlexColumn::new()
        .add(row(
            fonts,
            "Keep screen awake",
            "Stops your phone from sleeping during a workout.",
            toggle(state, |s| s.keep_awake, |s, v| s.keep_awake = v),
        ))
        .add(section_label(fonts, "YOUR DATA"))
        .add(note(fonts, &keeping_note(state.keeping())));
    if state.keeping() == Keeping::Guest {
        let s = state.clone();
        column = column.add(Box::new(
            Button::new("Sign in", Arc::clone(&fonts.bold))
                .with_font_size(15.0)
                .with_theme(accent_button_theme())
                .with_h_anchor(HAnchor::STRETCH)
                .with_min_size(Size::new(0.0, 48.0))
                .with_margin(Insets::from_sides(0.0, 0.0, 0.0, 10.0))
                .on_click(move || s.sign_in()),
        ));
    }
    if let Some(err) = state.load_error() {
        column = column.add(Box::new(
            Label::new(
                format!("Saved data could not be read ({err}). It is kept until you finish a new workout."),
                Arc::clone(&fonts.ui),
            )
            .with_font_size(13.0)
            .with_color(theme::READY)
            .with_wrap(true)
            .with_h_anchor(HAnchor::STRETCH)
            .with_margin(Insets::from_sides(0.0, 0.0, 0.0, 10.0)),
        ));
    }
    column.add(clear_button(state, fonts)).add(Box::new(
        Label::new(
            "7 Minute Workout · built in Rust on agg-gui",
            Arc::clone(&fonts.ui),
        )
        .with_font_size(12.0)
        .with_color(theme::TEXT_FAINT)
        .with_margin(Insets::from_sides(0.0, 0.0, 24.0, 0.0)),
    ))
}

/// The tab strip and the content of the tab `state` is on. Both rebuild together, so the
/// strip always shows the tab whose content is below it.
fn tab_content(state: &AppState, fonts: &Fonts) -> Box<dyn Widget> {
    let current = SettingsTab::ALL
        .iter()
        .position(|&t| t == state.settings_tab())
        .unwrap_or(0);
    let labels: Vec<String> = SettingsTab::ALL
        .iter()
        .map(|t| t.label().to_string())
        .collect();
    let s = state.clone();
    let tabs = SegmentedControl::new(labels, Rc::new(Cell::new(current)), Arc::clone(&fonts.bold))
        .with_font_size(15.0)
        .with_h_anchor(HAnchor::STRETCH)
        .with_min_size(Size::new(0.0, 42.0))
        .with_margin(Insets::from_sides(0.0, 0.0, 0.0, 18.0))
        .on_change(move |i| {
            if let Some(&tab) = SettingsTab::ALL.get(i) {
                s.set_settings_tab(tab);
            }
        });
    let column = match state.settings_tab() {
        SettingsTab::Routine => routine::build(state, fonts),
        SettingsTab::Timing => timing_tab(state, fonts),
        SettingsTab::Voice => voice::build(state, fonts),
        SettingsTab::More => more_tab(state, fonts),
    };
    Box::new(
        FlexColumn::new()
            .with_h_anchor(HAnchor::STRETCH)
            .add(Box::new(tabs))
            .add(Box::new(column.with_h_anchor(HAnchor::STRETCH))),
    )
}

/// The Settings screen.
pub fn build(state: &AppState, fonts: &Fonts) -> Box<dyn Widget> {
    let title = LiveLabel::new(Arc::clone(&fonts.bold), 30.0, || "Settings".into())
        .with_margin(Insets::from_sides(2.0, 0.0, 6.0, 12.0));
    let (s, f) = (state.clone(), fonts.clone());
    let content = Rebuilder::new(
        {
            let s = state.clone();
            move || s.detail_version()
        },
        move || tab_content(&s, &f),
    )
    .with_h_anchor(HAnchor::STRETCH);
    scroll_page(
        FlexColumn::new()
            .add(Box::new(title))
            .add(Box::new(content)),
    )
}
