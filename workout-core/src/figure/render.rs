//! Paints the exercise illustration: the figure (a rounded "mannequin" in shirt, shorts and
//! shoes), its shadow, and the prop it uses (wall, chair, dumbbells or mat), scaled to fit a
//! widget rect.
//!
//! Everything is vector paths through agg-gui's `DrawCtx`, so it is crisp at any size and on
//! any display. The world-to-screen fit ([`Fit`]) is computed from the whole motion's extent,
//! so the figure does not jump around as it moves. Far-side limbs are drawn darker and first,
//! near-side limbs last, which gives depth without a 3D renderer.

use agg_gui::{Color, DrawCtx, LineCap, LineJoin, Rect};

use crate::exercises::{Exercise, ExerciseId, Prop};

use super::motions::{View, DIP_CHAIR, SEAT_Y, STEP_CHAIR, WALL_X};
use super::skeleton::{Side, Skeleton, HEAD_RADIUS, LIMB_RADIUS, TORSO_RADIUS, V2};
use super::Motion;

/// Colours of the figure and its props.
#[derive(Clone, Copy, Debug)]
pub struct FigureStyle {
    pub shirt: Color,
    pub skin: Color,
    pub shorts: Color,
    pub shoes: Color,
    pub hair: Color,
    pub prop: Color,
    pub prop_edge: Color,
    pub mat: Color,
    pub shadow: Color,
}

/// World-space extent.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WorldBox {
    pub min: V2,
    pub max: V2,
}

impl WorldBox {
    fn empty() -> Self {
        Self {
            min: V2::new(f64::INFINITY, f64::INFINITY),
            max: V2::new(f64::NEG_INFINITY, f64::NEG_INFINITY),
        }
    }
    fn include(&mut self, p: V2, r: f64) {
        self.min.x = self.min.x.min(p.x - r);
        self.min.y = self.min.y.min(p.y - r);
        self.max.x = self.max.x.max(p.x + r);
        self.max.y = self.max.y.max(p.y + r);
    }
    pub fn width(&self) -> f64 {
        self.max.x - self.min.x
    }
    pub fn height(&self) -> f64 {
        self.max.y - self.min.y
    }
}

/// The chair an exercise uses: seat left and right edge, and whether its back is on the left.
fn chair_for(id: ExerciseId) -> Option<((f64, f64), bool)> {
    match id {
        ExerciseId::StepUps => Some((STEP_CHAIR, false)),
        ExerciseId::TricepsDips => Some((DIP_CHAIR, true)),
        _ => None,
    }
}

const CHAIR_BACK: f64 = 0.44;
/// Half the length of a dumbbell's handle and plates.
const DUMBBELL_HALF: f64 = 0.11;
/// Seen from the front, how far each shoulder sits from the torso's centre line.
const FRONT_SHOULDER: f64 = 0.105;
/// Seen from the front, how far each hip joint sits from the centre line.
const FRONT_HIP: f64 = 0.055;

/// How far the near side's arm and leg move out from the centre line on screen (the far side
/// moves the opposite way). The skeleton roots every limb on the centre line, which is right
/// side on; from the front an upright figure's arms hang beside the torso, not through it, so
/// they move out to the shoulders and the legs to the hips. A figure lying down in the front
/// view (the side plank) has its limbs stacked toward the camera, so it stays as it is.
pub fn front_spread(s: &Skeleton, view: View) -> (V2, V2) {
    if view != View::Front {
        return (V2::default(), V2::default());
    }
    let up = s.neck.minus(s.hip);
    let len = up.len().max(1e-9);
    let tilt = (up.angle() - 90.0).abs();
    if tilt > 30.0 {
        return (V2::default(), V2::default());
    }
    // Perpendicular to the torso, toward the near side (+x when upright).
    let out = V2::new(up.y / len, -up.x / len);
    (out.scale(FRONT_SHOULDER), out.scale(FRONT_HIP))
}

/// `s` with each side's arm and leg moved out by [`front_spread`].
pub fn spread_skeleton(s: &Skeleton, view: View) -> Skeleton {
    let (arm, leg) = front_spread(s, view);
    let mut out = *s;
    for (side, sign) in [(&mut out.near, 1.0), (&mut out.far, -1.0)] {
        let (a, l) = (arm.scale(sign), leg.scale(sign));
        side.elbow = side.elbow.plus(a);
        side.hand = side.hand.plus(a);
        side.knee = side.knee.plus(l);
        side.ankle = side.ankle.plus(l);
        side.toe = side.toe.plus(l);
    }
    out
}
const WALL_TOP: f64 = 1.75;

