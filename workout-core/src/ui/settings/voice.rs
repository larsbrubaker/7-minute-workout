//! Settings ▸ Voice: the voice-coach and beep switches; a switch for each optional call
//! (countdown, halfway, ten seconds left, encouragement, humour), so anyone can drop just the one
//! that bothers them; then the coach's voice, picked by two switches (Voice: Female / Male,
//! Accent: Off / On) with one row to hear it, and any actors' voice packs below by name. A row's
//! play button previews it.
//!
//! A pack's row says, when it lacks lines the current routine needs, which ones (the device
//! voice says those).

use std::cell::Cell;
use std::rc::Rc;
use std::sync::Arc;

use agg_gui::{
    DrawCtx, Event, EventResult, FlexColumn, HAnchor, Insets, Rect, SegmentedControl, Size,
    VAnchor, Widget, WidgetBase,
};

use crate::fonts::{fa, Fonts};
use crate::state::AppState;
use crate::theme;
use crate::voice::{Gender, VoiceChoice};
use crate::widget_common;

use super::super::home::section_label;
use super::super::kit::{
    fill_round_rect, fit_size, text_left, wrap_lines, ClickTracker, IconButton,
};
use super::{note, row, toggle};

const PLAY: f64 = 40.0;

/// One voice to choose: a radio mark, the name, a description, and a preview button.
struct VoiceRow {
    bounds: Rect,
    children: Vec<Box<dyn Widget>>,
    base: WidgetBase,
    fonts: Fonts,
    title: String,
    detail: String,
    /// A warning line (missing recordings), drawn in the ready colour.
    warning: Option<String>,
    chosen: bool,
    on_choose: Box<dyn FnMut()>,
    click: ClickTracker,
    /// Wrapped detail and warning lines from the last layout width.
    lines: Vec<(String, bool)>,
}

impl VoiceRow {
    fn text_width(&self, w: f64) -> f64 {
        (w - 46.0 - PLAY - 22.0).max(40.0)
    }
}

impl Widget for VoiceRow {
    widget_common!("VoiceRow");

    fn layout(&mut self, available: Size) -> Size {
        let w = available.width;
        let tw = self.text_width(w);
        // Wrapping needs a measuring context; estimate with an average glyph width and let
        // paint re-wrap exactly. 13 px Nunito averages about 6.6 px per character.
        let per_line = ((tw / 6.6) as usize).max(10);
        let mut n = 0;
        for text in [Some(&self.detail), self.warning.as_ref()]
            .into_iter()
            .flatten()
        {
            if !text.is_empty() {
                n += text.len().div_ceil(per_line).clamp(1, 4);
            }
        }
        let h = (40.0 + n as f64 * 17.0).max(64.0);
        for child in &mut self.children {
            child.layout(Size::new(PLAY, PLAY));
            child.set_bounds(Rect::new(w - PLAY - 12.0, (h - PLAY) / 2.0, PLAY, PLAY));
        }
        Size::new(w, h)
    }

    fn paint(&mut self, ctx: &mut dyn DrawCtx) {
        let (w, h) = (self.bounds.width, self.bounds.height);
        let fill = if self.click.is_pressed() {
            theme::CARD_HI
        } else {
            theme::CARD
        };
        fill_round_rect(ctx, Rect::new(0.0, 0.0, w, h), 14.0, fill);
        if self.chosen {
            ctx.set_stroke_color(theme::WORK);
            ctx.set_line_width(2.5);
            ctx.begin_path();
            ctx.rounded_rect(1.25, 1.25, w - 2.5, h - 2.5, 13.0);
            ctx.stroke();
        }
        // Radio mark.
        let (cx, cy) = (24.0, h - 26.0);
        ctx.set_stroke_color(if self.chosen {
            theme::WORK
        } else {
            theme::TEXT_FAINT
        });
        ctx.set_line_width(2.0);
        ctx.begin_path();
        ctx.circle(cx, cy, 9.0);
        ctx.stroke();
        if self.chosen {
            ctx.set_fill_color(theme::WORK);
            ctx.begin_path();
            ctx.circle(cx, cy, 5.0);
            ctx.fill();
        }
        let tx = 46.0;
        let tw = self.text_width(w);
        ctx.set_fill_color(theme::TEXT);
        let size = fit_size(ctx, &self.fonts.bold, &self.title, tw, 16.0, 12.0);
        text_left(ctx, &self.fonts.bold, size, &self.title, tx, cy);
        self.lines.clear();
        let detail = self.detail.clone();
        for line in wrap_lines(ctx, &self.fonts.ui, 13.0, &detail, tw) {
            self.lines.push((line, false));
        }
        if let Some(warning) = self.warning.clone() {
            for line in wrap_lines(ctx, &self.fonts.ui, 13.0, &warning, tw) {
                self.lines.push((line, true));
            }
        }
        let mut y = cy - 22.0;
        for (line, warn) in &self.lines {
            if y < 6.0 {
                break;
            }
            ctx.set_fill_color(if *warn { theme::READY } else { theme::TEXT_DIM });
            text_left(ctx, &self.fonts.ui, 13.0, line, tx, y);
            y -= 17.0;
        }
    }

