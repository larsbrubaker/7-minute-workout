//! Fonts and the Font Awesome code points, installed once at start-up by the web shell and the
//! headless tests so both render identically.
//!
//! Text is Nunito (SIL OFL 1.1, `assets/fonts/`): Regular for body text, Bold for headings and
//! the big timer digits. Both carry agg-gui's standard fallback chain, which puts Font Awesome
//! 4.7 behind them, so an icon is its code point drawn as ordinary text ([`fa`]).

use std::sync::Arc;

use agg_gui::fonts::with_standard_fallbacks;
use agg_gui::text::Font;
use agg_gui::{font_settings, set_device_scale};

static NUNITO_REGULAR: &[u8] = include_bytes!("../assets/fonts/Nunito_Regular.ttf");
static NUNITO_BOLD: &[u8] = include_bytes!("../assets/fonts/Nunito_Bold.ttf");

/// Font Awesome 4.7 code points the app uses (checked against the bundled face in the tests).
pub mod fa {
    pub const PLAY: char = '\u{f04b}';
    pub const PAUSE: char = '\u{f04c}';
    pub const STEP_FORWARD: char = '\u{f051}';
    pub const STEP_BACKWARD: char = '\u{f048}';
    pub const TIMES: char = '\u{f00d}';
    pub const VOLUME_UP: char = '\u{f028}';
    pub const VOLUME_OFF: char = '\u{f026}';
    pub const HOME: char = '\u{f015}';
    pub const CALENDAR: char = '\u{f073}';
    pub const COG: char = '\u{f013}';
    pub const FIRE: char = '\u{f06d}';
    pub const TROPHY: char = '\u{f091}';
    pub const CHECK: char = '\u{f00c}';
    pub const CHECK_CIRCLE: char = '\u{f058}';
    pub const CLOCK_O: char = '\u{f017}';
    pub const BOLT: char = '\u{f0e7}';
    pub const CHEVRON_LEFT: char = '\u{f053}';
    pub const CHEVRON_RIGHT: char = '\u{f054}';
    pub const HEARTBEAT: char = '\u{f21e}';
    pub const STAR: char = '\u{f005}';
    pub const REFRESH: char = '\u{f021}';
    pub const TRASH: char = '\u{f1f8}';
    pub const BULLHORN: char = '\u{f0a1}';
    pub const CIRCLE_O_NOTCH: char = '\u{f1ce}';
    pub const CHEVRON_UP: char = '\u{f077}';
    pub const CHEVRON_DOWN: char = '\u{f078}';
    pub const PLUS: char = '\u{f067}';
    pub const MICROPHONE: char = '\u{f130}';
    pub const CIRCLE_O: char = '\u{f10c}';
    pub const DOT_CIRCLE_O: char = '\u{f192}';
    pub const UNDO: char = '\u{f0e2}';
    pub const EXCHANGE: char = '\u{f0ec}';
    pub const BARS: char = '\u{f0c9}';
    pub const CARET_DOWN: char = '\u{f0d7}';
    pub const CARET_UP: char = '\u{f0d8}';

    /// Every code point above, for the coverage test.
    pub const ALL: [char; 35] = [
        PLAY,
        PAUSE,
        STEP_FORWARD,
        STEP_BACKWARD,
        TIMES,
        VOLUME_UP,
        VOLUME_OFF,
        HOME,
        CALENDAR,
        COG,
        FIRE,
        TROPHY,
        CHECK,
        CHECK_CIRCLE,
        CLOCK_O,
        BOLT,
        CHEVRON_LEFT,
        CHEVRON_RIGHT,
        HEARTBEAT,
        STAR,
        REFRESH,
        TRASH,
        BULLHORN,
        CIRCLE_O_NOTCH,
        CHEVRON_UP,
        CHEVRON_DOWN,
        PLUS,
        MICROPHONE,
        CIRCLE_O,
        DOT_CIRCLE_O,
        UNDO,
        EXCHANGE,
        BARS,
        CARET_DOWN,
        CARET_UP,
    ];
}

/// The faces the widgets draw with.
#[derive(Clone)]
pub struct Fonts {
    /// Nunito Regular with Font Awesome behind it.
    pub ui: Arc<Font>,
    /// Nunito Bold with Font Awesome behind it.
    pub bold: Arc<Font>,
}

/// Install the look and fonts for a display at `device_scale`.
pub fn install_theme_and_fonts(device_scale: f64) -> Result<Fonts, &'static str> {
    set_device_scale(device_scale);
    crate::theme::install_visuals();
    let ui = Arc::new(with_standard_fallbacks(Font::from_slice(NUNITO_REGULAR)?));
    let bold = Arc::new(with_standard_fallbacks(Font::from_slice(NUNITO_BOLD)?));
    font_settings::set_system_font(Some(Arc::clone(&ui)));
    Ok(Fonts { ui, bold })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fonts_cover_the_text_and_icons_the_app_draws() {
        let fonts = install_theme_and_fonts(1.0).expect("bundled fonts load");
        for ch in "7 Minute Workout 0123456789:·—–% GET READY REST Next up ×".chars() {
            assert!(fonts.ui.has_glyph(ch), "UI font is missing {ch:?}");
            assert!(fonts.bold.has_glyph(ch), "bold font is missing {ch:?}");
        }
        for icon in fa::ALL {
            assert!(
                fonts.ui.has_glyph(icon),
                "icon U+{:04X} missing",
                icon as u32
            );
        }
    }

    #[test]
    fn icon_code_points_are_distinct() {
        for (i, a) in fa::ALL.iter().enumerate() {
            for b in &fa::ALL[i + 1..] {
                assert_ne!(a, b);
            }
        }
    }
}
