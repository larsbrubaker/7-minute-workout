//! Paints the athlete on a solved [`Skeleton`]: tapered arms and legs, a torso with shoulders and
//! a waist, a T-shirt, shorts, socks and trainers, a head with a face.
//!
//! Painted back to front: side on, the far limbs (darker), torso, head, near limbs; from the
//! front, both legs go behind the shirt. The near limbs sit on a thin dark edge so an arm reads against a shirt of the same
//! colour.

use agg_gui::{Color, DrawCtx, LineCap};

use super::brush::{darker, dot, limb, outline, Paint};
use super::motions::View;
use super::render::{front_spread, spread_skeleton, FigureStyle, Fit};
use super::skeleton::{Side, Skeleton, FOOT, HEAD_RADIUS, V2};

/// Half the length of a dumbbell's handle and plates.
pub(super) const DUMBBELL_HALF: f64 = 0.11;
/// Widest half-width of the torso, seen from the front (at the shoulders).
pub(super) const FRONT_CHEST: f64 = 0.125;

const EDGE: f64 = 0.012;
const EDGE_COLOR: Color = Color::rgba(0.04, 0.06, 0.11, 0.55);

/// Paint the whole figure.
pub(super) fn paint_figure(
    ctx: &mut dyn DrawCtx,
    fit: &Fit,
    s: &Skeleton,
    view: View,
    style: &FigureStyle,
    dumbbells: bool,
) {
    let front = view == View::Front;
    leg(ctx, fit, s, false, view, style);
    if front {
        leg(ctx, fit, s, true, view, style);
    }
    arm(ctx, fit, s, false, view, style, dumbbells);
    neck(ctx, fit, s, style);
    torso(ctx, fit, s, view, style);
    head(ctx, fit, s, view, style);
    if !front {
        leg(ctx, fit, s, true, view, style);
    }
    arm(ctx, fit, s, true, view, style, dumbbells);
}

/// How much darker a side's limbs are: the far ones, side on.
fn dim(near: bool, view: View) -> f32 {
    if near || view == View::Front {
        0.0
    } else {
        0.34
    }
}

fn leg(
    ctx: &mut dyn DrawCtx,
    fit: &Fit,
    s: &Skeleton,
    near: bool,
    view: View,
    style: &FigureStyle,
) {
    let (_, out) = front_spread(s, view);
    let hip = s.hip.plus(out.scale(if near { 1.0 } else { -1.0 }));
    let spread = spread_skeleton(s, view);
    let side = if near { &spread.near } else { &spread.far };
    let c = |color: Color| darker(color, dim(near, view));
    // From the front no limb crosses the body, so none needs the edge.
    paint_leg(
        ctx,
        fit,
        hip,
        side,
        view,
        style,
        &c,
        near && view == View::Side,
    );
}

fn arm(
    ctx: &mut dyn DrawCtx,
    fit: &Fit,
    s: &Skeleton,
    near: bool,
    view: View,
    style: &FigureStyle,
    dumbbells: bool,
) {
    let (out, _) = front_spread(s, view);
    let shoulder = s.shoulder.plus(out.scale(if near { 1.0 } else { -1.0 }));
    let spread = spread_skeleton(s, view);
    let side = if near { &spread.near } else { &spread.far };
    let c = |color: Color| darker(color, dim(near, view));
    paint_arm(
        ctx,
        fit,
        shoulder,
        side,
        style,
        &c,
        near && view == View::Side,
    );
    if dumbbells {
        let plate = c(Color::from_rgb8(0x8f, 0x9b, 0xb0));
        let bar = c(Color::from_rgb8(0xd5, 0xdc, 0xe8));
        dumbbell(ctx, fit, side, view, plate, bar);
    }
    paint_hand(ctx, fit, side, c(style.skin), dumbbells);
}

#[allow(clippy::too_many_arguments)]
fn paint_leg(
    ctx: &mut dyn DrawCtx,
    fit: &Fit,
    hip: V2,
    side: &Side,
    view: View,
    style: &FigureStyle,
    c: &dyn Fn(Color) -> Color,
    edge: bool,
) {
    let hem = hip.lerp(side.knee, 0.68);
    if edge {
        let e = Paint::Flat(EDGE_COLOR, EDGE);
        limb(ctx, fit, hip, 0.072, side.knee, 0.05, 0.072, e);
        limb(ctx, fit, side.knee, 0.05, side.ankle, 0.032, 0.054, e);
    }
    limb(
        ctx,
        fit,
        side.knee,
        0.049,
        side.ankle,
        0.031,
        0.053,
        Paint::Lit(c(style.skin)),
    );
    limb(
        ctx,
        fit,
        hip,
        0.062,
        side.knee,
        0.05,
        0.064,
        Paint::Lit(c(style.skin)),
    );
    limb(
        ctx,
        fit,
        hip,
        0.074,
        hem,
        0.067,
        0.074,
        Paint::Lit(c(style.shorts)),
    );
    // Sock.
    let cuff = side.knee.lerp(side.ankle, 0.76);
    limb(
        ctx,
        fit,
        cuff,
        0.037,
        side.ankle,
        0.034,
        0.036,
        Paint::Lit(c(style.sock)),
    );
    shoe(ctx, fit, side, view, c(style.shoes), c(style.sole));
}