    fn on_event(&mut self, event: &Event) -> EventResult {
        let (w, h) = (self.bounds.width, self.bounds.height);
        let limit = w - PLAY - 18.0;
        let mut clicked = false;
        let result = self.click.handle(
            event,
            |p| p.x >= 0.0 && p.x < limit && p.y >= 0.0 && p.y <= h,
            &mut clicked,
        );
        if clicked {
            (self.on_choose)();
        }
        result.unwrap_or(EventResult::Ignored)
    }
}

/// A row for `choice`.
fn voice_row(
    state: &AppState,
    fonts: &Fonts,
    choice: VoiceChoice,
    title: String,
    detail: String,
    warning: Option<String>,
) -> Box<dyn Widget> {
    let chosen = state.settings().coach == choice;
    let s = state.clone();
    let c = choice.clone();
    let preview = IconButton::new(
        Arc::clone(&fonts.bold),
        PLAY,
        || fa::PLAY,
        move || s.preview_coach(&c),
    )
    .with_fill(|| theme::WORK.with_alpha(0.18))
    .with_icon_color(theme::WORK)
    .with_icon_dx(|| 0.03);
    let s = state.clone();
    Box::new(VoiceRow {
        bounds: Rect::default(),
        children: vec![Box::new(preview)],
        base: WidgetBase::new()
            .with_h_anchor(HAnchor::STRETCH)
            .with_margin(Insets::from_sides(0.0, 0.0, 0.0, 8.0)),
        fonts: fonts.clone(),
        title,
        detail,
        warning,
        chosen,
        on_choose: Box::new(move || s.select_coach(choice.clone())),
        click: ClickTracker::default(),
        lines: Vec::new(),
    })
}

/// "a, b, c and 4 more".
fn short_list(items: &[String], show: usize) -> String {
    if items.len() <= show {
        return items.join(", ");
    }
    format!(
        "{} and {} more",
        items[..show].join(", "),
        items.len() - show
    )
}

/// What a pack still lacks for the routine, and files it could not place, as one warning.
fn pack_warning(
    pack: &crate::voice::VoicePack,
    routine: &[crate::exercises::ExerciseId],
) -> Option<String> {
    let missing = pack.missing_for(routine);
    let mut warnings = Vec::new();
    if !missing.is_empty() {
        warnings.push(format!(
            "Not yet recorded for your routine: {}. The device voice says those.",
            short_list(&missing, 4)
        ));
    }
    if !pack.unrecognized.is_empty() {
        warnings.push(format!(
            "Files with unknown names (check the spelling): {}.",
            short_list(&pack.unrecognized, 3)
        ));
    }
    (!warnings.is_empty()).then(|| warnings.join(" "))
}

/// A titled two-way choice.
fn two_way(
    fonts: &Fonts,
    title: &str,
    labels: [&str; 2],
    selected: Option<usize>,
    on_change: impl FnMut(usize) + 'static,
) -> Box<dyn Widget> {
    let control = SegmentedControl::new(
        labels.iter().map(|l| l.to_string()).collect(),
        Rc::new(Cell::new(selected.unwrap_or(usize::MAX))),
        Arc::clone(&fonts.bold),
    )
    .with_font_size(14.0)
    .with_min_size(Size::new(200.0, 38.0))
    .with_v_anchor(VAnchor::CENTER)
    .on_change(on_change);
    row(fonts, title, "", Box::new(control))
}

/// Gender and Accent: the two switches that pick the built-in coach. Neither shows a choice
/// while an actor's voice is coaching.
fn coach_picker(state: &AppState, fonts: &Fonts) -> FlexColumn {
    let settings = state.settings();
    let built_in = settings.coach == VoiceChoice::Automatic;
    let gender = settings.coach_gender;
    let accent = settings.coach_accent;
    let s = state.clone();
    let g = two_way(
        fonts,
        "Voice",
        ["Female", "Male"],
        built_in.then_some(match gender {
            Gender::Female => 0,
            Gender::Male => 1,
        }),
        move |i| {
            let gender = if i == 0 { Gender::Female } else { Gender::Male };
            s.set_coach_voice(gender, s.settings().coach_accent);
        },
    );
    let s = state.clone();
    let a = two_way(
        fonts,
        "Accent",
        ["Off", "On"],
        built_in.then_some(usize::from(accent)),
        move |i| s.set_coach_voice(s.settings().coach_gender, i == 1),
    );
    FlexColumn::new()
        .with_h_anchor(HAnchor::STRETCH)
        .add(g)
        .add(a)
}