/// Everything the illustration of `ex` ever covers: the figure through its whole motion, the
/// head's full radius, the prop and a strip of floor.
pub fn scene_bounds(ex: &Exercise, motion: &Motion) -> WorldBox {
    let mut b = WorldBox::empty();
    let hand_reach = if ex.prop == Prop::Dumbbells {
        DUMBBELL_HALF + 0.05
    } else {
        LIMB_RADIUS
    };
    for s in motion.samples(32) {
        let s = spread_skeleton(&s, motion.view);
        for p in s.points() {
            b.include(p, LIMB_RADIUS);
        }
        b.include(s.near.hand, hand_reach);
        b.include(s.far.hand, hand_reach);
        b.include(s.head, HEAD_RADIUS + 0.01);
        b.include(s.hip, TORSO_RADIUS);
        b.include(s.neck, TORSO_RADIUS);
    }
    if let Some(((l, r), _)) = chair_for(ex.id) {
        b.include(V2::new(l, 0.0), 0.0);
        b.include(V2::new(r, SEAT_Y + CHAIR_BACK), 0.0);
    }
    if ex.prop == Prop::Wall {
        b.include(V2::new(WALL_X - 0.12, WALL_TOP.min(b.max.y)), 0.0);
    }
    b.include(V2::new(b.min.x, -0.04), 0.0);
    b
}

/// Uniform world-to-local mapping that fits a [`WorldBox`] in a rect.
#[derive(Clone, Copy, Debug)]
pub struct Fit {
    pub scale: f64,
    pub ox: f64,
    pub oy: f64,
    /// Reflect left-right about the box centre (side switches).
    pub mirror: Option<f64>,
}

impl Fit {
    /// Fit `world` inside `rect` less `pad` on each side, centred horizontally, standing on the
    /// bottom of the padded area. `max_scale` caps how big the figure gets (pixels per metre).
    pub fn new(world: &WorldBox, rect: Rect, pad: f64, max_scale: f64) -> Self {
        let w = (rect.width - 2.0 * pad).max(1.0);
        let h = (rect.height - 2.0 * pad).max(1.0);
        let scale = (w / world.width().max(0.1))
            .min(h / world.height().max(0.1))
            .min(max_scale);
        let cx = (world.min.x + world.max.x) / 2.0;
        let used_h = world.height() * scale;
        let ox = rect.x + rect.width / 2.0 - cx * scale;
        let oy = rect.y + pad + (h - used_h) / 2.0 - world.min.y * scale;
        Self {
            scale,
            ox,
            oy,
            mirror: None,
        }
    }

    fn pt(&self, p: V2) -> (f64, f64) {
        let x = match self.mirror {
            Some(axis) => 2.0 * axis - p.x,
            None => p.x,
        };
        (self.ox + x * self.scale, self.oy + p.y * self.scale)
    }
}

fn shade(c: Color, amount: f32) -> Color {
    c.lerp(Color::black(), amount).with_alpha(c.a)
}

fn bone(ctx: &mut dyn DrawCtx, fit: &Fit, a: V2, b: V2, radius: f64, color: Color) {
    let (x1, y1) = fit.pt(a);
    let (x2, y2) = fit.pt(b);
    ctx.set_stroke_color(color);
    ctx.set_line_width(2.0 * radius * fit.scale);
    ctx.begin_path();
    ctx.move_to(x1, y1);
    ctx.line_to(x2, y2);
    ctx.stroke();
}

fn dot(ctx: &mut dyn DrawCtx, fit: &Fit, c: V2, radius: f64, color: Color) {
    let (x, y) = fit.pt(c);
    ctx.set_fill_color(color);
    ctx.begin_path();
    ctx.circle(x, y, radius * fit.scale);
    ctx.fill();
}

fn rect_world(ctx: &mut dyn DrawCtx, fit: &Fit, x0: f64, y0: f64, x1: f64, y1: f64, r: f64) {
    let (ax, ay) = fit.pt(V2::new(x0, y0));
    let (bx, by) = fit.pt(V2::new(x1, y1));
    let (lx, rx) = (ax.min(bx), ax.max(bx));
    let (ly, ty) = (ay.min(by), ay.max(by));
    ctx.begin_path();
    ctx.rounded_rect(lx, ly, rx - lx, ty - ly, r * fit.scale);
}