/// A trainer: the ankle is its origin, the toe its direction, and its sole faces away from the
/// shin, a planted foot's thickness below the ankle.
fn shoe(ctx: &mut dyn DrawCtx, fit: &Fit, side: &Side, view: View, upper: Color, sole: Color) {
    let d = V2::dir(side.foot_angle);
    let mut up = V2::new(-d.y, d.x);
    let shin = side.knee.minus(side.ankle);
    if up.x * shin.x + up.y * shin.y < 0.0 {
        up = up.scale(-1.0);
    }
    let len = if view == View::Front { 0.6 } else { 1.0 };
    let p = |x: f64, y: f64| side.ankle.plus(d.scale(x * len)).plus(up.scale(y));
    let tip = FOOT + 0.035;
    outline(
        ctx,
        fit,
        &[
            p(-0.052, -0.012),
            p(-0.05, 0.025),
            p(-0.02, 0.045),
            p(0.025, 0.04),
            p(0.075, 0.008),
            p(tip - 0.03, -0.006),
            p(tip, -0.026),
            p(0.06, -0.034),
            p(-0.04, -0.034),
        ],
        p(-0.05, 0.0),
        p(tip, 0.0),
        Paint::Lit(upper),
    );
    limb(
        ctx,
        fit,
        p(-0.042, -0.034),
        0.011,
        p(tip - 0.012, -0.034),
        0.011,
        0.011,
        Paint::Flat(sole, 0.0),
    );
}

fn paint_arm(
    ctx: &mut dyn DrawCtx,
    fit: &Fit,
    shoulder: V2,
    side: &Side,
    style: &FigureStyle,
    c: &dyn Fn(Color) -> Color,
    edge: bool,
) {
    let cuff = shoulder.lerp(side.elbow, 0.56);
    let wrist = side.elbow.lerp(side.hand, 0.94);
    if edge {
        let e = Paint::Flat(EDGE_COLOR, EDGE);
        limb(ctx, fit, shoulder, 0.054, cuff, 0.05, 0.054, e);
        limb(ctx, fit, shoulder, 0.046, side.elbow, 0.037, 0.045, e);
        limb(ctx, fit, side.elbow, 0.036, wrist, 0.025, 0.04, e);
    }
    limb(
        ctx,
        fit,
        shoulder,
        0.046,
        side.elbow,
        0.036,
        0.045,
        Paint::Lit(c(style.skin)),
    );
    limb(
        ctx,
        fit,
        side.elbow,
        0.036,
        wrist,
        0.025,
        0.04,
        Paint::Lit(c(style.skin)),
    );
    limb(
        ctx,
        fit,
        shoulder,
        0.056,
        cuff,
        0.05,
        0.055,
        Paint::Lit(c(style.shirt)),
    );
}

/// A palm with a thumb; flat when it is planted on the floor, a fist round a dumbbell.
fn paint_hand(ctx: &mut dyn DrawCtx, fit: &Fit, side: &Side, skin: Color, fist: bool) {
    if fist {
        dot(ctx, fit, side.hand, 0.042, skin);
        return;
    }
    let along = side.hand.minus(side.elbow);
    let along = along.scale(1.0 / along.len().max(1e-9));
    if side.hand.y < 0.06 && along.y < -0.5 {
        let y = 0.024;
        limb(
            ctx,
            fit,
            V2::new(side.hand.x - 0.012, y + 0.008),
            0.032,
            V2::new(side.hand.x + 0.058, y - 0.004),
            0.019,
            0.027,
            Paint::Lit(skin),
        );
        return;
    }
    let across = V2::new(-along.y, along.x);
    let tip = side.hand.plus(along.scale(0.03));
    limb(
        ctx,
        fit,
        side.hand.minus(along.scale(0.012)),
        0.029,
        tip,
        0.024,
        0.036,
        Paint::Lit(skin),
    );
    limb(
        ctx,
        fit,
        side.hand.plus(across.scale(0.02)),
        0.014,
        side.hand.plus(across.scale(0.044)).plus(along.scale(0.022)),
        0.011,
        0.014,
        Paint::Lit(skin),
    );
}

