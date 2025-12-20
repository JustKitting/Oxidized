//! Hardness - edge falloff/sharpness

use super::bounded_f64;

bounded_f64!(Hardness, 0.0, 1.0);

impl Hardness {
    pub const fn is_soft(&self) -> bool {
        self.0 < 0.5
    }

    pub const fn is_hard(&self) -> bool {
        self.0 >= 0.5
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // Compile-time validation
    const SOFT: Hardness = Hardness::new(0.0);
    const MEDIUM: Hardness = Hardness::new(0.5);
    const HARD: Hardness = Hardness::new(1.0);

    #[test]
    fn hardness_const_valid() {
        assert_eq!(SOFT.value(), 0.0);
        assert_eq!(MEDIUM.value(), 0.5);
        assert_eq!(HARD.value(), 1.0);
    }

    #[test]
    fn hardness_softness() {
        assert!(SOFT.is_soft());
        assert!(SOFT.is_min());
        assert!(!MEDIUM.is_soft());
        assert!(MEDIUM.is_hard());
        assert!(HARD.is_hard());
        assert!(HARD.is_max());
    }

    #[test]
    #[should_panic(expected = "out of bounds")]
    fn hardness_invalid_negative() {
        let _ = Hardness::new(-0.1);
    }

    #[test]
    #[should_panic(expected = "out of bounds")]
    fn hardness_invalid_over() {
        let _ = Hardness::new(1.1);
    }
}
