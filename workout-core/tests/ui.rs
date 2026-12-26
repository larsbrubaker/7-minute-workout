//! Headless UI tests: the real widget tree (`build_app`) over a `RecordingPlatform`, laid out
//! and painted into a software framebuffer at phone and desktop sizes, with clicks sent through
//! the same `App` entry points the web shell uses.
//!
//! `WORKOUT_SNAPSHOT_DIR=dir cargo test --test ui` also writes each screen as a PNG there, for
//! checking the look by eye.

use std::rc::Rc;
use std::time::Duration;

use agg_gui::{App, Framebuffer, GfxCtx, Modifiers, MouseButton, Size};
use web_time::Instant;
use workout_core::date::Date;
use workout_core::platform::RecordingPlatform;
use workout_core::ui::tab_bar::TAB_BAR_HEIGHT;
use workout_core::{build_app, install_theme_and_fonts, AppState, Screen};

const PHONE: Size = Size::new(375.0, 812.0);
const DESKTOP: Size = Size::new(1280.0, 800.0);

struct Harness {
    state: AppState,
    platform: Rc<RecordingPlatform>,
    app: App,
    size: Size,
}

impl Harness {
    fn new(size: Size) -> Self {
        let fonts = install_theme_and_fonts(1.0).expect("bundled fonts load");
        let platform = Rc::new(RecordingPlatform::new(
            Date::new(2026, 11, 30).expect("valid date"),
        ));
        let state = AppState::new(platform.clone());
        let app = build_app(&state, &fonts);
        let mut h = Self {
            state,
            platform,
            app,
            size,
        };
        h.frame();
        h
    }

    /// Lay out and paint one frame; returns RGBA pixels, top row first.
    fn frame(&mut self) -> Vec<u8> {
        self.app.layout(self.size);
        let mut fb = Framebuffer::new(self.size.width as u32, self.size.height as u32);
        {
            let mut ctx = GfxCtx::new(&mut fb);
            self.app.paint(&mut ctx);
        }
        fb.pixels_flipped()
    }

    /// Click at shell coordinates (Y down).
    fn click(&mut self, x: f64, y: f64) {
        self.app.on_mouse_move(x, y);
        self.app
            .on_mouse_down(x, y, MouseButton::Left, Modifiers::default());
        self.app
            .on_mouse_up(x, y, MouseButton::Left, Modifiers::default());
        self.frame();
    }

    /// Distinct colours in a frame (a blank or broken screen has very few).
    fn colour_count(&mut self) -> usize {
        let pixels = self.frame();
        let mut seen = std::collections::HashSet::new();
        for px in pixels.as_chunks::<4>().0.iter().step_by(7) {
            seen.insert([px[0] >> 3, px[1] >> 3, px[2] >> 3]);
        }
        seen.len()
    }

    fn snapshot(&mut self, name: &str) {
        let Ok(dir) = std::env::var("WORKOUT_SNAPSHOT_DIR") else {
            return;
        };
        let pixels = self.frame();
        let (w, h) = (self.size.width as u32, self.size.height as u32);
        let png = agg_gui::encode_png_rgba_at_density(&pixels, w, h, 1).expect("encodes");
        std::fs::write(format!("{dir}/{name}-{w}x{h}.png"), png).expect("writes snapshot");
    }

    /// Run the whole workout on simulated time.
    fn finish_workout(&mut self) {
        let mut t = Instant::now();
        self.state.tick(t);
        for _ in 0..(500 * 4) {
            t += Duration::from_millis(250);
            self.state.tick(t);
        }
        self.frame();
    }
}

#[test]
fn every_screen_paints_at_phone_and_desktop_sizes() {
    for size in [PHONE, DESKTOP] {
        let mut h = Harness::new(size);
        assert!(h.colour_count() > 20, "home looks blank at {size:?}");
        h.snapshot("home");
        h.state.go(Screen::History);
        assert!(h.colour_count() > 10, "history looks blank at {size:?}");
        h.snapshot("history-empty");
        h.state.use_demo_history();
        h.frame();
        h.snapshot("history-demo");
        h.state.go(Screen::Settings);
        assert!(h.colour_count() > 10, "settings looks blank at {size:?}");
        h.snapshot("settings");
        h.state.go(Screen::Home);
        h.state.start_workout();
        assert!(h.colour_count() > 20, "workout looks blank at {size:?}");
        h.snapshot("workout");
        let mut t = Instant::now();
        h.state.tick(t);
        for _ in 0..(16 * 4 + 1) {
            t += Duration::from_millis(250);
            h.state.tick(t);
        }
        h.snapshot("workout-working");
        h.finish_workout();
        assert_eq!(h.state.screen(), Screen::Complete);
        for _ in 0..20 {
            h.frame();
        }
        assert!(
            h.colour_count() > 20,
            "finish screen looks blank at {size:?}"
        );
        h.snapshot("complete");
    }
}