fn paint_props(
    ctx: &mut dyn DrawCtx,
    fit: &Fit,
    ex: &Exercise,
    world: &WorldBox,
    style: &FigureStyle,
) {
    // Floor: a mat for floor work, a thin line otherwise.
    ctx.set_fill_color(style.mat);
    rect_world(
        ctx,
        fit,
        world.min.x + 0.02,
        -0.035,
        world.max.x - 0.02,
        0.0,
        0.015,
    );
    ctx.fill();
    if ex.prop == Prop::Wall {
        ctx.set_fill_color(style.prop);
        rect_world(ctx, fit, world.min.x, 0.0, WALL_X, world.max.y, 0.0);
        ctx.fill();
        ctx.set_fill_color(style.prop_edge);
        rect_world(ctx, fit, WALL_X - 0.02, 0.0, WALL_X, world.max.y, 0.0);
        ctx.fill();
    }
    if let Some(((l, r), back_left)) = chair_for(ex.id) {
        let leg = 0.035;
        ctx.set_fill_color(style.prop_edge);
        for x in [l + 0.03, r - 0.03 - leg] {
            rect_world(ctx, fit, x, 0.0, x + leg, SEAT_Y - 0.04, 0.008);
            ctx.fill();
        }
        let post_x = if back_left { l + 0.01 } else { r - 0.01 - leg };
        rect_world(
            ctx,
            fit,
            post_x,
            SEAT_Y,
            post_x + leg,
            SEAT_Y + CHAIR_BACK,
            0.01,
        );
        ctx.fill();
        ctx.set_fill_color(style.prop);
        let (bx0, bx1) = if back_left {
            (l - 0.005, l + 0.06)
        } else {
            (r - 0.06, r + 0.005)
        };
        rect_world(ctx, fit, bx0, SEAT_Y + 0.2, bx1, SEAT_Y + CHAIR_BACK, 0.02);
        ctx.fill();
        rect_world(ctx, fit, l, SEAT_Y - 0.05, r, SEAT_Y, 0.02);
        ctx.fill();
    }
}

