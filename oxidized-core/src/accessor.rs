//! Accessor - Type-Level Property Access for Lenses
//!
//! This module provides a way to create typed "pointers" to specific fields
//! within a lens. Combined with the Algebra system, this enables automatic
//! derivation of all valid operations for any property.
//!
//! # Architecture
//!
//! ```text
//! ┌─────────────────┐     ┌──────────────┐     ┌─────────────────┐
//! │  Property Tag   │────▶│   Accessor   │────▶│  Actual Field   │
//! │  (OpacityProp)  │     │  get/set/map │     │  lens.opacity   │
//! └─────────────────┘     └──────────────┘     └─────────────────┘
//! ```
//!
//! # Benefits
//!
//! - **Type-Level Uniqueness**: Each property has a unique tag type
//! - **Automatic Operations**: Combine with Algebra to get Set/Add/Mul for free
//! - **Computed Properties**: Accessors can do transformations (e.g., HSL from RGB)
//! - **TOML Integration**: `{ field: "Opacity", op: "Add", value: 0.1 }`
//!
//! # Example
//!
//! ```ignore
//! // Define a property tag
//! struct OpacityProp;
//!
//! // Implement the accessor for a specific lens
//! impl Accessor<OpacityProp, BrushLens, f64> for BrushLens {
//!     fn get(lens: &Self) -> f64 { lens.opacity() }
//!     fn set(lens: &mut Self, v: f64) { lens.set_opacity(v); }
//! }
//!
//! // Now Add<f64>, Mul<f64>, Set<f64> all work automatically on BrushLens::Opacity!
//! ```

use crate::algebra::Algebra;

// =============================================================================
// Core Accessor Trait
// =============================================================================

/// A type-level accessor that connects a property tag to a lens field.
///
/// # Type Parameters
///
/// - `P`: The property tag (e.g., `struct OpacityProp`)
/// - `L`: The lens type this accessor works with
/// - `V`: The value type being accessed
///
/// # Why PhantomData isn't needed
///
/// The property tag `P` only exists at the type level - we never instantiate it.
/// Rust's type system uses it to distinguish different accessors for the same
/// lens/value combination.
pub trait Accessor<P, L, V>: Sized {
    /// Get the current value of this property from the lens.
    fn get(lens: &L) -> V;

    /// Set the value of this property on the lens.
    fn set(lens: &mut L, value: V);

    /// Apply an algebraic operation to this property.
    ///
    /// This is the "magic" method - it combines get/set with Algebra
    /// to automatically support any operation the value type supports.
    fn map<Op>(lens: &mut L, op: Op)
    where
        V: Algebra<Op> + Copy,
    {
        let mut val = Self::get(lens);
        val.apply(op);
        Self::set(lens, val);
    }

    /// Apply an operation with clamping after.
    fn map_clamped<Op>(lens: &mut L, op: Op, min: V, max: V)
    where
        V: Algebra<Op> + Copy + PartialOrd,
    {
        let mut val = Self::get(lens);
        val.apply(op);
        // Manual clamp to avoid trait bounds issues
        if val < min {
            val = min;
        } else if val > max {
            val = max;
        }
        Self::set(lens, val);
    }
}

/// Extension trait for accessors that support getting without Copy.
///
/// Useful for types like String that can't be cheaply copied.
pub trait AccessorRef<P, L, V>: Sized {
    /// Get a reference to the property value.
    fn get_ref(lens: &L) -> &V;

    /// Get a mutable reference to the property value.
    fn get_mut(lens: &mut L) -> &mut V;
}

// =============================================================================
// Standard Property Tags
// =============================================================================

// These are empty structs used purely as type-level markers.
// They distinguish different properties that might have the same value type.

/// Tag for width property (f32)
pub struct WidthProp;

/// Tag for height property (f32)
pub struct HeightProp;

/// Tag for opacity property (f64)
pub struct OpacityProp;

/// Tag for hardness property (f64)
pub struct HardnessProp;

/// Tag for rotation property in degrees (f64)
pub struct RotationProp;

/// Tag for X offset property (f64)
pub struct OffsetXProp;

/// Tag for Y offset property (f64)
pub struct OffsetYProp;

/// Tag for visibility property (bool)
pub struct VisibleProp;

