//! Bounded - macro for creating range-constrained numeric types
//!
//! Generates types with compile-time validation for const contexts.

/// Creates a bounded f64 type with min/max constraints.
/// Invalid values cause compile-time errors in const contexts, runtime panics otherwise.
///
/// Implements operator overloads with clamping:
/// - `Add<f64>`, `Sub<f64>` for additive adjustments
/// - `Mul<f64>`, `Div<f64>` for multiplicative scaling
/// - `AddAssign<f64>`, `SubAssign<f64>`, `MulAssign<f64>`, `DivAssign<f64>`
///
/// # Example
/// ```ignore
/// bounded_f64!(Normalized, 0.0, 1.0);
/// let n = Normalized::new(0.5);
/// let n2 = n + 0.3;  // Normalized(0.8)
/// let n3 = n + 0.7;  // Normalized(1.0) - clamped to max
/// ```
#[macro_export]
macro_rules! bounded_f64 {
    ($name:ident, $min:expr, $max:expr) => {
        #[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
        pub struct $name(f64);

        impl $name {
            pub const MIN: f64 = $min;
            pub const MAX: f64 = $max;

            /// Create a new bounded value. Panics if outside range.
            /// For const contexts, invalid values cause compile-time errors.
            #[track_caller]
            pub const fn new(value: f64) -> Self {
                if value < Self::MIN || value > Self::MAX {
                    panic!(concat!(
                        stringify!($name),
                        " value out of bounds [",
                        stringify!($min),
                        ", ",
                        stringify!($max),
                        "]"
                    ));
                }
                Self(value)
            }

            /// Create a new bounded value, clamping to range instead of panicking.
            pub fn clamped(value: f64) -> Self {
                Self(value.clamp(Self::MIN, Self::MAX))
            }

            pub const fn value(&self) -> f64 {
                self.0
            }

            pub const fn is_min(&self) -> bool {
                self.0 == Self::MIN
            }

            pub const fn is_max(&self) -> bool {
                self.0 == Self::MAX
            }

            /// Ratio of current value within the range [0.0, 1.0]
            pub const fn ratio(&self) -> f64 {
                (self.0 - Self::MIN) / (Self::MAX - Self::MIN)
            }
        }

        impl Default for $name {
            fn default() -> Self {
                Self(Self::MIN)
            }
        }

        // Operator overloads with clamping

        impl std::ops::Add<f64> for $name {
            type Output = Self;
            fn add(self, rhs: f64) -> Self::Output {
                Self::clamped(self.0 + rhs)
            }
        }

        impl std::ops::Sub<f64> for $name {
            type Output = Self;
            fn sub(self, rhs: f64) -> Self::Output {
                Self::clamped(self.0 - rhs)
            }
        }

        impl std::ops::Mul<f64> for $name {
            type Output = Self;
            fn mul(self, rhs: f64) -> Self::Output {
                Self::clamped(self.0 * rhs)
            }
        }

        impl std::ops::Div<f64> for $name {
            type Output = Self;
            fn div(self, rhs: f64) -> Self::Output {
                Self::clamped(self.0 / rhs)
            }
        }

        impl std::ops::AddAssign<f64> for $name {
            fn add_assign(&mut self, rhs: f64) {
                *self = *self + rhs;
            }
        }

        impl std::ops::SubAssign<f64> for $name {
            fn sub_assign(&mut self, rhs: f64) {
                *self = *self - rhs;
            }
        }

        impl std::ops::MulAssign<f64> for $name {
            fn mul_assign(&mut self, rhs: f64) {
                *self = *self * rhs;
            }
        }

        impl std::ops::DivAssign<f64> for $name {
            fn div_assign(&mut self, rhs: f64) {
                *self = *self / rhs;
            }
        }
    };
}

