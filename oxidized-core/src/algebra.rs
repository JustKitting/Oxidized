//! Algebra - Universal Operations on Primitive Types
//!
//! This module provides a mathematical foundation for UI operations. Instead of
//! defining specific actions like `SetOpacity`, `AdjustOpacity`, we define
//! universal algebraic operations that work on any compatible type.
//!
//! # Architecture
//!
//! ```text
//! ┌─────────────────┐     ┌──────────────┐     ┌─────────────────┐
//! │  Primitive Type │────▶│   Algebra    │────▶│   Operations    │
//! │  (f32, bool)    │     │   Trait      │     │  Set, Add, Mul  │
//! └─────────────────┘     └──────────────┘     └─────────────────┘
//! ```
//!
//! # Benefits
//!
//! - **Algebraic Completeness**: Define a type once, get all standard operations
//! - **Zero Code Duplication**: `Add<f32>` is implemented once, works everywhere
//! - **TOML-friendly**: Operations can be expressed as `{ op: "Add", value: 0.1 }`
//! - **Composable**: Same operation works on any property returning that type
//!
//! # Example
//!
//! ```rust
//! use oxidized_core::algebra::{Algebra, Set, Add, Mul};
//!
//! // f32 automatically supports Set, Add, Mul
//! let mut value: f32 = 10.0;
//!
//! // Set to absolute value
//! value.apply(Set(5.0));
//! assert_eq!(value, 5.0);
//!
//! // Add delta
//! value.apply(Add(2.5));
//! assert_eq!(value, 7.5);
//!
//! // Multiply by factor
//! value.apply(Mul(2.0));
//! assert_eq!(value, 15.0);
//! ```

#[cfg(feature = "reflect")]
use bevy_reflect::Reflect;

// =============================================================================
// Core Algebra Trait
// =============================================================================

/// Defines how an algebraic operation can be applied to a type.
///
/// This is the fundamental trait that links data types to their valid operations.
/// Any type `T` that implements `Algebra<Op>` can have operation `Op` applied to it.
pub trait Algebra<Op> {
    /// Apply the operation to this value, mutating it in place.
    fn apply(&mut self, op: Op);
}

// =============================================================================
// Universal Operations (The Verbs)
// =============================================================================

/// Set a value to an absolute value.
///
/// Replaces the current value entirely with the new one.
///
/// # Example
/// ```rust
/// use oxidized_core::algebra::{Algebra, Set};
/// let mut x: f32 = 10.0;
/// x.apply(Set(5.0));
/// assert_eq!(x, 5.0);
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "reflect", derive(Reflect))]
pub struct Set<T>(pub T);

/// Add a delta to a value.
///
/// For numeric types, this is addition.
/// For other types, this could be concatenation or similar.
///
/// # Example
/// ```rust
/// use oxidized_core::algebra::{Algebra, Add};
/// let mut x: f32 = 10.0;
/// x.apply(Add(5.0));
/// assert_eq!(x, 15.0);
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "reflect", derive(Reflect))]
pub struct Add<T>(pub T);

/// Multiply a value by a factor.
///
/// For numeric types, this is multiplication.
/// Useful for scaling operations.
///
/// # Example
/// ```rust
/// use oxidized_core::algebra::{Algebra, Mul};
/// let mut x: f32 = 10.0;
/// x.apply(Mul(2.0));
/// assert_eq!(x, 20.0);
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "reflect", derive(Reflect))]
pub struct Mul<T>(pub T);

/// Toggle a boolean value.
///
/// Flips `true` to `false` and vice versa.
///
/// # Example
/// ```rust
/// use oxidized_core::algebra::{Algebra, Toggle};
/// let mut visible = true;
/// visible.apply(Toggle);
/// assert_eq!(visible, false);
/// ```
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[cfg_attr(feature = "reflect", derive(Reflect))]
pub struct Toggle;

/// Clamp a value within bounds.
///
/// Ensures the value stays within [min, max].
///
/// # Example
/// ```rust
/// use oxidized_core::algebra::{Algebra, Clamp};
/// let mut x: f32 = 150.0;
/// x.apply(Clamp { min: 0.0, max: 100.0 });
/// assert_eq!(x, 100.0);
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "reflect", derive(Reflect))]
pub struct Clamp<T> {
    pub min: T,
    pub max: T,
}

/// Linear interpolation towards a target value.
///
/// Moves the current value towards `target` by `t` percent (0.0 to 1.0).
///
/// # Example
/// ```rust
/// use oxidized_core::algebra::{Algebra, Lerp};
/// let mut x: f32 = 0.0;
/// x.apply(Lerp { target: 100.0, t: 0.5 });
/// assert_eq!(x, 50.0);
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "reflect", derive(Reflect))]
pub struct Lerp<T> {
    pub target: T,
    pub t: f32,
}

// =============================================================================
// Algebra Implementations for f32
// =============================================================================

impl Algebra<Set<f32>> for f32 {
    fn apply(&mut self, op: Set<f32>) {
        *self = op.0;
    }
}

