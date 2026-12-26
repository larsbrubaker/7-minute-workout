//! The shapes the figure and its props are made of: tapered limbs and smooth outlines, lit from
//! the upper left.
//!
//! Shapes are given in world space and lit in screen space, so a mirrored figure is still lit
//! from the same side of the picture. The light is two flat fills (the shape in its shaded
//! colour, then all but the strip away from the light in its own): a gradient fill costs a
//! texture each on the GPU and a whole-screen mask in software, and a figure has some twenty
//! shapes, with several figures on screen at once.

use agg_gui::draw_ctx::{GradientSpread, GradientStop, LinearGradientPaint};
use agg_gui::{Color, DrawCtx, TransAffine};

use super::render::Fit;
use super::skeleton::V2;

/// Toward the light, on screen (Y up).
const LIGHT: V2 = V2::new(-0.5, 0.866);

pub(super) fn darker(c: Color, amount: f32) -> Color {
    c.lerp(Color::black(), amount).with_alpha(c.a)
}

pub(super) fn lighter(c: Color, amount: f32) -> Color {
    c.lerp(Color::white(), amount).with_alpha(c.a)
}

pub(super) fn linear(
    from: (f64, f64),
    to: (f64, f64),
    stops: &[(f64, Color)],
) -> LinearGradientPaint {
    LinearGradientPaint {
        x1: from.0,
        y1: from.1,
        x2: to.0,
        y2: to.1,
        transform: TransAffine::new(),
        spread: GradientSpread::Pad,
        stops: stops
            .iter()
            .map(|&(offset, color)| GradientStop { offset, color })
            .collect(),
    }
}

/// How much of the side away from the light is not in shade.
const LIT_PART: f64 = 0.3;

/// A limb from `a` (radius `ra`) to `b` (radius `rb`), swelling to `belly` partway: round ends,
/// smooth sides. `grow` widens it all round (for the dark edge behind a limb).
#[allow(clippy::too_many_arguments)]
pub(super) fn limb(
    ctx: &mut dyn DrawCtx,
    fit: &Fit,
    a: V2,
    ra: f64,
    b: V2,
    rb: f64,
    belly: f64,
    paint: Paint,
) {
    let grow = match paint {
        Paint::Lit(_) => 0.0,
        Paint::Flat(_, grow) => grow,
    };
    let along = b.minus(a);
    let len = along.len().max(1e-9);
    let u = along.scale(1.0 / len);
    let n = V2::new(-u.y, u.x);
    let (ra, rb, belly) = (ra + grow, rb + grow, belly + grow);
    let at = |t: f64, side: f64| a.plus(u.scale(len * t)).plus(n.scale(side));
    let cap = |c: V2, r: f64, dir: f64, side: f64| {
        c.plus(u.scale(dir * r * 0.72))
            .plus(n.scale(side * r * 0.72))
    };
    let pts = [
        at(0.0, ra),
        at(0.4, belly),
        at(1.0, rb),
        cap(b, rb, 1.0, 1.0),
        b.plus(u.scale(rb)),
        cap(b, rb, 1.0, -1.0),
        at(1.0, -rb),
        at(0.4, -belly),
        at(0.0, -ra),
        cap(a, ra, -1.0, -1.0),
        a.minus(u.scale(ra)),
        cap(a, ra, -1.0, 1.0),
    ];
    outline(ctx, fit, &pts, a, b, paint);
}

/// How a shape is filled.
#[derive(Clone, Copy)]
pub(super) enum Paint {
    /// Lit from the upper left.
    Lit(Color),
    /// One colour, the shape widened by this much.
    Flat(Color, f64),
}

/// A smooth closed outline through `pts`, lit across the line `a` to `b`. A shape pointing at the
/// light has no shade, and the shade deepens as it turns, so nothing flips as a limb swings past.
pub(super) fn outline(ctx: &mut dyn DrawCtx, fit: &Fit, pts: &[V2], a: V2, b: V2, paint: Paint) {
    let screen: Vec<V2> = pts.iter().map(|&p| fit.at(p)).collect();
    let color = match paint {
        Paint::Flat(color, _) => color,
        Paint::Lit(color) => {
            let (a, b) = (fit.at(a), fit.at(b));
            let along = b.minus(a);
            let len = along.len().max(1e-9);
            let n = V2::new(-along.y / len, along.x / len);
            let facing = n.x * LIGHT.x + n.y * LIGHT.y;
            let to_light = n.scale(facing.signum());
            ctx.set_fill_color(darker(color, 0.24 * facing.abs() as f32));
            smooth_path(ctx, &screen);
            ctx.fill();
            let lit: Vec<V2> = screen
                .iter()
                .map(|&p| {
                    let off = p.minus(a);
                    let side = off.x * to_light.x + off.y * to_light.y;
                    if side < 0.0 {
                        p.minus(to_light.scale(side * (1.0 - LIT_PART)))
                    } else {
                        p
                    }
                })
                .collect();
            ctx.set_fill_color(color);
            smooth_path(ctx, &lit);
            ctx.fill();
            return;
        }
    };
    ctx.set_fill_color(color);
    smooth_path(ctx, &screen);
    ctx.fill();
}

/// A closed Catmull-Rom curve through `pts` (screen).
fn smooth_path(ctx: &mut dyn DrawCtx, pts: &[V2]) {
    let n = pts.len();
    ctx.begin_path();
    if n < 3 {
        return;
    }
    let p = |i: usize| pts[i % n];
    let start = p(0);
    ctx.move_to(start.x, start.y);
    for i in 0..n {
        let (p0, p1, p2, p3) = (p(i + n - 1), p(i), p(i + 1), p(i + 2));
        let c1 = p1.plus(p2.minus(p0).scale(1.0 / 6.0));
        let c2 = p2.minus(p3.minus(p1).scale(1.0 / 6.0));
        ctx.cubic_to(c1.x, c1.y, c2.x, c2.y, p2.x, p2.y);
    }
    ctx.close_path();
}

pub(super) fn dot(ctx: &mut dyn DrawCtx, fit: &Fit, c: V2, radius: f64, color: Color) {
    let p = fit.at(c);
    ctx.set_fill_color(color);
    ctx.begin_path();
    ctx.circle(p.x, p.y, radius * fit.scale);
    ctx.fill();
}

/// A soft round shadow on the floor, `w` wide at its middle `c`.
pub(super) fn floor_shadow(ctx: &mut dyn DrawCtx, fit: &Fit, c: V2, w: f64, color: Color) {
    let p = fit.at(c);
    for (grow, alpha) in [(1.0, 0.3), (0.78, 0.35), (0.55, 0.45)] {
        ctx.set_fill_color(color.with_alpha(color.a * alpha));
        ctx.begin_path();
        ctx.ellipse(
            p.x,
            p.y,
            w * grow * fit.scale,
            w * grow * 0.12 * fit.scale,
            0.0,
            0.0,
            std::f64::consts::TAU,
            true,
        );
        ctx.fill();
    }
}
