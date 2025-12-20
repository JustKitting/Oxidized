//! Trait Delegation Macros
//!
//! Provides macros for delegating trait implementations from composite types
//! to their inner components. This enables the "Compositional Lens" pattern
//! where composite lenses automatically implement traits via their atoms.
//!
//! # The Problem
//!
//! When you have a composite type containing an inner type that implements a trait:
//!
//! ```ignore
//! struct ButtonLens {
//!     size: SizeLens,   // SizeLens implements HasSize
//!     style: StyleLens,
//! }
//! ```
//!
//! You want `ButtonLens` to also implement `HasSize` by delegating to `size`.
//! Without macros, this requires boilerplate for every trait method.
//!
//! # Solution
//!
//! ```ignore
//! // Delegate HasSize to the `size` field
//! delegate_trait!(ButtonLens => size as HasSize {
//!     fn get_size(&self) -> (f32, f32);
//!     mut fn set_size(&mut self, w: f32, h: f32);
//! });
//! ```
//!
//! # Supported Patterns
//!
//! ## 1. Field Delegation (named field)
//! ```ignore
//! delegate_trait!(Outer => field_name as Trait { methods... });
//! ```
//!
//! ## 2. Newtype Delegation (tuple struct with .0)
//! ```ignore
//! delegate_trait!(Wrapper => 0 as Trait { methods... });
//! ```
//!
//! ## 3. Deref Delegation (via Deref trait)
//! ```ignore
//! delegate_deref!(Wrapper as Trait { methods... });
//! ```

/// Delegate trait methods to a named field.
///
/// # Syntax
///
/// ```ignore
/// delegate_trait!(OuterType => field_name as TraitName {
///     fn method_name(&self, args...) -> ReturnType;
///     mut fn mutable_method(&mut self, args...);
/// });
/// ```
///
/// Note: Use `mut fn` prefix for methods that take `&mut self`.
///
/// # Example
///
/// ```ignore
/// trait HasSize {
///     fn width(&self) -> f32;
///     fn height(&self) -> f32;
///     fn set_width(&mut self, w: f32);
/// }
///
/// struct Inner { w: f32, h: f32 }
/// impl HasSize for Inner {
///     fn width(&self) -> f32 { self.w }
///     fn height(&self) -> f32 { self.h }
///     fn set_width(&mut self, w: f32) { self.w = w; }
/// }
///
/// struct Outer { size: Inner, name: String }
///
/// delegate_trait!(Outer => size as HasSize {
///     fn width(&self) -> f32;
///     fn height(&self) -> f32;
///     mut fn set_width(&mut self, w: f32);
/// });
/// ```
#[macro_export]
macro_rules! delegate_trait {
    // Named field delegation: Type => field as Trait { methods }
    ($outer:ty => $field:ident as $trait:ident {
        $(fn $method:ident(&self $(, $arg:ident : $argty:ty)*) $(-> $ret:ty)?;)*
        $(mut fn $mut_method:ident(&mut self $(, $mut_arg:ident : $mut_argty:ty)*) $(-> $mut_ret:ty)?;)*
    }) => {
        impl $trait for $outer {
            $(
                fn $method(&self $(, $arg: $argty)*) $(-> $ret)? {
                    self.$field.$method($($arg),*)
                }
            )*
            $(
                fn $mut_method(&mut self $(, $mut_arg: $mut_argty)*) $(-> $mut_ret)? {
                    self.$field.$mut_method($($mut_arg),*)
                }
            )*
        }
    };

    // Tuple field delegation (newtype): Type => 0 as Trait { methods }
    ($outer:ty => 0 as $trait:ident {
        $(fn $method:ident(&self $(, $arg:ident : $argty:ty)*) $(-> $ret:ty)?;)*
        $(mut fn $mut_method:ident(&mut self $(, $mut_arg:ident : $mut_argty:ty)*) $(-> $mut_ret:ty)?;)*
    }) => {
        impl $trait for $outer {
            $(
                fn $method(&self $(, $arg: $argty)*) $(-> $ret)? {
                    self.0.$method($($arg),*)
                }
            )*
            $(
                fn $mut_method(&mut self $(, $mut_arg: $mut_argty)*) $(-> $mut_ret)? {
                    self.0.$mut_method($($mut_arg),*)
                }
            )*
        }
    };
}

