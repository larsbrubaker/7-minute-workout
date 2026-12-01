//! Renders the app icons into `web/public/` (favicon, Apple touch icon, the manifest's 192 and
//! 512 px icons): the jumping-jack figure from `figure::motions` on the work colour, drawn by
//! the same code as the app. Run after changing the figure or the palette:
//! `cargo run -p workout-core --example make_icons`.

use std::path::Path;

use agg_gui::{Framebuffer, GfxCtx, Rect};
use workout_core::exercises::{ExerciseId, EXERCISES};
use workout_core::figure::{motion, paint_scene, FigureStyle};
use workout_core::theme;

fn icon(size: u32) -> Vec<u8> {
    let mut fb = Framebuffer::new(size, size);
    {
        let mut ctx = GfxCtx::new(&mut fb);
        // Full bleed, so the 512 px icon also works as a maskable icon.
        ctx.clear(theme::WORK);
        let s = f64::from(size);
        let ex = EXERCISES
            .iter()
            .find(|e| e.id == ExerciseId::JumpingJacks)
            .expect("jumping jacks is in the circuit");
        let m = motion(ex.id);
        let style = FigureStyle {
            shirt: theme::BG,
            mat: theme::WORK_DEEP,
            shadow: agg_gui::Color::rgba(0.0, 0.0, 0.0, 0.18),
            ..theme::figure_style(theme::BG)
        };
        // Keep inside the maskable safe zone (the middle 80 %).
        let inset = s * 0.16;
        let area = Rect::new(inset, inset, s - 2.0 * inset, s - 2.0 * inset);
        paint_scene(&mut ctx, area, ex, &m, &m.hero_skeleton(), &style, false, s);
    }
    agg_gui::encode_png_rgba_at_density(&fb.pixels_flipped(), size, size, 1).expect("png encodes")
}

fn main() {
    let out = Path::new(env!("CARGO_MANIFEST_DIR")).join("../web/public");
    for (name, size) in [
        ("favicon.png", 64),
        ("apple-touch-icon.png", 180),
        ("icon-192.png", 192),
        ("icon-512.png", 512),
    ] {
        std::fs::write(out.join(name), icon(size)).expect("icon written");
        println!("wrote {name}");
    }
}
