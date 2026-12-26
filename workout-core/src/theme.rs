//! The app's colours: a dark, high-contrast look that reads at arm's length on a phone, with
//! one colour per workout phase (get ready amber, work coral, rest teal) so you can tell where
//! you are from across the room. [`install_visuals`] tunes agg-gui's dark `Visuals` to match,
//! so stock widgets (buttons, toggles, segmented controls) blend in.

use agg_gui::theme::{set_visuals, Visuals};
use agg_gui::Color;

use crate::figure::FigureStyle;

/// Page background.
pub const BG: Color = Color::from_rgb8(0x0e, 0x13, 0x1f);
/// Raised card.
pub const CARD: Color = Color::from_rgb8(0x18, 0x20, 0x31);
/// Card hover / inner well.
pub const CARD_HI: Color = Color::from_rgb8(0x22, 0x2c, 0x42);
/// Hairlines.
pub const LINE: Color = Color::from_rgb8(0x2c, 0x37, 0x50);
pub const TEXT: Color = Color::from_rgb8(0xf3, 0xf5, 0xfa);
pub const TEXT_DIM: Color = Color::from_rgb8(0x8d, 0x98, 0xb0);
pub const TEXT_FAINT: Color = Color::from_rgb8(0x5a, 0x65, 0x7d);

/// Work (and the app's accent).
pub const WORK: Color = Color::from_rgb8(0xff, 0x5a, 0x5f);
pub const WORK_DEEP: Color = Color::from_rgb8(0xd9, 0x3f, 0x4f);
/// Rest.
pub const REST: Color = Color::from_rgb8(0x2e, 0xc4, 0xb6);
/// Get ready.
pub const READY: Color = Color::from_rgb8(0xff, 0xb7, 0x03);
/// Streaks and achievements.
pub const GOLD: Color = Color::from_rgb8(0xff, 0xc8, 0x3d);
/// Completed.
pub const DONE: Color = Color::from_rgb8(0x4a, 0xde, 0x80);

/// Confetti colours for the finish.
pub const CONFETTI: [Color; 5] = [WORK, REST, READY, DONE, Color::from_rgb8(0x8b, 0x7c, 0xff)];

/// agg-gui's dark look, recoloured to the app's palette.
pub fn visuals() -> Visuals {
    let mut v = Visuals::dark();
    v.bg_color = BG;
    v.panel_fill = BG;
    v.window_fill = CARD;
    v.text_color = TEXT;
    v.text_dim = TEXT_DIM;
    v.accent = WORK;
    v.accent_hovered = Color::from_rgb8(0xff, 0x73, 0x77);
    v.accent_pressed = WORK_DEEP;
    v.widget_bg = CARD_HI;
    v.widget_bg_hovered = LINE;
    v.widget_stroke = LINE;
    v
}

/// Install [`visuals`].
pub fn install_visuals() {
    set_visuals(visuals());
}

/// The figure's outfit, with the shirt in the phase colour.
pub fn figure_style(shirt: Color) -> FigureStyle {
    FigureStyle {
        shirt,
        skin: Color::from_rgb8(0xf1, 0xc2, 0x9a),
        shorts: Color::from_rgb8(0x44, 0x57, 0x82),
        sock: Color::from_rgb8(0xe8, 0xec, 0xf4),
        shoes: REST,
        sole: Color::from_rgb8(0xf3, 0xf5, 0xfa),
        hair: Color::from_rgb8(0x3a, 0x27, 0x1c),
        prop: Color::from_rgb8(0x3a, 0x46, 0x62),
        prop_edge: Color::from_rgb8(0x4b, 0x59, 0x7a),
        mat: Color::from_rgb8(0x3d, 0x4f, 0x7d),
        shadow: Color::rgba(0.0, 0.0, 0.0, 0.35),
    }
}