/// The Voice tab.
pub fn build(state: &AppState, fonts: &Fonts) -> FlexColumn {
    let mut column = FlexColumn::new()
        .add(row(
            fonts,
            "Voice coach",
            "Announces each exercise and what's next, says \"Begin!\" and \"Switch sides\". The switches below add or drop the rest.",
            toggle(state, |s| s.voice, |s, v| s.voice = v),
        ))
        .add(row(
            fonts,
            "Beeps",
            "A tick on the last three seconds and a tone at each start.",
            toggle(state, |s| s.beeps, |s, v| s.beeps = v),
        ))
        .add(section_label(fonts, "WHAT THE COACH SAYS"))
        .add(row(
            fonts,
            "Countdown",
            "\"Three, two, one\" at the end of every exercise and rest.",
            toggle(state, |s| s.say_countdown, |s, v| s.say_countdown = v),
        ))
        .add(row(
            fonts,
            "Halfway call",
            "\"Halfway there\" in the middle of each exercise.",
            toggle(state, |s| s.say_halfway, |s, v| s.say_halfway = v),
        ))
        .add(row(
            fonts,
            "Ten seconds left",
            "A heads-up near the end of exercises 40 seconds or longer.",
            toggle(state, |s| s.say_ten_seconds, |s, v| s.say_ten_seconds = v),
        ))
        .add(row(
            fonts,
            "Encouragement",
            "A cheer partway through each exercise, and \"Last one!\" for the final exercise.",
            toggle(state, |s| s.encouragement, |s, v| s.encouragement = v),
        ))
        .add(row(
            fonts,
            "Humour",
            "Lets a recorded voice crack jokes. Off keeps it to the plain lines.",
            toggle(state, |s| s.humor, |s, v| s.humor = v),
        ))
        .add(section_label(fonts, "COACH'S VOICE"));
    column = column.add(Box::new(coach_picker(state, fonts)));

    let routine = state.settings().routine;
    let packs = state.voice_packs();
    let coach = state.pack_for(&VoiceChoice::Automatic);
    let settings = state.settings();
    match &coach {
        Some(pack) => {
            let wanted_accent = settings.coach_accent;
            let stand_in = pack.gender != Some(settings.coach_gender)
                || pack.accent.is_empty() == wanted_accent;
            let mut warning = pack_warning(pack, &routine);
            if stand_in {
                let note =
                    "There is no voice for that choice yet, so this one stands in.".to_string();
                warning = Some(match warning {
                    Some(w) => format!("{note} {w}"),
                    None => note,
                });
            }
            let accent = if pack.accent.is_empty() {
                "American".to_string()
            } else {
                pack.accent.clone()
            };
            column = column.add(voice_row(
                state,
                fonts,
                VoiceChoice::Automatic,
                pack.name.clone(),
                format!("{} {accent} voice.", pack.about).trim().to_string(),
                warning,
            ));
        }
        None if packs.is_none() => {
            column = column.add(note(fonts, "Loading the coach's voices…"));
        }
        None => {
            column = column.add(voice_row(
                state,
                fonts,
                VoiceChoice::Automatic,
                "Device voice".into(),
                "No recorded coach is installed, so your device's speech voice coaches.".into(),
                None,
            ));
        }
    }

    // Actors' voices: packs without a gender, chosen by name.
    let actors: Vec<_> = packs
        .unwrap_or_default()
        .into_iter()
        .filter(|p| p.gender.is_none())
        .collect();
    if !actors.is_empty() {
        column = column.add(section_label(fonts, "OTHER VOICES"));
        for pack in actors {
            let mut detail = pack.about.clone();
            let n = pack.file_count();
            let plural = if n == 1 { "" } else { "s" };
            detail.push_str(&format!(" Recorded voice, {n} recording{plural}."));
            let warning = pack_warning(&pack, &routine);
            column = column.add(voice_row(
                state,
                fonts,
                VoiceChoice::Pack(pack.id.clone()),
                pack.name.clone(),
                detail.trim().to_string(),
                warning,
            ));
        }
    }
    // A chosen pack that is no longer in the folder.
    if let VoiceChoice::Pack(id) = &settings.coach {
        if state.voice_packs().is_some() && state.pack_for(&settings.coach).is_none() {
            column = column.add(note(
                fonts,
                &format!("The voice \"{id}\" you chose is not in the voices folder any more; the coach above speaks instead."),
            ));
        }
    }
    column.add(note(
        fonts,
        "More voices are folders of recordings in the app's voices folder (web/public/voices). Its README says what to record and how to name the files.",
    ))
}
