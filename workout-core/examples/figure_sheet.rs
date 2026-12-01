//! Renders every exercise's keyframes into one PNG contact sheet (`figure_sheet.png`, or the
//! path given as the first argument), for checking the poses by eye.

use agg_gui::{Framebuffer, GfxCtx, Rect};
use workout_core::exercises::EXERCISES;
use workout_core::figure::{motion, paint_scene};
use workout_core::theme;

fn main() {
    let out = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "figure_sheet.png".to_string());
    let cell = 220.0;
    let cols = 4usize;
    let rows = EXERCISES.len();
    let (w, h) = ((cell * cols as f64) as u32, (cell * rows as f64) as u32);
    let mut fb = Framebuffer::new(w, h);
    {
        let mut ctx = GfxCtx::new(&mut fb);
        ctx.clear(theme::BG);
        for (row, ex) in EXERCISES.iter().enumerate() {
            let m = motion(ex.id);
            let style = theme::figure_style(theme::WORK);
            for (col, key) in m.keys.iter().take(cols).enumerate() {
                let x = col as f64 * cell;
                // Y-up: row 0 at the top.
                let y = h as f64 - (row as f64 + 1.0) * cell;
                let r = Rect::new(x + 4.0, y + 4.0, cell - 8.0, cell - 8.0);
                ctx.set_fill_color(theme::CARD);
                ctx.begin_path();
                ctx.rounded_rect(r.x, r.y, r.width, r.height, 10.0);
                ctx.fill();
                let s = key.pose.solve();
                paint_scene(&mut ctx, r, ex, &m, &s, &style, false, 400.0);
            }
        }
    }
    let png =
        agg_gui::encode_png_rgba_at_density(&fb.pixels_flipped(), w, h, 1).expect("png encodes");
    std::fs::write(&out, png).expect("png written");
    println!("wrote {out}");
}
