//! Compositional Lens System - Type-indexed views over ECS data
//!
//! Lenses are `#[derive(QueryData)]` structs that provide semantic views over
//! raw ECS components. They use the Accessor + Algebra system for type-safe
//! property manipulation.

mod molecules;
pub mod drivers;

pub use molecules::*;
