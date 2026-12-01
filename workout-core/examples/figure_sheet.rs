//! Renders the exercise figures into a PNG contact sheet, for checking the animation by eye.
//!
//! - `figure_sheet OUT.png` — every exercise's keyframes, one row each.
//! - `figure_sheet OUT.png --heroes` — every exercise's thumbnail pose, six to a row.
//! - `figure_sheet OUT.png NAME` — one loop of the exercise whose name contains `NAME`
//!   (case-insensitive), sampled at evenly spaced times, so the in-betweens the blending makes
//!   are visible too (read left to right, top to bottom).

use agg_gui::{Framebuffer, GfxCtx, Rect};
use workout_core::exercises::{Exercise, LIBRARY};
use workout_core::figure::{motion, paint_scene, Skeleton};
use workout_core::theme;

const CELL: f64 = 220.0;

/// Paint `cells` (exercise, skeleton) in a grid of `cols` columns.
fn sheet(cells: &[(&Exercise, Skeleton)], cols: usize) -> (Vec<u8>, u32, u32) {
    let rows = cells.len().div_ceil(cols);
    let (w, h) = ((CELL * cols as f64) as u32, (CELL * rows as f64) as u32);
    let mut fb = Framebuffer::new(w, h);
    {
        let mut ctx = GfxCtx::new(&mut fb);
        ctx.clear(theme::BG);
        let style = theme::figure_style(theme::WORK);
        for (i, (ex, skeleton)) in cells.iter().enumerate() {
            let (col, row) = (i % cols, i / cols);
            let x = col as f64 * CELL;
            // Y-up: row 0 at the top.
            let y = f64::from(h) - (row as f64 + 1.0) * CELL;
            let r = Rect::new(x + 4.0, y + 4.0, CELL - 8.0, CELL - 8.0);
            ctx.set_fill_color(theme::CARD);
            ctx.begin_path();
            ctx.rounded_rect(r.x, r.y, r.width, r.height, 10.0);
            ctx.fill();
            let m = motion(ex.id);
            paint_scene(&mut ctx, r, ex, &m, skeleton, &style, false, 400.0);
        }
    }
    (fb.pixels_flipped(), w, h)
}

fn main() {
    let mut args = std::env::args().skip(1);
    let out = args
        .next()
        .unwrap_or_else(|| "figure_sheet.png".to_string());
    let (pixels, w, h) = match args.next() {
        Some(flag) if flag == "--heroes" => {
            let cells: Vec<_> = LIBRARY
                .iter()
                .map(|ex| (ex, motion(ex.id).hero_skeleton()))
                .collect();
            sheet(&cells, 6)
        }
        Some(name) => {
            let needle = name.to_lowercase();
            let ex = LIBRARY
                .iter()
                .find(|e| e.name.to_lowercase().contains(&needle))
                .unwrap_or_else(|| panic!("no exercise matches {name:?}"));
            let m = motion(ex.id);
            let frames = 24;
            let cells: Vec<_> = (0..frames)
                .map(|i| (ex, m.sample(m.period() * f64::from(i) / f64::from(frames))))
                .collect();
            sheet(&cells, 8)
        }
        None => {
            let mut cells = Vec::new();
            for ex in &LIBRARY {
                let m = motion(ex.id);
                for col in 0..4 {
                    // Blank cells pad rows of exercises with fewer than four keys.
                    match m.keys.get(col) {
                        Some(key) => cells.push((ex, key.pose.solve())),
                        None => cells.push((ex, Skeleton::default())),
                    }
                }
            }
            sheet(&cells, 4)
        }
    };
    let png = agg_gui::encode_png_rgba_at_density(&pixels, w, h, 1).expect("png encodes");
    std::fs::write(&out, png).expect("png written");
    println!("wrote {out}");
}