/// Creates a bounded i32 type with min/max constraints.
/// Implements operator overloads with clamping: Add, Sub, AddAssign, SubAssign
#[macro_export]
macro_rules! bounded_i32 {
    ($name:ident, $min:expr, $max:expr) => {
        #[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
        pub struct $name(i32);

        impl $name {
            pub const MIN: i32 = $min;
            pub const MAX: i32 = $max;

            #[track_caller]
            pub const fn new(value: i32) -> Self {
                if value < Self::MIN || value > Self::MAX {
                    panic!(concat!(
                        stringify!($name),
                        " value out of bounds [",
                        stringify!($min),
                        ", ",
                        stringify!($max),
                        "]"
                    ));
                }
                Self(value)
            }

            /// Create a new bounded value, clamping to range instead of panicking.
            pub fn clamped(value: i32) -> Self {
                Self(value.clamp(Self::MIN, Self::MAX))
            }

            pub const fn value(&self) -> i32 {
                self.0
            }

            pub const fn is_min(&self) -> bool {
                self.0 == Self::MIN
            }

            pub const fn is_max(&self) -> bool {
                self.0 == Self::MAX
            }
        }

        impl Default for $name {
            fn default() -> Self {
                Self(Self::MIN)
            }
        }

        impl std::ops::Add<i32> for $name {
            type Output = Self;
            fn add(self, rhs: i32) -> Self::Output {
                Self::clamped(self.0.saturating_add(rhs))
            }
        }

        impl std::ops::Sub<i32> for $name {
            type Output = Self;
            fn sub(self, rhs: i32) -> Self::Output {
                Self::clamped(self.0.saturating_sub(rhs))
            }
        }

        impl std::ops::AddAssign<i32> for $name {
            fn add_assign(&mut self, rhs: i32) {
                *self = *self + rhs;
            }
        }

        impl std::ops::SubAssign<i32> for $name {
            fn sub_assign(&mut self, rhs: i32) {
                *self = *self - rhs;
            }
        }
    };
}

/// Creates a bounded u32 type with min/max constraints.
/// Implements operator overloads with clamping: Add, Sub, AddAssign, SubAssign
#[macro_export]
macro_rules! bounded_u32 {
    ($name:ident, $min:expr, $max:expr) => {
        #[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
        pub struct $name(u32);

        impl $name {
            pub const MIN: u32 = $min;
            pub const MAX: u32 = $max;

            #[track_caller]
            pub const fn new(value: u32) -> Self {
                if value < Self::MIN || value > Self::MAX {
                    panic!(concat!(
                        stringify!($name),
                        " value out of bounds [",
                        stringify!($min),
                        ", ",
                        stringify!($max),
                        "]"
                    ));
                }
                Self(value)
            }

            /// Create a new bounded value, clamping to range instead of panicking.
            pub fn clamped(value: u32) -> Self {
                Self(value.clamp(Self::MIN, Self::MAX))
            }

            pub const fn value(&self) -> u32 {
                self.0
            }

            pub const fn is_min(&self) -> bool {
                self.0 == Self::MIN
            }

            pub const fn is_max(&self) -> bool {
                self.0 == Self::MAX
            }
        }

        impl Default for $name {
            fn default() -> Self {
                Self(Self::MIN)
            }
        }

        impl std::ops::Add<u32> for $name {
            type Output = Self;
            fn add(self, rhs: u32) -> Self::Output {
                Self::clamped(self.0.saturating_add(rhs))
            }
        }

        impl std::ops::Sub<u32> for $name {
            type Output = Self;
            fn sub(self, rhs: u32) -> Self::Output {
                Self::clamped(self.0.saturating_sub(rhs))
            }
        }

        impl std::ops::AddAssign<u32> for $name {
            fn add_assign(&mut self, rhs: u32) {
                *self = *self + rhs;
            }
        }

        impl std::ops::SubAssign<u32> for $name {
            fn sub_assign(&mut self, rhs: u32) {
                *self = *self - rhs;
            }
        }
    };
}

// Re-export macros at crate level
pub use bounded_f64;
pub use bounded_i32;
pub use bounded_u32;

#[cfg(test)]
mod tests {
    use super::*;

    bounded_f64!(TestPercent, 0.0, 100.0);
    bounded_f64!(TestAngle, -180.0, 180.0);
    bounded_i32!(TestByte, 0, 255);
    bounded_u32!(TestCount, 0, 1000);