#[test]
fn the_tab_bar_switches_screens() {
    let mut h = Harness::new(PHONE);
    let y = PHONE.height - TAB_BAR_HEIGHT / 2.0;
    h.click(PHONE.width / 2.0, y);
    assert_eq!(h.state.screen(), Screen::History);
    h.click(PHONE.width * 5.0 / 6.0, y);
    assert_eq!(h.state.screen(), Screen::Settings);
    h.click(PHONE.width / 6.0, y);
    assert_eq!(h.state.screen(), Screen::Home);
}

#[test]
fn the_middle_control_pauses_and_resumes() {
    let mut h = Harness::new(PHONE);
    h.state.start_workout();
    h.frame();
    // The play / pause button sits centred above an 18 px margin; it is 78 px across.
    let (x, y) = (PHONE.width / 2.0, PHONE.height - 18.0 - 39.0);
    h.click(x, y);
    assert!(h.state.with_session(|s| s.is_paused()).unwrap_or(false));
    h.click(x, y);
    assert!(!h.state.with_session(|s| s.is_paused()).unwrap_or(true));
    assert!(!h.platform.calls_starting("say! Resume").is_empty());
}

#[test]
fn the_start_button_starts_a_workout() {
    let mut h = Harness::new(PHONE);
    // Below the page's top padding (18): the header (196), the moving picture under its margin
    // (14), then the button's own margin (14).
    let picture = 14.0 + workout_core::ui::hero::HERO_HEIGHT;
    h.click(PHONE.width / 2.0, 18.0 + 196.0 + picture + 14.0 + 32.0);
    assert_eq!(h.state.screen(), Screen::Workout);
    assert!(!h
        .platform
        .calls_starting("say! Get ready. First up: Jumping jacks.")
        .is_empty());
}

#[test]
fn every_settings_tab_and_the_add_menu_paint() {
    use workout_core::state::SettingsTab;
    use workout_core::voice::{SystemVoice, VoicePack};
    for size in [PHONE, DESKTOP] {
        let mut h = Harness::new(size);
        h.state.go(Screen::Settings);
        h.state.set_voice_packs(VoicePack::parse_index(
            r#"{"packs":[{"id":"sam","name":"Sam","about":"Warm.","files":["go.mp3","oops.mp3"]}]}"#,
        ));
        h.state.set_system_voices(vec![SystemVoice {
            name: "Ava - English (United States)".into(),
            lang: "en-US".into(),
        }]);
        for tab in SettingsTab::ALL {
            h.state.set_settings_tab(tab);
            assert!(h.colour_count() > 10, "{tab:?} looks blank at {size:?}");
            h.snapshot(&format!("settings-{}", tab.label().to_lowercase()));
        }
        h.state.set_settings_tab(SettingsTab::Routine);
        h.state.toggle_add_menu();
        assert!(
            h.colour_count() > 20,
            "the add menu looks blank at {size:?}"
        );
        h.snapshot("settings-add-menu");
    }
}

#[test]
fn dragging_a_routine_row_by_its_grip_moves_it() {
    let mut h = Harness::new(PHONE);
    h.state.go(Screen::Settings);
    h.frame();
    // Find the first row's grip: scan down the page's left edge (the grip strip sits just
    // inside the page padding) for the y where a short drag starts moving rows.
    let x = 16.0 + 20.0;
    let mut y = 100.0;
    let mut moved = false;
    while !moved && y < 300.0 {
        h.app.on_mouse_move(x, y);
        h.app
            .on_mouse_down(x, y, MouseButton::Left, Modifiers::default());
        for step in 1..=20 {
            h.app.on_mouse_move(x, y + step as f64 * 9.0);
            h.frame();
        }
        h.app
            .on_mouse_up(x, y + 180.0, MouseButton::Left, Modifiers::default());
        h.frame();
        moved = h.state.settings().routine[0] != workout_core::exercises::ExerciseId::JumpingJacks;
        y += 6.0;
    }
    assert!(moved, "no drag moved the first exercise");
    // Jumping jacks went down two places (80 px rows, 180 px drag).
    let routine = h.state.settings().routine;
    assert_eq!(
        routine[2],
        workout_core::exercises::ExerciseId::JumpingJacks,
        "{routine:?}"
    );
    assert!(h.state.can_undo_routine());
    h.state.undo_routine();
    assert!(h.state.settings().is_classic_routine());
}
