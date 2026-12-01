//! The exercise illustrations: an animated 2D figure per exercise.
//!
//! - [`skeleton`] — bone lengths, authored poses (FK angles and IK targets), solving and
//!   blending.
//! - [`motions`] — keyframes for each of the twelve exercises.
//! - [`render`] — painting the figure and its prop into a rect.
//!
//! The rest of the app only asks for "the skeleton of exercise X at time t" ([`Motion`]) and
//! "paint it here" ([`render::paint_scene`]), so a 3D model can later stand in for the 2D one
//! behind the same calls.

pub mod motions;
pub mod render;
pub mod skeleton;

pub use motions::{motion, Motion, View};
pub use render::{paint_scene, FigureStyle};
pub use skeleton::Skeleton;
