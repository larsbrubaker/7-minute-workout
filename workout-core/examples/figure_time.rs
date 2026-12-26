//! How long one picture takes to paint in the software renderer, big (with its room) and as a
//! thumbnail: `cargo run -p workout-core --example figure_time`.

use std::time::Instant;

use agg_gui::{Framebuffer, GfxCtx, Rect};
use workout_core::exercises::ExerciseId;
use workout_core::figure::{motion, paint_room, paint_scene};
use workout_core::theme;

fn main() {
    let ex = ExerciseId::JumpingJacks.info();
    let m = motion(ex.id);
    let style = theme::figure_style(theme::WORK);
    for (name, w, h, room) in [
        ("big", 343.0, 281.0, true),
        ("thumbnail", 92.0, 88.0, false),
    ] {
        let mut fb = Framebuffer::new(375, 812);
        let mut ctx = GfxCtx::new(&mut fb);
        let rect = Rect::new(10.0, 10.0, w, h);
        let n = 20;
        let (mut room_ms, mut scene_ms) = (0.0, 0.0);
        for i in 0..n {
            let t = Instant::now();
            if room {
                paint_room(&mut ctx, rect, rect, 20.0, ex, &m, theme::WORK, 260.0);
            }
            room_ms += t.elapsed().as_secs_f64() * 1e3;
            let t = Instant::now();
            let s = m.sample(f64::from(i) * 0.05);
            paint_scene(&mut ctx, rect, ex, &m, &s, &style, false, 260.0);
            scene_ms += t.elapsed().as_secs_f64() * 1e3;
        }
        let n = f64::from(n);
        println!(
            "{name}: room {:.2} ms, figure {:.2} ms",
            room_ms / n,
            scene_ms / n
        );
    }
}
