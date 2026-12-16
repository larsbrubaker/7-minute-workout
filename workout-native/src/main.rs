//! Desktop entry point for the same timer, exercises and history UI as workout-web.
#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]

mod audio;
mod desktop;
use agg_gui_shell::{run, NoHost, RedrawPolicy, ShellConfig, ShellError};
use std::rc::Rc;
use workout_core::{build_app, install_theme_and_fonts, AppState, APP_TITLE};

fn main() -> Result<(), ShellError> {
    let icon = image::load_from_memory(include_bytes!("../../web/public/icon-192.png"))
        .map_err(ShellError::app)?
        .into_rgba8();
    let mut config = ShellConfig::new(APP_TITLE)
        .with_logical_size(480., 800.)
        .with_min_logical_size(340., 500.)
        .with_icon_rgba(icon.into_raw(), 192, 192)
        .with_redraw_policy(RedrawPolicy::Reactive);
    if let Some(path) = std::env::var_os("WORKOUT_SCREENSHOT") {
        config = config.with_screenshot(path, 6);
    }
    run(config, |init| {
        let fonts = install_theme_and_fonts(init.device_scale()).map_err(ShellError::app)?;
        let state = AppState::new(Rc::new(desktop::Desktop::new()));
        state.set_voice_packs(audio::packs());
        state.set_system_voices(audio::voices());
        Ok((build_app(&state, &fonts), NoHost))
    })
}
