//! Paints the exercise illustration: the figure (`body.rs`), the shadows it casts, the prop it
//! uses (wall, chair or dumbbells) and the mat, scaled to fit a widget rect; and, for the big
//! picture on the workout screen, the room behind it ([`paint_room`]).
//!
//! Everything is vector paths through agg-gui's `DrawCtx`, so it is crisp at any size and on
//! any display. The world-to-screen fit ([`Fit`]) is computed from the whole motion's extent,
//! so the figure does not jump around as it moves.

use agg_gui::draw_ctx::{GradientSpread, GradientStop, RadialGradientPaint};
use agg_gui::{Color, DrawCtx, LineCap, LineJoin, Rect, TransAffine};

use crate::exercises::{Exercise, ExerciseId, Prop};

use super::body::{paint_figure, DUMBBELL_HALF, FRONT_CHEST};
use super::brush::{darker, floor_shadow, lighter, linear};
use super::motions::{View, DIP_CHAIR, SEAT_Y, STEP_CHAIR, WALL_X};
use super::skeleton::{Skeleton, HEAD_RADIUS, LIMB_RADIUS, TORSO_RADIUS, V2};
use super::Motion;

/// Colours of the figure and its props.
#[derive(Clone, Copy, Debug)]
pub struct FigureStyle {
    pub shirt: Color,
    pub skin: Color,
    pub shorts: Color,
    pub sock: Color,
    pub shoes: Color,
    pub sole: Color,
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
        b.include(
            s.neck,
            if motion.view == View::Front {
                FRONT_CHEST
            } else {
                TORSO_RADIUS
            },
        );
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

    /// `p` on screen.
    pub(super) fn at(&self, p: V2) -> V2 {
        let (x, y) = self.pt(p);
        V2::new(x, y)
    }

    fn pt(&self, p: V2) -> (f64, f64) {
        let x = match self.mirror {
            Some(axis) => 2.0 * axis - p.x,
            None => p.x,
        };
        (self.ox + x * self.scale, self.oy + p.y * self.scale)
    }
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
    // The mat, seen slightly from above: a slab with a lit top.
    let (l, r) = (world.min.x - 0.03, world.max.x + 0.03);
    let slab = |ctx: &mut dyn DrawCtx, top: f64, bottom: f64, color: Color| {
        let pts = [(l + 0.05, top), (r - 0.05, top), (r, bottom), (l, bottom)];
        ctx.set_fill_color(color);
        ctx.begin_path();
        for (i, (x, y)) in pts.into_iter().enumerate() {
            let p = fit.at(V2::new(x, y));
            if i == 0 {
                ctx.move_to(p.x, p.y);
            } else {
                ctx.line_to(p.x, p.y);
            }
        }
        ctx.close_path();
        ctx.fill();
    };
    slab(ctx, 0.022, -0.04, style.mat);
    rect_world(ctx, fit, l, -0.055, r, -0.038, 0.004);
    ctx.set_fill_color(darker(style.mat, 0.35));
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
        ctx.set_fill_color(lighter(style.prop, 0.18));
        rect_world(ctx, fit, l + 0.01, SEAT_Y - 0.016, r - 0.01, SEAT_Y, 0.008);
        ctx.fill();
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
    let (world, fit) = scene_fit(rect, ex, motion, mirror, max_scale);
    ctx.set_line_cap(LineCap::Round);
    ctx.set_line_join(LineJoin::Round);

    paint_props(ctx, &fit, ex, &world, style);
    // Shadows: one under the body, fainter the higher it is, and one under each foot and hand
    // near the floor.
    let height = skeleton.hip.y.clamp(0.0, 1.2) as f32;
    let shadow = |k: f32| style.shadow.with_alpha(style.shadow.a * k);
    let floor = |x: f64| V2::new(x, -0.012);
    floor_shadow(
        ctx,
        &fit,
        floor(skeleton.hip.x),
        0.4,
        shadow(1.0 - 0.5 * height),
    );
    let spread = spread_skeleton(skeleton, motion.view);
    for side in [&spread.far, &spread.near] {
        for p in [side.ankle.lerp(side.toe, 0.5), side.hand] {
            let near_floor = (1.0 - p.y / 0.3).clamp(0.0, 1.0) as f32;
            if near_floor > 0.0 {
                floor_shadow(ctx, &fit, floor(p.x), 0.15, shadow(near_floor));
            }
        }
    }
    paint_figure(
        ctx,
        &fit,
        skeleton,
        motion.view,
        style,
        ex.prop == Prop::Dumbbells,
    );
}