/// A dumbbell in the hand at the end of `side`'s arm. Side on, it is seen end-on (a plate);
/// from the front, it lies across the forearm.
fn paint_dumbbell(
    ctx: &mut dyn DrawCtx,
    fit: &Fit,
    side: &Side,
    view: View,
    plate: Color,
    bar: Color,
) {
    match view {
        View::Side => {
            dot(ctx, fit, side.hand, 0.085, plate);
            dot(ctx, fit, side.hand, 0.032, bar);
        }
        View::Front => {
            let along = side.hand.minus(side.elbow);
            let len = along.len().max(1e-9);
            let across = V2::new(-along.y / len, along.x / len);
            let end = |k: f64| side.hand.plus(across.scale(k));
            bone(
                ctx,
                fit,
                end(-DUMBBELL_HALF),
                end(DUMBBELL_HALF),
                0.018,
                bar,
            );
            for k in [-1.0, 1.0] {
                bone(ctx, fit, end(k * 0.07), end(k * DUMBBELL_HALF), 0.05, plate);
            }
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn paint_limbs(
    ctx: &mut dyn DrawCtx,
    fit: &Fit,
    s: &Skeleton,
    near: bool,
    view: View,
    style: &FigureStyle,
    dumbbells: bool,
) {
    // From the front, limbs hang from the shoulders and hips beside the torso.
    let (arm, leg) = front_spread(s, view);
    let sign = if near { 1.0 } else { -1.0 };
    let shoulder = s.shoulder.plus(arm.scale(sign));
    let hip = s.hip.plus(leg.scale(sign));
    let spread = spread_skeleton(s, view);
    let side = if near { &spread.near } else { &spread.far };
    let dim = if near || view == View::Front {
        0.0
    } else {
        0.28
    };
    let shorts = shade(style.shorts, dim);
    let skin = shade(style.skin, dim);
    let shirt = shade(style.shirt, dim);
    let shoes = shade(style.shoes, dim);
    let foot_len = if view == View::Front { 0.55 } else { 1.0 };
    let r = LIMB_RADIUS;
    // Leg.
    bone(ctx, fit, hip, side.knee, r * 1.25, shorts);
    bone(ctx, fit, side.knee, side.ankle, r, skin);
    let toe = side.ankle.lerp(side.toe, foot_len);
    bone(ctx, fit, side.ankle, toe, r * 0.95, shoes);
    // Arm.
    bone(ctx, fit, shoulder, side.elbow, r * 1.05, shirt);
    bone(ctx, fit, side.elbow, side.hand, r * 0.85, skin);
    if dumbbells {
        let plate = shade(Color::from_rgb8(0xa3, 0xad, 0xbd), dim);
        let bar = shade(Color::from_rgb8(0x5d, 0x67, 0x79), dim);
        paint_dumbbell(ctx, fit, side, view, plate, bar);
    }
    dot(ctx, fit, side.hand, r * 1.05, skin);
}

fn paint_head(ctx: &mut dyn DrawCtx, fit: &Fit, s: &Skeleton, view: View, style: &FigureStyle) {
    let up = V2::dir(s.head_angle);
    // Facing +x with the head upright, "forward" is +x. (A mirrored fit reflects it with
    // everything else.)
    let forward = V2::new(up.y, -up.x);
    bone(ctx, fit, s.neck, s.head, 0.04, style.skin);
    match view {
        View::Side => {
            dot(
                ctx,
                fit,
                s.head.plus(up.scale(0.02)).minus(forward.scale(0.025)),
                HEAD_RADIUS,
                style.hair,
            );
            dot(
                ctx,
                fit,
                s.head.plus(forward.scale(0.014)).minus(up.scale(0.012)),
                HEAD_RADIUS * 0.9,
                style.skin,
            );
        }
        View::Front => {
            dot(
                ctx,
                fit,
                s.head.plus(up.scale(0.022)),
                HEAD_RADIUS,
                style.hair,
            );
            dot(
                ctx,
                fit,
                s.head.minus(up.scale(0.012)),
                HEAD_RADIUS * 0.9,
                style.skin,
            );
        }
    }
}

/// Paint `ex`'s scene with the figure at `skeleton`, fitted to `rect` (local coordinates).
/// `mirror` reflects the scene (the second side of a one-sided exercise).
#[allow(clippy::too_many_arguments)]
pub fn paint_scene(
    ctx: &mut dyn DrawCtx,
    rect: Rect,
    ex: &Exercise,
    motion: &Motion,
    skeleton: &Skeleton,
    style: &FigureStyle,
    mirror: bool,
    max_scale: f64,
) {
    let world = scene_bounds(ex, motion);
    let pad = (rect.width.min(rect.height) * 0.06).clamp(2.0, 24.0);
    let mut fit = Fit::new(&world, rect, pad, max_scale);
    if mirror {
        fit.mirror = Some((world.min.x + world.max.x) / 2.0);
    }
    ctx.set_line_cap(LineCap::Round);
    ctx.set_line_join(LineJoin::Round);

    paint_props(ctx, &fit, ex, &world, style);

    // Contact shadow under the body.
    let (sx, sy) = fit.pt(V2::new(skeleton.hip.x, 0.0));
    ctx.set_fill_color(style.shadow);
    ctx.begin_path();
    ctx.ellipse(
        sx,
        sy,
        0.42 * fit.scale,
        0.035 * fit.scale,
        0.0,
        0.0,
        std::f64::consts::TAU,
        true,
    );
    ctx.fill();

    let dumbbells = ex.prop == Prop::Dumbbells;
    paint_limbs(ctx, &fit, skeleton, false, motion.view, style, dumbbells);
    // Shorts at the pelvis, then the shirt up to the neck.
    let up = skeleton.neck.minus(skeleton.hip);
    let waist = skeleton.hip.plus(up.scale(0.22));
    bone(ctx, &fit, skeleton.hip, waist, TORSO_RADIUS, style.shorts);
    bone(ctx, &fit, waist, skeleton.neck, TORSO_RADIUS, style.shirt);
    paint_head(ctx, &fit, skeleton, motion.view, style);
    paint_limbs(ctx, &fit, skeleton, true, motion.view, style, dumbbells);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::exercises::LIBRARY;
    use crate::figure::motion;

    #[test]
    fn front_view_arms_hang_beside_the_torso_not_through_it() {
        // Every upright front-view frame: each elbow and hand sits outside the torso's edge,
        // on its own side. (Rooted on the centre line, hanging arms were once drawn over the
        // body.)
        for ex in &LIBRARY {
            let m = motion(ex.id);
            if m.view != View::Front {
                continue;
            }
            for (i, s) in m.samples(48).iter().enumerate() {
                if (s.neck.minus(s.hip).angle() - 90.0).abs() > 30.0 {
                    continue;
                }
                let spread = spread_skeleton(s, m.view);
                let mid = s.shoulder.x;
                for (p, what) in [(spread.near.elbow, "elbow"), (spread.near.hand, "hand")] {
                    assert!(
                        p.x - mid >= TORSO_RADIUS,
                        "{}: right {what} inside the body at sample {i}",
                        ex.name
                    );
                }
                for (p, what) in [(spread.far.elbow, "elbow"), (spread.far.hand, "hand")] {
                    assert!(
                        mid - p.x >= TORSO_RADIUS,
                        "{}: left {what} inside the body at sample {i}",
                        ex.name
                    );
                }
            }
        }
    }

    #[test]
    fn side_view_and_lying_figures_are_not_spread() {
        let s = motion(crate::exercises::ExerciseId::Squats).hero_skeleton();
        assert_eq!(spread_skeleton(&s, View::Side), s);
        let lying = motion(crate::exercises::ExerciseId::SidePlank).hero_skeleton();
        assert_eq!(spread_skeleton(&lying, View::Front), lying);
    }
}
