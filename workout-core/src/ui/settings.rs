//! The Settings screen: coaching (voice, beeps, keep the screen awake, a voice test), timing
//! (work, rest, get ready, rounds as segmented choices) and data (clear history, with a second
//! tap to confirm). Every change saves at once through `AppState::update_settings`.

use std::cell::Cell;
use std::rc::Rc;
use std::sync::Arc;

use agg_gui::{
    Button, FlexColumn, FlexRow, HAnchor, Insets, Label, Rebuilder, SegmentedControl, Size,
    ToggleSwitch, VAnchor, Widget,
};

use crate::fonts::{fa, Fonts};
use crate::settings::{
    choice_index, Settings, GET_READY_CHOICES, REST_CHOICES, ROUND_CHOICES, WORK_CHOICES,
};
use crate::state::AppState;
use crate::theme;

use super::home::{quiet_button_theme, scroll_page, section_label};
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

/// The Settings screen.
pub fn build(state: &AppState, fonts: &Fonts) -> Box<dyn Widget> {
    let title = LiveLabel::new(Arc::clone(&fonts.bold), 30.0, || "Settings".into())
        .with_margin(Insets::from_sides(2.0, 0.0, 6.0, 8.0));
    let s = state.clone();
    let test = Button::new(
        format!("{}  Test the voice", fa::BULLHORN),
        Arc::clone(&fonts.bold),
    )
    .with_font_size(15.0)
    .with_theme(quiet_button_theme())
    .with_h_anchor(HAnchor::STRETCH)
    .with_min_size(Size::new(0.0, 48.0))
    .with_margin(Insets::from_sides(0.0, 0.0, 0.0, 6.0))
    .on_click(move || s.test_voice());
    let (s, f) = (state.clone(), fonts.clone());
    let clear = Rebuilder::new(
        {
            let s = state.clone();
            move || s.detail_version()
        },
        move || clear_button(&s, &f),
    )
    .with_h_anchor(HAnchor::STRETCH);

    let mut column = FlexColumn::new()
        .add(Box::new(title))
        .add(section_label(fonts, "COACHING"))
        .add(row(
            fonts,
            "Voice coach",
            "Announces each exercise, counts down, calls halfway and switch sides.",
            toggle(state, |s| s.voice, |s, v| s.voice = v),
        ))
        .add(row(
            fonts,
            "Beeps",
            "A tick on the last three seconds and a tone at each start.",
            toggle(state, |s| s.beeps, |s, v| s.beeps = v),
        ))
        .add(row(
            fonts,
            "Keep screen awake",
            "Stops your phone from sleeping during a workout.",
            toggle(state, |s| s.keep_awake, |s, v| s.keep_awake = v),
        ))
        .add(Box::new(test))
        .add(section_label(fonts, "TIMING"))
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
        .add(section_label(fonts, "YOUR DATA"))
        .add(Box::new(
            Label::new(
                "Your history stays in this browser on this device. Nothing is sent anywhere.",
                Arc::clone(&fonts.ui),
            )
            .with_font_size(13.0)
            .with_color(theme::TEXT_DIM)
            .with_wrap(true)
            .with_h_anchor(HAnchor::STRETCH)
            .with_margin(Insets::from_sides(0.0, 0.0, 0.0, 10.0)),
        ));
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
    column = column.add(Box::new(clear)).add(Box::new(
        Label::new(
            "7 Minute Workout · built in Rust on agg-gui",
            Arc::clone(&fonts.ui),
        )
        .with_font_size(12.0)
        .with_color(theme::TEXT_FAINT)
        .with_margin(Insets::from_sides(0.0, 0.0, 24.0, 0.0)),
    ));
    scroll_page(column)
}
