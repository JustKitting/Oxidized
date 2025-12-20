//! UI Primitives - the fundamental building blocks for composition
//!
//! These primitives compose into all higher-level elements.
//! For position/rotation/scale / layout we have to create an adjoin.

#[macro_use]
mod bounded;
mod adjustment;
mod angle;
mod channel;
mod color;
mod depth;
pub mod gradient;
mod hardness;
mod offset;
mod opacity;
mod path;
pub mod position;
mod quantity;
mod shape;
mod size;
mod tracked;
pub use bounded::{bounded_f64, bounded_i32, bounded_u32};
pub use adjustment::AdjustmentFactor;
pub use angle::Angle;
pub use channel::{Channel, Pixel};
pub use color::Color;
pub use depth::Depth;
pub use gradient::{Gradient, GradientDirection, ColorStop, hsv_to_rgb, rgb_to_hsv};
pub use hardness::Hardness;
pub use offset::Offset;
pub use opacity::Opacity;
pub use path::{Path, PathCommand, PathSegment};
pub use position::{PositionConstraint, ConstraintVal, PositionAnchor};
pub use quantity::Quantity;
pub use shape::Shape;
pub use size::Size;
pub use tracked::Tracked;
