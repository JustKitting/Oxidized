//! Generic Driver Systems - systems that operate on Accessor traits
//!
//! These systems demonstrate the "Compositional Lens" pattern:
//! - Query for a lens type (QueryData)
//! - Use Accessor<Prop> bounds for type-safe property access
//! - Apply Algebra operations (Set, Add, Mul) to manipulate values
//!
//! Note: Zoom operations use scale_by with Width/Height Accessors.

mod interaction;
pub mod pointer;
mod position;

// Re-export driver systems
pub use interaction::*;
pub use position::{resolve_positions, resolve_new_positions, WindowSize};