/// The extent of `ex`'s scene and how it fits `rect`.
fn scene_fit(
    rect: Rect,
    ex: &Exercise,
    motion: &Motion,
    mirror: bool,
    max_scale: f64,
) -> (WorldBox, Fit) {
    let world = scene_bounds(ex, motion);
    let pad = (rect.width.min(rect.height) * 0.06).clamp(2.0, 24.0);
    let mut fit = Fit::new(&world, rect, pad, max_scale);
    if mirror {
        fit.mirror = Some((world.min.x + world.max.x) / 2.0);
    }
    (world, fit)
}

/// The room behind the big picture, filling `rect` with rounded corners: a wall, the floor the
/// figure stands on, and a pool of `glow` light (the phase's colour) behind the figure. Paint
/// it before [`paint_scene`], with the `scene` rect that is given (it may be part of `rect`).
#[allow(clippy::too_many_arguments)]
pub fn paint_room(
    ctx: &mut dyn DrawCtx,
    rect: Rect,
    scene: Rect,
    radius: f64,
    ex: &Exercise,
    motion: &Motion,
    glow: Color,
    max_scale: f64,
) {
    let (_, fit) = scene_fit(scene, ex, motion, false, max_scale);
    let (x0, y0, x1, y1) = (rect.x, rect.y, rect.x + rect.width, rect.y + rect.height);
    let radius = radius.min(rect.width / 2.0).min(rect.height / 2.0);
    let wall = Color::from_rgb8(0x1d, 0x27, 0x3d);
    ctx.set_fill_linear_gradient(linear(
        (x0, y1),
        (x0, y0),
        &[(0.0, darker(wall, 0.22)), (1.0, lighter(wall, 0.07))],
    ));
    ctx.begin_path();
    ctx.rounded_rect(x0, y0, rect.width, rect.height, radius);
    ctx.fill();

    // The light, kept inside the card.
    let r = rect.width.min(rect.height) * 0.5;
    let (cx, cy) = (x0 + rect.width / 2.0, y0 + rect.height / 2.0);
    ctx.set_fill_radial_gradient(RadialGradientPaint {
        cx,
        cy,
        r,
        fx: cx,
        fy: cy,
        fr: 0.0,
        transform: TransAffine::new(),
        spread: GradientSpread::Pad,
        stops: [(0.0, 0.26), (0.55, 0.1), (1.0, 0.0)]
            .into_iter()
            .map(|(offset, a)| GradientStop {
                offset,
                color: glow.with_alpha(a),
            })
            .collect(),
    });
    ctx.begin_path();
    ctx.circle(cx, cy, r);
    ctx.fill();

    // The floor meets the wall a little above where the figure stands.
    let skirting = (fit.at(V2::new(0.0, 0.1)).y).clamp(y0 + radius, y1 - radius);
    let floor = Color::from_rgb8(0x2a, 0x36, 0x52);
    ctx.set_fill_linear_gradient(linear(
        (x0, skirting),
        (x0, y0),
        &[(0.0, darker(floor, 0.3)), (1.0, floor)],
    ));
    ctx.begin_path();
    ctx.move_to(x0, skirting);
    ctx.line_to(x1, skirting);
    ctx.line_to(x1, y0 + radius);
    ctx.quad_to(x1, y0, x1 - radius, y0);
    ctx.line_to(x0 + radius, y0);
    ctx.quad_to(x0, y0, x0, y0 + radius);
    ctx.close_path();
    ctx.fill();
    ctx.set_fill_color(Color::rgba(1.0, 1.0, 1.0, 0.07));
    ctx.begin_path();
    ctx.rect(x0, skirting, rect.width, 1.5);
    ctx.fill();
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