impl Algebra<Add<f32>> for f32 {
    fn apply(&mut self, op: Add<f32>) {
        *self += op.0;
    }
}

impl Algebra<Mul<f32>> for f32 {
    fn apply(&mut self, op: Mul<f32>) {
        *self *= op.0;
    }
}

impl Algebra<Clamp<f32>> for f32 {
    fn apply(&mut self, op: Clamp<f32>) {
        *self = self.clamp(op.min, op.max);
    }
}

impl Algebra<Lerp<f32>> for f32 {
    fn apply(&mut self, op: Lerp<f32>) {
        *self = *self + (op.target - *self) * op.t;
    }
}

// =============================================================================
// Algebra Implementations for f64
// =============================================================================

impl Algebra<Set<f64>> for f64 {
    fn apply(&mut self, op: Set<f64>) {
        *self = op.0;
    }
}

impl Algebra<Add<f64>> for f64 {
    fn apply(&mut self, op: Add<f64>) {
        *self += op.0;
    }
}

impl Algebra<Mul<f64>> for f64 {
    fn apply(&mut self, op: Mul<f64>) {
        *self *= op.0;
    }
}

impl Algebra<Clamp<f64>> for f64 {
    fn apply(&mut self, op: Clamp<f64>) {
        *self = self.clamp(op.min, op.max);
    }
}

impl Algebra<Lerp<f64>> for f64 {
    fn apply(&mut self, op: Lerp<f64>) {
        *self = *self + (op.target - *self) * op.t as f64;
    }
}

// =============================================================================
// Algebra Implementations for bool
// =============================================================================

impl Algebra<Set<bool>> for bool {
    fn apply(&mut self, op: Set<bool>) {
        *self = op.0;
    }
}

impl Algebra<Toggle> for bool {
    fn apply(&mut self, _: Toggle) {
        *self = !*self;
    }
}

// =============================================================================
// Algebra Implementations for u8 (useful for color channels)
// =============================================================================

impl Algebra<Set<u8>> for u8 {
    fn apply(&mut self, op: Set<u8>) {
        *self = op.0;
    }
}

impl Algebra<Add<i16>> for u8 {
    /// Add with saturation (clamped to 0-255)
    fn apply(&mut self, op: Add<i16>) {
        *self = (*self as i16 + op.0).clamp(0, 255) as u8;
    }
}

impl Algebra<Mul<f32>> for u8 {
    /// Multiply with saturation (clamped to 0-255)
    fn apply(&mut self, op: Mul<f32>) {
        *self = ((*self as f32 * op.0).round() as i32).clamp(0, 255) as u8;
    }
}

// =============================================================================
// Algebra Implementations for i32
// =============================================================================

impl Algebra<Set<i32>> for i32 {
    fn apply(&mut self, op: Set<i32>) {
        *self = op.0;
    }
}

impl Algebra<Add<i32>> for i32 {
    fn apply(&mut self, op: Add<i32>) {
        *self += op.0;
    }
}

impl Algebra<Mul<i32>> for i32 {
    fn apply(&mut self, op: Mul<i32>) {
        *self *= op.0;
    }
}

// =============================================================================
// Algebra Implementations for usize (useful for indices)
// =============================================================================

impl Algebra<Set<usize>> for usize {
    fn apply(&mut self, op: Set<usize>) {
        *self = op.0;
    }
}

impl Algebra<Add<isize>> for usize {
    /// Add with saturation (clamped to 0)
    fn apply(&mut self, op: Add<isize>) {
        *self = (*self as isize + op.0).max(0) as usize;
    }
}

// =============================================================================
// Composite Operations
// =============================================================================

/// A sequence of operations to apply in order.
///
/// Useful for complex transformations.
#[derive(Clone, Debug)]
pub struct Chain<T>(pub Vec<T>);

/// Add then clamp (common pattern for bounded values like opacity)
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "reflect", derive(Reflect))]
pub struct AddClamped<T> {
    pub delta: T,
    pub min: T,
    pub max: T,
}

impl Algebra<AddClamped<f32>> for f32 {
    fn apply(&mut self, op: AddClamped<f32>) {
        *self = (*self + op.delta).clamp(op.min, op.max);
    }
}

impl Algebra<AddClamped<f64>> for f64 {
    fn apply(&mut self, op: AddClamped<f64>) {
        *self = (*self + op.delta).clamp(op.min, op.max);
    }
}

/// Multiply then clamp (common for scaling bounded values)
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "reflect", derive(Reflect))]
pub struct MulClamped<T> {
    pub factor: T,
    pub min: T,
    pub max: T,
}

impl Algebra<MulClamped<f32>> for f32 {
    fn apply(&mut self, op: MulClamped<f32>) {
        *self = (*self * op.factor).clamp(op.min, op.max);
    }
}

impl Algebra<MulClamped<f64>> for f64 {
    fn apply(&mut self, op: MulClamped<f64>) {
        *self = (*self * op.factor).clamp(op.min, op.max);
    }
}