/// Tag for locked property (bool)
pub struct LockedProp;

/// Tag for Z-index property (usize)
pub struct ZIndexProp;

// Color channel tags (for composite property drilling)
// Note: Color internally uses f64 (0.0-1.0), not u8

/// Tag for red channel (f64, 0.0-1.0)
pub struct RedProp;

/// Tag for green channel (f64, 0.0-1.0)
pub struct GreenProp;

/// Tag for blue channel (f64, 0.0-1.0)
pub struct BlueProp;

/// Tag for alpha channel (f64, 0.0-1.0)
pub struct AlphaProp;

/// Tag for hue (computed from RGB, f32 0-360)
pub struct HueProp;

/// Tag for saturation (computed from RGB, f32 0-1)
pub struct SaturationProp;

/// Tag for lightness (computed from RGB, f32 0-1)
pub struct LightnessProp;

/// Tag for pressed state (bool) - for buttons, pointers, etc.
pub struct PressedProp;

// =============================================================================
// Accessor Registration Helper
// =============================================================================

/// Marker trait for lenses that have a specific property registered.
///
/// This allows generic systems to query "does this lens have OpacityProp?"
/// without needing runtime reflection.
pub trait HasProperty<P> {}

// =============================================================================
// Macros for Deriving Accessors
// =============================================================================

/// Derive an accessor for a simple field path.
///
/// # Usage
///
/// ```ignore
/// derive_accessor!(BrushLens, opacity, OpacityProp, f64);
/// ```
///
/// This generates:
/// - `impl Accessor<OpacityProp, BrushLens, f64> for BrushLens { ... }`
/// - `impl HasProperty<OpacityProp> for BrushLens {}`
#[macro_export]
macro_rules! derive_accessor {
    ($lens:ty, $field:ident, $prop:ident, $ty:ty) => {
        impl $crate::accessor::Accessor<$crate::accessor::$prop, $lens, $ty> for $lens {
            fn get(lens: &$lens) -> $ty {
                lens.$field
            }

            fn set(lens: &mut $lens, value: $ty) {
                lens.$field = value;
            }
        }

        impl $crate::accessor::HasProperty<$crate::accessor::$prop> for $lens {}
    };

    // Version with getter/setter methods instead of direct field access
    ($lens:ty, get: $getter:ident, set: $setter:ident, $prop:ident, $ty:ty) => {
        impl $crate::accessor::Accessor<$crate::accessor::$prop, $lens, $ty> for $lens {
            fn get(lens: &$lens) -> $ty {
                lens.$getter()
            }

            fn set(lens: &mut $lens, value: $ty) {
                lens.$setter(value);
            }
        }

        impl $crate::accessor::HasProperty<$crate::accessor::$prop> for $lens {}
    };
}

/// Derive accessors for all fields of a composite type like Color.
///
/// # Usage
///
/// ```ignore
/// derive_composite_accessor!(
///     BrushLens,
///     color,
///     ColorProp,
///     Color,
///     [Red: r, Green: g, Blue: b, Alpha: a]
/// );
/// ```
#[macro_export]
macro_rules! derive_composite_accessor {
    (
        $lens:ty,
        $field:ident,
        $main_prop:ident,
        $main_type:ty,
        [$($sub_name:ident : $sub_field:ident),* $(,)?]
    ) => {
        // Main accessor for the whole composite
        impl $crate::accessor::Accessor<$crate::accessor::$main_prop, $lens, $main_type>
            for $lens
        {
            fn get(lens: &$lens) -> $main_type {
                lens.$field
            }

            fn set(lens: &mut $lens, value: $main_type) {
                lens.$field = value;
            }
        }

        impl $crate::accessor::HasProperty<$crate::accessor::$main_prop> for $lens {}

        // Sub-accessors for each component
        $(
            paste::paste! {
                impl $crate::accessor::Accessor<$crate::accessor::[<$sub_name Prop>], $lens, u8>
                    for $lens
                {
                    fn get(lens: &$lens) -> u8 {
                        lens.$field.$sub_field
                    }

                    fn set(lens: &mut $lens, value: u8) {
                        lens.$field.$sub_field = value;
                    }
                }

                impl $crate::accessor::HasProperty<$crate::accessor::[<$sub_name Prop>]> for $lens {}
            }
        )*
    };
}