fn torso(ctx: &mut dyn DrawCtx, fit: &Fit, s: &Skeleton, view: View, style: &FigureStyle) {
    let axis = s.neck.minus(s.hip);
    // Toward the chest side on (+x when upright), toward the near side from the front.
    let len = axis.len().max(1e-9);
    let out = V2::new(axis.y / len, -axis.x / len);
    let p = |t: f64, side: f64| s.hip.plus(axis.scale(t)).plus(out.scale(side));
    let (shirt, shorts): (Vec<V2>, Vec<V2>) = match view {
        View::Front => (
            [
                (0.1, 0.092),
                (0.36, 0.084),
                (0.66, 0.108),
                (0.88, FRONT_CHEST),
                (0.985, 0.088),
                (1.02, 0.04),
            ]
            .iter()
            .map(|&(t, x)| p(t, x))
            .chain(
                [
                    (1.02, -0.04),
                    (0.985, -0.088),
                    (0.88, -FRONT_CHEST),
                    (0.66, -0.108),
                    (0.36, -0.084),
                    (0.1, -0.092),
                ]
                .iter()
                .map(|&(t, x)| p(t, x)),
            )
            .collect(),
            vec![
                p(0.17, 0.09),
                p(0.17, -0.09),
                p(-0.02, -0.112),
                p(-0.12, -0.075),
                p(-0.13, 0.0),
                p(-0.12, 0.075),
                p(-0.02, 0.112),
            ],
        ),
        View::Side => (
            vec![
                p(0.08, 0.076),
                p(0.36, 0.072),
                p(0.7, 0.096),
                p(0.9, 0.078),
                p(1.03, 0.032),
                p(1.03, -0.036),
                p(0.88, -0.078),
                p(0.62, -0.082),
                p(0.34, -0.062),
                p(0.08, -0.08),
            ],
            vec![
                p(0.17, 0.072),
                p(0.17, -0.072),
                p(0.02, -0.096),
                p(-0.1, -0.07),
                p(-0.13, 0.0),
                p(-0.08, 0.066),
                p(0.02, 0.078),
            ],
        ),
    };
    outline(
        ctx,
        fit,
        &shorts,
        p(-0.1, 0.0),
        p(0.15, 0.0),
        Paint::Lit(style.shorts),
    );
    outline(ctx, fit, &shirt, s.hip, s.neck, Paint::Lit(style.shirt));
}

fn neck(ctx: &mut dyn DrawCtx, fit: &Fit, s: &Skeleton, style: &FigureStyle) {
    let base = s.neck.lerp(s.hip, 0.04);
    limb(
        ctx,
        fit,
        base,
        0.046,
        s.head,
        0.04,
        0.04,
        Paint::Lit(darker(style.skin, 0.1)),
    );
}