/// Delegate trait methods via Deref.
///
/// For types that implement `Deref<Target = Inner>`, this delegates
/// trait methods to the deref target.
///
/// # Syntax
///
/// ```ignore
/// delegate_deref!(WrapperType as TraitName {
///     fn method(&self, args...) -> ReturnType;
///     mut fn mutable_method(&mut self, args...);
/// });
/// ```
///
/// # Example
///
/// ```ignore
/// use std::ops::{Deref, DerefMut};
///
/// struct Wrapper(Inner);
/// impl Deref for Wrapper {
///     type Target = Inner;
///     fn deref(&self) -> &Inner { &self.0 }
/// }
/// impl DerefMut for Wrapper {
///     fn deref_mut(&mut self) -> &mut Inner { &mut self.0 }
/// }
///
/// delegate_deref!(Wrapper as HasSize {
///     fn width(&self) -> f32;
///     mut fn set_width(&mut self, w: f32);
/// });
/// ```
#[macro_export]
macro_rules! delegate_deref {
    ($outer:ty as $trait:ident {
        $(fn $method:ident(&self $(, $arg:ident : $argty:ty)*) $(-> $ret:ty)?;)*
        $(mut fn $mut_method:ident(&mut self $(, $mut_arg:ident : $mut_argty:ty)*) $(-> $mut_ret:ty)?;)*
    }) => {
        impl $trait for $outer {
            $(
                fn $method(&self $(, $arg: $argty)*) $(-> $ret)? {
                    (**self).$method($($arg),*)
                }
            )*
            $(
                fn $mut_method(&mut self $(, $mut_arg: $mut_argty)*) $(-> $mut_ret)? {
                    (**self).$mut_method($($mut_arg),*)
                }
            )*
        }
    };
}

// =============================================================================
// Lens-Specific Delegation Macros
// =============================================================================

/// Delegate trait methods for QueryData lens items with two lifetimes.
///
/// This is specifically for Bevy's `#[derive(QueryData)]` generated items
/// which have the signature `LensItem<'w, 's>`.
///
/// # Syntax
///
/// ```ignore
/// delegate_lens_trait!(BrushLensItem => brush.0 as HasSize {
///     fn width(&self) -> f32;
///     fn height(&self) -> f32;
///     mut fn set_width(&mut self, w: f32);
///     mut fn set_height(&mut self, h: f32);
/// });
/// ```
///
/// The path after `=>` can be arbitrarily deep:
/// - A simple field: `brush`
/// - A nested path: `brush.0` (for newtypes)
/// - A deeper path: `brush.0.size.inner`
///
/// Use `mut fn` prefix for methods that take `&mut self`.
#[macro_export]
macro_rules! delegate_lens_trait {
    // =========================================================================
    // Internal: Build path recursively, then emit impl
    // =========================================================================

    // Base case: no more path segments, emit the impl
    (@build
        [$lens_type:ident] [$trait_name:ident]
        [$($path:tt)*]  // accumulated path tokens
        []              // no remaining segments
        [$($imm_methods:tt)*]
        [$($mut_methods:tt)*]
    ) => {
        impl<'w, 's> $trait_name for $lens_type<'w, 's> {
            $crate::delegate_lens_trait!(@methods [$($path)*] [$($imm_methods)*] [$($mut_methods)*]);
        }
    };

    // Recursive case: consume one path segment, add to accumulator
    (@build
        [$lens_type:ident] [$trait_name:ident]
        [$($path:tt)*]           // accumulated so far
        [$next:tt $($rest:tt)*]  // next segment and remaining
        [$($imm_methods:tt)*]
        [$($mut_methods:tt)*]
    ) => {
        $crate::delegate_lens_trait!(@build
            [$lens_type] [$trait_name]
            [$($path)* . $next]      // append segment
            [$($rest)*]              // remaining segments
            [$($imm_methods)*]
            [$($mut_methods)*]
        );
    };

    // =========================================================================
    // Internal: Emit method implementations
    // =========================================================================

    (@methods [$($path:tt)*] [] []) => {};

    (@methods
        [$($path:tt)*]
        [{ $method:ident(&self $(, $arg:ident : $argty:ty)*) $(-> $ret:ty)? } $($rest_imm:tt)*]
        [$($mut_methods:tt)*]
    ) => {
        fn $method(&self $(, $arg: $argty)*) $(-> $ret)? {
            (self $($path)*).$method($($arg),*)
        }
        $crate::delegate_lens_trait!(@methods [$($path)*] [$($rest_imm)*] [$($mut_methods)*]);
    };

    (@methods
        [$($path:tt)*]
        []
        [{ $method:ident(&mut self $(, $arg:ident : $argty:ty)*) $(-> $ret:ty)? } $($rest_mut:tt)*]
    ) => {
        fn $method(&mut self $(, $arg: $argty)*) $(-> $ret)? {
            (self $($path)*).$method($($arg),*)
        }
        $crate::delegate_lens_trait!(@methods [$($path)*] [] [$($rest_mut)*]);
    };

    // =========================================================================
    // Entry point: parse the user-facing syntax
    // =========================================================================

    (
        $lens_type:ident => $first:tt $(. $rest:tt)* as $trait_name:ident {
            $(fn $method:ident(&self $(, $arg:ident : $argty:ty)*) $(-> $ret:ty)?;)*
            $(mut fn $mut_method:ident(&mut self $(, $mut_arg:ident : $mut_argty:ty)*) $(-> $mut_ret:ty)?;)*
        }
    ) => {
        $crate::delegate_lens_trait!(@build
            [$lens_type] [$trait_name]
            [. $first]           // start path with first segment
            [$($rest)*]          // remaining segments
            [$({ $method(&self $(, $arg : $argty)*) $(-> $ret)? })*]
            [$({ $mut_method(&mut self $(, $mut_arg : $mut_argty)*) $(-> $mut_ret)? })*]
        );
    };
}

