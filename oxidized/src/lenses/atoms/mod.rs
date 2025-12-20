//! Atomic Lenses - primitive type-indexed views
//!
//! These are the fundamental lenses for individual properties.
//! They wrap single ECS components and implement behavior traits.
//!
//! Note: No ZoomLens - zoom is derived from size ratio (display_size / buffer_size).
//! Use HasSize::scale() for zoom operations.

mod size;
mod opacity;
mod color;
mod hardness;
mod rotation;
mod offset;

pub use size::*;
pub use opacity::*;
pub use color::*;
pub use hardness::*;
pub use rotation::*;
pub use offset::*;