// =============================================================================
// Type-Erased Operation Enum (for TOML serialization)
// =============================================================================

/// A dynamically-typed algebraic operation.
///
/// This enum allows operations to be serialized/deserialized from TOML
/// without knowing the concrete type at compile time.
#[derive(Clone, Debug)]
#[cfg_attr(feature = "reflect", derive(Reflect))]
pub enum DynOp {
    /// Set to f64 value
    SetF64(f64),
    /// Set to f32 value
    SetF32(f32),
    /// Set to bool value
    SetBool(bool),
    /// Add f64 delta
    AddF64(f64),
    /// Add f32 delta
    AddF32(f32),
    /// Multiply by f64 factor
    MulF64(f64),
    /// Multiply by f32 factor
    MulF32(f32),
    /// Toggle boolean
    Toggle,
}

impl DynOp {
    /// Apply this operation to an f32 if possible
    pub fn apply_f32(&self, target: &mut f32) {
        match self {
            DynOp::SetF32(v) => target.apply(Set(*v)),
            DynOp::SetF64(v) => target.apply(Set(*v as f32)),
            DynOp::AddF32(v) => target.apply(Add(*v)),
            DynOp::AddF64(v) => target.apply(Add(*v as f32)),
            DynOp::MulF32(v) => target.apply(Mul(*v)),
            DynOp::MulF64(v) => target.apply(Mul(*v as f32)),
            _ => {}
        }
    }

    /// Apply this operation to an f64 if possible
    pub fn apply_f64(&self, target: &mut f64) {
        match self {
            DynOp::SetF64(v) => target.apply(Set(*v)),
            DynOp::SetF32(v) => target.apply(Set(*v as f64)),
            DynOp::AddF64(v) => target.apply(Add(*v)),
            DynOp::AddF32(v) => target.apply(Add(*v as f64)),
            DynOp::MulF64(v) => target.apply(Mul(*v)),
            DynOp::MulF32(v) => target.apply(Mul(*v as f64)),
            _ => {}
        }
    }

    /// Apply this operation to a bool if possible
    pub fn apply_bool(&self, target: &mut bool) {
        match self {
            DynOp::SetBool(v) => target.apply(Set(*v)),
            DynOp::Toggle => target.apply(Toggle),
            _ => {}
        }
    }
}

// =============================================================================
// Tests
// =============================================================================

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_f32_algebra() {
        let mut x: f32 = 10.0;

        x.apply(Set(5.0));
        assert_eq!(x, 5.0);

        x.apply(Add(2.5));
        assert_eq!(x, 7.5);

        x.apply(Mul(2.0));
        assert_eq!(x, 15.0);

        x.apply(Clamp { min: 0.0, max: 10.0 });
        assert_eq!(x, 10.0);
    }

    #[test]
    fn test_f64_algebra() {
        let mut x: f64 = 0.5;

        x.apply(Set(0.8));
        assert_eq!(x, 0.8);

        x.apply(Add(-0.1));
        assert!((x - 0.7).abs() < 0.0001);

        x.apply(Mul(2.0));
        assert!((x - 1.4).abs() < 0.0001);
    }

    #[test]
    fn test_bool_algebra() {
        let mut visible = true;

        visible.apply(Toggle);
        assert_eq!(visible, false);

        visible.apply(Toggle);
        assert_eq!(visible, true);

        visible.apply(Set(false));
        assert_eq!(visible, false);
    }

    #[test]
    fn test_u8_algebra() {
        let mut channel: u8 = 100;

        channel.apply(Set(200_u8));
        assert_eq!(channel, 200);

        // Test saturation on add
        channel.apply(Add(100_i16));
        assert_eq!(channel, 255); // Saturated

        channel.apply(Add(-300_i16));
        assert_eq!(channel, 0); // Saturated at 0

        // Test saturation on multiply
        channel = 100;
        channel.apply(Mul(3.0_f32));
        assert_eq!(channel, 255); // Saturated
    }

    #[test]
    fn test_lerp() {
        let mut x: f32 = 0.0;

        x.apply(Lerp { target: 100.0, t: 0.5 });
        assert_eq!(x, 50.0);

        x.apply(Lerp { target: 100.0, t: 0.5 });
        assert_eq!(x, 75.0);
    }

    #[test]
    fn test_add_clamped() {
        let mut opacity: f64 = 0.9;

        opacity.apply(AddClamped { delta: 0.2, min: 0.0, max: 1.0 });
        assert_eq!(opacity, 1.0); // Clamped

        opacity.apply(AddClamped { delta: -1.5, min: 0.0, max: 1.0 });
        assert_eq!(opacity, 0.0); // Clamped
    }

    #[test]
    fn test_dyn_op() {
        let mut f = 10.0_f32;
        DynOp::AddF32(5.0).apply_f32(&mut f);
        assert_eq!(f, 15.0);

        let mut b = false;
        DynOp::Toggle.apply_bool(&mut b);
        assert_eq!(b, true);
    }
}