/// Convenience macros for common behavior traits.
/// These expand to the full delegate_lens_trait! invocations.

/// Delegate HasSize to a lens field path.
///
/// # Example
/// ```ignore
/// delegate_has_size!(BrushLensItem => brush.0.size);
/// ```
#[macro_export]
macro_rules! delegate_has_size {
    ($lens:ident => $($path:tt).*) => {
        $crate::delegate_lens_trait!($lens => $($path).* as HasSize {
            fn width(&self) -> f32;
            fn height(&self) -> f32;
            mut fn set_width(&mut self, w: f32);
            mut fn set_height(&mut self, h: f32);
        });
    };
}

/// Delegate HasOpacity to a lens field path.
#[macro_export]
macro_rules! delegate_has_opacity {
    ($lens:ident => $($path:tt).*) => {
        $crate::delegate_lens_trait!($lens => $($path).* as HasOpacity {
            fn opacity(&self) -> f64;
            mut fn set_opacity(&mut self, o: f64);
        });
    };
}

/// Delegate HasColor to a lens field path.
#[macro_export]
macro_rules! delegate_has_color {
    ($lens:ident => $($path:tt).*) => {
        $crate::delegate_lens_trait!($lens => $($path).* as HasColor {
            fn color(&self) -> Color;
            mut fn set_color(&mut self, c: Color);
        });
    };
}

/// Delegate HasHardness to a lens field path.
#[macro_export]
macro_rules! delegate_has_hardness {
    ($lens:ident => $($path:tt).*) => {
        $crate::delegate_lens_trait!($lens => $($path).* as HasHardness {
            fn hardness(&self) -> f64;
            mut fn set_hardness(&mut self, h: f64);
        });
    };
}

/// Delegate HasRotation to a lens field path.
#[macro_export]
macro_rules! delegate_has_rotation {
    ($lens:ident => $($path:tt).*) => {
        $crate::delegate_lens_trait!($lens => $($path).* as HasRotation {
            fn rotation_degrees(&self) -> f64;
            fn rotation_radians(&self) -> f64;
            mut fn set_rotation_degrees(&mut self, deg: f64);
            mut fn set_rotation_radians(&mut self, rad: f64);
        });
    };
}

/// Delegate HasOffset to a lens field path.
#[macro_export]
macro_rules! delegate_has_offset {
    ($lens:ident => $($path:tt).*) => {
        $crate::delegate_lens_trait!($lens => $($path).* as HasOffset {
            fn offset_x(&self) -> f64;
            fn offset_y(&self) -> f64;
            mut fn set_offset_x(&mut self, x: f64);
            mut fn set_offset_y(&mut self, y: f64);
        });
    };
}

// =============================================================================
// Accessor Delegation Macros (for the new Algebra-based system)
// =============================================================================

