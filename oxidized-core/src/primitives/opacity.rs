//! Opacity - visibility/transparency

use super::bounded_f64;

bounded_f64!(Opacity, 0.0, 1.0);

impl Opacity {
    pub const fn is_visible(&self) -> bool {
        self.0 > 0.0
    }

    pub const fn is_opaque(&self) -> bool {
        self.is_max()
    }

    pub const fn is_transparent(&self) -> bool {
        self.is_min()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // Compile-time validation
    const ZERO: Opacity = Opacity::new(0.0);
    const HALF: Opacity = Opacity::new(0.5);
    const FULL: Opacity = Opacity::new(1.0);

    #[test]
    fn opacity_const_valid() {
        assert_eq!(ZERO.value(), 0.0);
        assert_eq!(HALF.value(), 0.5);
        assert_eq!(FULL.value(), 1.0);
    }

    #[test]
    fn opacity_visibility() {
        assert!(!ZERO.is_visible());
        assert!(ZERO.is_transparent());
        assert!(HALF.is_visible());
        assert!(FULL.is_opaque());
    }

    #[test]
    #[should_panic(expected = "out of bounds")]
    fn opacity_invalid_negative() {
        let _ = Opacity::new(-0.1);
    }

    #[test]
    #[should_panic(expected = "out of bounds")]
    fn opacity_invalid_over() {
        let _ = Opacity::new(1.1);
    }
}
