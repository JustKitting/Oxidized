//! Molecule Lenses - composite type-indexed views
//!
//! These lenses compose data access to form semantic views over
//! complex entities like Brush, Canvas, and UI elements.
//!
//! # Pattern
//!
//! The core types (Brush, Canvas) implement Accessor traits directly.
//! The lens items delegate to those implementations via `delegate_lens_accessor!`.
//! This enables type-safe property manipulation with Algebra operations.

mod brush;
mod canvas;
mod interactive;
mod pointer;
mod position;

pub use brush::*;
pub use canvas::*;
pub use interactive::*;
pub use pointer::*;
pub use position::*;