/// Delegate Accessor trait implementations from a lens item to an inner type.
///
/// This macro enables lens items (generated by `#[derive(QueryData)]`) to
/// automatically implement Accessor traits by delegating to their inner
/// component types.
///
/// # Syntax
///
/// ```ignore
/// delegate_lens_accessor!(LensItem => field for InnerType {
///     WidthProp => f32,
///     HeightProp => f32,
///     OpacityProp => f64,
/// });
/// ```
///
/// This generates `impl Accessor<WidthProp, LensItem<'w, 's>, f32>` etc.
/// by delegating get/set to the inner type's Accessor implementation.
///
/// # Example
///
/// ```ignore
/// // BrushLensItem has a field `brush` which is `&'static mut Brush`
/// // Brush component derefs to oxidized_core::Brush which implements Accessor
/// delegate_lens_accessor!(BrushLensItem => brush for oxidized_core::Brush {
///     WidthProp => f32,
///     HeightProp => f32,
///     OpacityProp => f64,
///     HardnessProp => f64,
/// });
/// ```
#[macro_export]
macro_rules! delegate_lens_accessor {
    // Entry point: parse lens type, single field, inner type, and list of properties
    ($lens_type:ident => $field:ident for $inner_type:ty {
        $($prop:ident => $value_type:ty),* $(,)?
    }) => {
        $(
            impl<'w, 's> $crate::accessor::Accessor<$crate::accessor::$prop, $lens_type<'w, 's>, $value_type> for $lens_type<'w, 's> {
                fn get(lens: &$lens_type<'w, 's>) -> $value_type {
                    <$inner_type as $crate::accessor::Accessor<$crate::accessor::$prop, $inner_type, $value_type>>::get(&*lens.$field)
                }

                fn set(lens: &mut $lens_type<'w, 's>, value: $value_type) {
                    <$inner_type as $crate::accessor::Accessor<$crate::accessor::$prop, $inner_type, $value_type>>::set(&mut *lens.$field, value);
                }
            }

            impl<'w, 's> $crate::accessor::HasProperty<$crate::accessor::$prop> for $lens_type<'w, 's> {}
        )*
    };
}

/// Convenience macro for delegating all standard brush accessors.
///
/// # Example
///
/// ```ignore
/// delegate_brush_accessors!(BrushLensItem => brush);
/// ```
#[macro_export]
macro_rules! delegate_brush_accessors {
    ($lens_type:ident => $field:ident) => {
        $crate::delegate_lens_accessor!($lens_type => $field for oxidized_core::Brush {
            WidthProp => f32,
            HeightProp => f32,
            OpacityProp => f64,
            HardnessProp => f64,
            RedProp => f64,
            GreenProp => f64,
            BlueProp => f64,
            AlphaProp => f64,
        });
    };
}

/// Convenience macro for delegating all standard canvas accessors.
///
/// # Example
///
/// ```ignore
/// delegate_canvas_accessors!(CanvasLensItem => canvas);
/// ```
#[macro_export]
macro_rules! delegate_canvas_accessors {
    ($lens_type:ident => $field:ident) => {
        $crate::delegate_lens_accessor!($lens_type => $field for oxidized_core::Canvas {
            WidthProp => f32,
            HeightProp => f32,
            RotationProp => f64,
            OffsetXProp => f64,
            OffsetYProp => f64,
        });
    };
}

#[cfg(test)]
mod tests {
    // Test trait
    trait HasSize {
        fn width(&self) -> f32;
        fn height(&self) -> f32;
        fn set_width(&mut self, w: f32);
        fn set_height(&mut self, h: f32);
    }

    trait HasOpacity {
        fn opacity(&self) -> f32;
        fn set_opacity(&mut self, o: f32);
    }

    // Inner type implementing traits
    #[derive(Clone, Debug, Default)]
    struct SizeData {
        w: f32,
        h: f32,
    }

    impl HasSize for SizeData {
        fn width(&self) -> f32 { self.w }
        fn height(&self) -> f32 { self.h }
        fn set_width(&mut self, w: f32) { self.w = w; }
        fn set_height(&mut self, h: f32) { self.h = h; }
    }

    #[derive(Clone, Debug, Default)]
    struct OpacityData {
        o: f32,
    }

    impl HasOpacity for OpacityData {
        fn opacity(&self) -> f32 { self.o }
        fn set_opacity(&mut self, o: f32) { self.o = o; }
    }

    // Composite type with named fields
    #[derive(Clone, Debug, Default)]
    struct CompositeNamed {
        size: SizeData,
        opacity: OpacityData,
        name: String,
    }

    // Delegate HasSize to size field
    delegate_trait!(CompositeNamed => size as HasSize {
        fn width(&self) -> f32;
        fn height(&self) -> f32;
        mut fn set_width(&mut self, w: f32);
        mut fn set_height(&mut self, h: f32);
    });

    // Delegate HasOpacity to opacity field
    delegate_trait!(CompositeNamed => opacity as HasOpacity {
        fn opacity(&self) -> f32;
        mut fn set_opacity(&mut self, o: f32);
    });

    // Newtype wrapper
    #[derive(Clone, Debug, Default)]
    struct SizeWrapper(SizeData);

    delegate_trait!(SizeWrapper => 0 as HasSize {
        fn width(&self) -> f32;
        fn height(&self) -> f32;
        mut fn set_width(&mut self, w: f32);
        mut fn set_height(&mut self, h: f32);
    });

