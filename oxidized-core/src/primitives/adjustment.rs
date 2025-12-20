//! AdjustmentFactor - bounded type for image adjustments [0.0, 2.0]
//!
//! Used for brightness, contrast, saturation multipliers where:
//! - 0.0 = minimum (black for brightness, grayscale for saturation)
//! - 1.0 = neutral (no change)
//! - 2.0 = maximum (double brightness, double contrast)

crate::bounded_f64!(AdjustmentFactor, 0.0, 2.0);

impl AdjustmentFactor {
    /// Neutral adjustment (1.0 = no change)
    pub const NEUTRAL: Self = Self::new(1.0);

    /// Create from ratio [0.0, 1.0] mapped to [0.0, 2.0]
    pub const fn from_ratio(ratio: f64) -> Self {
        Self::new(ratio * 2.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_neutral() {
        let factor = AdjustmentFactor::NEUTRAL;
        assert_eq!(factor.value(), 1.0);
    }

    #[test]
    fn test_range() {
        let min = AdjustmentFactor::new(0.0);
        let max = AdjustmentFactor::new(2.0);
        assert_eq!(min.value(), 0.0);
        assert_eq!(max.value(), 2.0);
    }

    #[test]
    #[should_panic]
    fn test_out_of_range() {
        let _ = AdjustmentFactor::new(2.5);
    }
}