    // Compile-time validation
    const FIFTY: TestPercent = TestPercent::new(50.0);
    const ZERO_ANGLE: TestAngle = TestAngle::new(0.0);
    const NEG_ANGLE: TestAngle = TestAngle::new(-90.0);

    #[test]
    fn bounded_percent() {
        assert_eq!(FIFTY.value(), 50.0);
        assert_eq!(FIFTY.ratio(), 0.5);
    }

    #[test]
    fn bounded_angle() {
        assert_eq!(ZERO_ANGLE.value(), 0.0);
        assert_eq!(NEG_ANGLE.value(), -90.0);
        assert_eq!(ZERO_ANGLE.ratio(), 0.5); // 0 is midpoint of [-180, 180]
    }

    #[test]
    #[should_panic]
    fn bounded_percent_invalid() {
        let _ = TestPercent::new(101.0);
    }

    #[test]
    #[should_panic]
    fn bounded_angle_invalid() {
        let _ = TestAngle::new(181.0);
    }

    #[test]
    fn bounded_byte() {
        let b = TestByte::new(128);
        assert_eq!(b.value(), 128);
    }

    #[test]
    #[should_panic]
    fn bounded_byte_invalid() {
        let _ = TestByte::new(256);
    }

    // Operator tests for f64 bounded types
    #[test]
    fn f64_add_within_bounds() {
        let p = TestPercent::new(50.0);
        assert_eq!((p + 25.0).value(), 75.0);
    }

    #[test]
    fn f64_add_clamps_to_max() {
        let p = TestPercent::new(90.0);
        assert_eq!((p + 20.0).value(), 100.0);
    }

    #[test]
    fn f64_sub_within_bounds() {
        let p = TestPercent::new(50.0);
        assert_eq!((p - 25.0).value(), 25.0);
    }

    #[test]
    fn f64_sub_clamps_to_min() {
        let p = TestPercent::new(10.0);
        assert_eq!((p - 20.0).value(), 0.0);
    }

    #[test]
    fn f64_mul_within_bounds() {
        let p = TestPercent::new(25.0);
        assert_eq!((p * 2.0).value(), 50.0);
    }

    #[test]
    fn f64_mul_clamps_to_max() {
        let p = TestPercent::new(60.0);
        assert_eq!((p * 2.0).value(), 100.0);
    }

    #[test]
    fn f64_div_within_bounds() {
        let p = TestPercent::new(50.0);
        assert_eq!((p / 2.0).value(), 25.0);
    }

    #[test]
    fn f64_add_assign() {
        let mut p = TestPercent::new(50.0);
        p += 30.0;
        assert_eq!(p.value(), 80.0);
    }

    #[test]
    fn f64_sub_assign() {
        let mut p = TestPercent::new(50.0);
        p -= 30.0;
        assert_eq!(p.value(), 20.0);
    }

    #[test]
    fn f64_angle_add_clamps_negative() {
        let a = TestAngle::new(-170.0);
        assert_eq!((a - 20.0).value(), -180.0);
    }

    // Operator tests for i32 bounded types
    #[test]
    fn i32_add_within_bounds() {
        let b = TestByte::new(100);
        assert_eq!((b + 50).value(), 150);
    }

    #[test]
    fn i32_add_clamps_to_max() {
        let b = TestByte::new(200);
        assert_eq!((b + 100).value(), 255);
    }

    #[test]
    fn i32_sub_clamps_to_min() {
        let b = TestByte::new(50);
        assert_eq!((b - 100).value(), 0);
    }

    // Operator tests for u32 bounded types
    #[test]
    fn u32_add_within_bounds() {
        let c = TestCount::new(500);
        assert_eq!((c + 200).value(), 700);
    }

    #[test]
    fn u32_add_clamps_to_max() {
        let c = TestCount::new(900);
        assert_eq!((c + 200).value(), 1000);
    }

    #[test]
    fn u32_sub_clamps_to_min() {
        let c = TestCount::new(50);
        assert_eq!((c - 100).value(), 0);
    }
}