    // Deref wrapper
    #[derive(Clone, Debug, Default)]
    struct DerefWrapper(SizeData);

    impl std::ops::Deref for DerefWrapper {
        type Target = SizeData;
        fn deref(&self) -> &SizeData { &self.0 }
    }

    impl std::ops::DerefMut for DerefWrapper {
        fn deref_mut(&mut self) -> &mut SizeData { &mut self.0 }
    }

    delegate_deref!(DerefWrapper as HasSize {
        fn width(&self) -> f32;
        fn height(&self) -> f32;
        mut fn set_width(&mut self, w: f32);
        mut fn set_height(&mut self, h: f32);
    });

    #[test]
    fn named_field_delegation_read() {
        let c = CompositeNamed {
            size: SizeData { w: 100.0, h: 200.0 },
            opacity: OpacityData { o: 0.5 },
            name: "test".into(),
        };
        assert_eq!(c.width(), 100.0);
        assert_eq!(c.height(), 200.0);
        assert_eq!(c.opacity(), 0.5);
    }

    #[test]
    fn named_field_delegation_write() {
        let mut c = CompositeNamed::default();
        c.set_width(50.0);
        c.set_height(75.0);
        c.set_opacity(0.8);
        assert_eq!(c.width(), 50.0);
        assert_eq!(c.height(), 75.0);
        assert_eq!(c.opacity(), 0.8);
    }

    #[test]
    fn newtype_delegation_read() {
        let w = SizeWrapper(SizeData { w: 10.0, h: 20.0 });
        assert_eq!(w.width(), 10.0);
        assert_eq!(w.height(), 20.0);
    }

    #[test]
    fn newtype_delegation_write() {
        let mut w = SizeWrapper::default();
        w.set_width(30.0);
        w.set_height(40.0);
        assert_eq!(w.width(), 30.0);
        assert_eq!(w.height(), 40.0);
    }

    #[test]
    fn deref_delegation_read() {
        let d = DerefWrapper(SizeData { w: 5.0, h: 15.0 });
        assert_eq!(d.width(), 5.0);
        assert_eq!(d.height(), 15.0);
    }

    #[test]
    fn deref_delegation_write() {
        let mut d = DerefWrapper::default();
        d.set_width(25.0);
        d.set_height(35.0);
        assert_eq!(d.width(), 25.0);
        assert_eq!(d.height(), 35.0);
    }

    #[test]
    fn multiple_traits_on_same_type() {
        // CompositeNamed implements both HasSize and HasOpacity
        let mut c = CompositeNamed::default();

        // HasSize methods
        c.set_width(100.0);
        assert_eq!(c.width(), 100.0);

        // HasOpacity methods
        c.set_opacity(0.75);
        assert_eq!(c.opacity(), 0.75);
    }

    // =========================================================================
    // Test recursive delegate_lens_trait! with deep nesting
    // =========================================================================

    // Simulates a newtype wrapper (like ECS component wrapping core type)
    #[derive(Clone, Debug, Default)]
    struct InnerWrapper(SizeData);

    // Simulates a lens field holding a mutable reference-like wrapper
    #[derive(Clone, Debug, Default)]
    struct OuterWrapper {
        inner: InnerWrapper,
    }

    // Simulate a lens item with two lifetimes (like Bevy's QueryData)
    struct FakeLensItem<'w, 's> {
        outer: &'w mut OuterWrapper,
        _marker: std::marker::PhantomData<&'s ()>,
    }

    // Use the recursive macro with a 3-level path: outer.inner.0
    delegate_lens_trait!(FakeLensItem => outer.inner.0 as HasSize {
        fn width(&self) -> f32;
        fn height(&self) -> f32;
        mut fn set_width(&mut self, w: f32);
        mut fn set_height(&mut self, h: f32);
    });

    #[test]
    fn deep_path_delegation_read() {
        let mut outer = OuterWrapper {
            inner: InnerWrapper(SizeData { w: 42.0, h: 84.0 }),
        };
        let item = FakeLensItem {
            outer: &mut outer,
            _marker: std::marker::PhantomData,
        };
        assert_eq!(item.width(), 42.0);
        assert_eq!(item.height(), 84.0);
    }

    #[test]
    fn deep_path_delegation_write() {
        let mut outer = OuterWrapper::default();
        {
            let mut item = FakeLensItem {
                outer: &mut outer,
                _marker: std::marker::PhantomData,
            };
            item.set_width(123.0);
            item.set_height(456.0);
        }
        assert_eq!(outer.inner.0.w, 123.0);
        assert_eq!(outer.inner.0.h, 456.0);
    }
}