// =============================================================================
// Property-Agnostic Operations
// =============================================================================

/// Apply an algebraic operation to a property on a lens.
///
/// This is the generic function that systems will call.
pub fn apply_to_property<P, L, V, Op>(lens: &mut L, op: Op)
where
    L: Accessor<P, L, V>,
    V: Algebra<Op> + Copy,
{
    L::map::<Op>(lens, op);
}

// =============================================================================
// Tests
// =============================================================================

#[cfg(test)]
mod tests {
    use super::*;
    use crate::algebra::{Add, Mul, Set};

    // Test struct mimicking a simple lens
    #[derive(Debug, Clone, Copy, PartialEq)]
    struct TestLens {
        opacity: f64,
        width: f32,
        visible: bool,
    }

    impl Default for TestLens {
        fn default() -> Self {
            Self {
                opacity: 1.0,
                width: 10.0,
                visible: true,
            }
        }
    }

    // Implement accessors manually for the test
    impl Accessor<OpacityProp, TestLens, f64> for TestLens {
        fn get(lens: &TestLens) -> f64 {
            lens.opacity
        }
        fn set(lens: &mut TestLens, value: f64) {
            lens.opacity = value;
        }
    }

    impl Accessor<WidthProp, TestLens, f32> for TestLens {
        fn get(lens: &TestLens) -> f32 {
            lens.width
        }
        fn set(lens: &mut TestLens, value: f32) {
            lens.width = value;
        }
    }

    impl Accessor<VisibleProp, TestLens, bool> for TestLens {
        fn get(lens: &TestLens) -> bool {
            lens.visible
        }
        fn set(lens: &mut TestLens, value: bool) {
            lens.visible = value;
        }
    }

    #[test]
    fn test_accessor_get_set() {
        let mut lens = TestLens::default();

        // Get - use explicit type annotation to avoid zerocopy ambiguity
        let val: f64 = <TestLens as Accessor<OpacityProp, TestLens, f64>>::get(&lens);
        assert!((val - 1.0).abs() < 0.001);

        // Set
        <TestLens as Accessor<OpacityProp, TestLens, f64>>::set(&mut lens, 0.5);
        assert!((lens.opacity - 0.5).abs() < 0.001);
    }

    #[test]
    fn test_accessor_map() {
        let mut lens = TestLens::default();

        // Map with Set
        <TestLens as Accessor<OpacityProp, TestLens, f64>>::map(&mut lens, Set(0.8));
        assert!((lens.opacity - 0.8).abs() < 0.001);

        // Map with Add
        <TestLens as Accessor<OpacityProp, TestLens, f64>>::map(&mut lens, Add(-0.1));
        assert!((lens.opacity - 0.7).abs() < 0.001);

        // Map with Mul
        <TestLens as Accessor<OpacityProp, TestLens, f64>>::map(&mut lens, Mul(2.0));
        assert!((lens.opacity - 1.4).abs() < 0.001);
    }

    #[test]
    fn test_accessor_different_types() {
        let mut lens = TestLens::default();

        // f32 property
        <TestLens as Accessor<WidthProp, TestLens, f32>>::map(&mut lens, Set(20.0_f32));
        assert_eq!(lens.width, 20.0);

        <TestLens as Accessor<WidthProp, TestLens, f32>>::map(&mut lens, Mul(1.5_f32));
        assert_eq!(lens.width, 30.0);
    }

    #[test]
    fn test_accessor_bool() {
        use crate::algebra::Toggle;

        let mut lens = TestLens::default();
        assert!(lens.visible);

        <TestLens as Accessor<VisibleProp, TestLens, bool>>::map(&mut lens, Toggle);
        assert!(!lens.visible);

        <TestLens as Accessor<VisibleProp, TestLens, bool>>::map(&mut lens, Set(true));
        assert!(lens.visible);
    }

    #[test]
    fn test_apply_to_property_function() {
        let mut lens = TestLens::default();

        apply_to_property::<OpacityProp, TestLens, f64, _>(&mut lens, Set(0.5));
        assert!((lens.opacity - 0.5).abs() < 0.001);
    }
}
