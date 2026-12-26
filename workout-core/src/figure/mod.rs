//! The exercise illustrations: an animated 2D figure per exercise.
//!
//! - [`skeleton`] — bone lengths, authored poses (FK angles and IK targets), solving and
//!   blending.
//! - [`motions`] — keyframed motions: sampling, blending, and which motion each exercise uses;
//!   the keyframes are in `classic` (the twelve-exercise circuit) and `extras` (the rest).
//! - [`render`] — painting the scene (mat, prop, shadows, room) into a rect; `body` paints the
//!   athlete, with the shapes in `brush`.
//!
//! The rest of the app only asks for "the skeleton of exercise X at time t" ([`Motion`]) and
//! "paint it here" ([`render::paint_scene`]), so a 3D model can later stand in for the 2D one
//! behind the same calls.

mod body;
mod brush;
mod classic;
mod extras;
pub mod motions;
pub mod render;
pub mod skeleton;

pub use motions::{motion, Motion, View};
pub use render::{paint_room, paint_scene, FigureStyle};
pub use skeleton::Skeleton;