fn head(ctx: &mut dyn DrawCtx, fit: &Fit, s: &Skeleton, view: View, style: &FigureStyle) {
    let up = V2::dir(s.head_angle);
    // Facing +x with the head upright, "forward" is +x. (A mirrored fit reflects it with
    // everything else.)
    let fwd = V2::new(up.y, -up.x);
    let r = HEAD_RADIUS;
    // Head coordinates in head radii: x forward (or to the near side), y to the crown.
    let p = |x: f64, y: f64| s.head.plus(fwd.scale(x * r)).plus(up.scale(y * r));
    let shape = |ctx: &mut dyn DrawCtx, pts: &[(f64, f64)], color: Color| {
        let pts: Vec<V2> = pts.iter().map(|&(x, y)| p(x, y)).collect();
        outline(ctx, fit, &pts, p(0.0, -0.9), p(0.0, 0.9), Paint::Lit(color));
    };
    let ink = Color::from_rgb8(0x2a, 0x1d, 0x1a);
    ctx.set_line_cap(LineCap::Round);
    let stroke = |ctx: &mut dyn DrawCtx, a: V2, m: V2, b: V2, width: f64, color: Color| {
        let (a, m, b) = (fit.at(a), fit.at(m), fit.at(b));
        ctx.set_stroke_color(color);
        ctx.set_line_width((width * r * fit.scale).max(0.6));
        ctx.begin_path();
        ctx.move_to(a.x, a.y);
        ctx.quad_to(m.x, m.y, b.x, b.y);
        ctx.stroke();
    };
    match view {
        View::Side => {
            shape(
                ctx,
                &[
                    (0.0, 0.92),
                    (0.55, 0.72),
                    (0.78, 0.3),
                    (0.8, 0.08),
                    (0.96, -0.12),
                    (0.82, -0.24),
                    (0.8, -0.5),
                    (0.62, -0.84),
                    (0.2, -0.86),
                    (-0.2, -0.6),
                    (-0.72, -0.3),
                    (-0.84, 0.25),
                    (-0.55, 0.75),
                ],
                style.skin,
            );
            shape(
                ctx,
                &[
                    (0.66, 0.6),
                    (0.4, 0.98),
                    (-0.1, 1.1),
                    (-0.66, 0.88),
                    (-0.98, 0.3),
                    (-0.86, -0.32),
                    (-0.5, -0.62),
                    (-0.34, -0.3),
                    (-0.28, 0.08),
                    (-0.06, 0.12),
                    (0.02, 0.42),
                    (0.36, 0.5),
                ],
                style.hair,
            );
            // Ear, eye, brow, mouth.
            dot(ctx, fit, p(-0.13, -0.1), 0.17 * r, darker(style.skin, 0.12));
            dot(ctx, fit, p(0.52, 0.07), 0.085 * r, ink);
            stroke(
                ctx,
                p(0.36, 0.27),
                p(0.52, 0.36),
                p(0.68, 0.27),
                0.08,
                style.hair,
            );
            stroke(
                ctx,
                p(0.44, -0.46),
                p(0.58, -0.54),
                p(0.74, -0.44),
                0.07,
                ink.with_alpha(0.75),
            );
        }
        View::Front => {
            for x in [-0.82, 0.82] {
                dot(ctx, fit, p(x, -0.06), 0.16 * r, darker(style.skin, 0.12));
            }
            shape(
                ctx,
                &[
                    (0.0, 0.94),
                    (0.6, 0.72),
                    (0.82, 0.2),
                    (0.74, -0.4),
                    (0.36, -0.86),
                    (0.0, -0.96),
                    (-0.36, -0.86),
                    (-0.74, -0.4),
                    (-0.82, 0.2),
                    (-0.6, 0.72),
                ],
                style.skin,
            );
            // Flat: folding the fringe along the face for its shade leaves a sliver on the forehead.
            let hair = [
                (0.84, 0.12),
                (0.92, 0.6),
                (0.5, 1.04),
                (0.0, 1.14),
                (-0.5, 1.04),
                (-0.92, 0.6),
                (-0.84, 0.12),
                (-0.7, 0.4),
                (-0.36, 0.6),
                (0.1, 0.52),
                (0.5, 0.62),
                (0.7, 0.4),
            ]
            .map(|(x, y)| p(x, y));
            outline(
                ctx,
                fit,
                &hair,
                p(0.0, -0.9),
                p(0.0, 0.9),
                Paint::Flat(style.hair, 0.0),
            );
            for x in [-0.32, 0.32] {
                dot(ctx, fit, p(x, 0.02), 0.085 * r, ink);
                stroke(
                    ctx,
                    p(x - 0.15, 0.22),
                    p(x, 0.31),
                    p(x + 0.15, 0.22),
                    0.08,
                    style.hair,
                );
            }
            stroke(
                ctx,
                p(-0.22, -0.46),
                p(0.0, -0.62),
                p(0.22, -0.46),
                0.08,
                ink.with_alpha(0.75),
            );
        }
    }
}

/// A dumbbell in the hand. Side on, it is seen end-on (a plate); from the front, it lies across
/// the forearm.
fn dumbbell(ctx: &mut dyn DrawCtx, fit: &Fit, side: &Side, view: View, plate: Color, bar: Color) {
    match view {
        View::Side => {
            dot(ctx, fit, side.hand, 0.085, darker(plate, 0.3));
            dot(ctx, fit, side.hand, 0.074, plate);
            dot(ctx, fit, side.hand, 0.03, bar);
        }
        View::Front => {
            let along = side.hand.minus(side.elbow);
            let len = along.len().max(1e-9);
            let across = V2::new(-along.y / len, along.x / len);
            let end = |k: f64| side.hand.plus(across.scale(k));
            limb(
                ctx,
                fit,
                end(-DUMBBELL_HALF),
                0.016,
                end(DUMBBELL_HALF),
                0.016,
                0.016,
                Paint::Lit(bar),
            );
            for k in [-1.0, 1.0] {
                limb(
                    ctx,
                    fit,
                    end(k * 0.072),
                    0.05,
                    end(k * DUMBBELL_HALF),
                    0.045,
                    0.05,
                    Paint::Lit(plate),
                );
            }
        }
    }
}
