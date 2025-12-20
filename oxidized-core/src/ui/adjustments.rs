//! Image adjustment state and operations.
//!
//! Pure functions for managing brightness/contrast/saturation state.

use crate::primitives::AdjustmentFactor;

/// Image adjustment state
///
/// Uses AdjustmentFactor [0.0, 2.0] where:
/// - 0.0 = minimum (black/grayscale)
/// - 1.0 = neutral (no change)
/// - 2.0 = maximum (double effect)
#[derive(Debug, Clone)]
pub struct ImageAdjustments {
    pub brightness: AdjustmentFactor,
    pub contrast: AdjustmentFactor,
    pub saturation: AdjustmentFactor,
}

impl Default for ImageAdjustments {
    fn default() -> Self {
        Self {
            brightness: AdjustmentFactor::NEUTRAL,
            contrast: AdjustmentFactor::NEUTRAL,
            saturation: AdjustmentFactor::NEUTRAL,
        }
    }
}

/// Which adjustment to modify
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AdjustmentType {
    Brightness,
    Contrast,
    Saturation,
}

/// Adjust image adjustments by delta, clamped to [0.0, 2.0]
pub fn adjust_image_adjustments(
    adjustments: ImageAdjustments,
    adjustment_type: AdjustmentType,
    delta: f64,
) -> ImageAdjustments {
    let clamp = |v: f64| v.clamp(0.0, 2.0);

    match adjustment_type {
        AdjustmentType::Brightness => ImageAdjustments {
            brightness: AdjustmentFactor::new(clamp(adjustments.brightness.value() + delta)),
            ..adjustments
        },
        AdjustmentType::Contrast => ImageAdjustments {
            contrast: AdjustmentFactor::new(clamp(adjustments.contrast.value() + delta)),
            ..adjustments
        },
        AdjustmentType::Saturation => ImageAdjustments {
            saturation: AdjustmentFactor::new(clamp(adjustments.saturation.value() + delta)),
            ..adjustments
        },
    }
}

/// Reset adjustments to default
pub fn reset_adjustments() -> ImageAdjustments {
    ImageAdjustments::default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_adjust_brightness() {
        let adj = ImageAdjustments::default();
        let adj = adjust_image_adjustments(adj, AdjustmentType::Brightness, 0.1);
        assert!((adj.brightness.value() - 1.1).abs() < 0.001);
    }

    #[test]
    fn test_clamps_max() {
        let adj = ImageAdjustments::default();
        let adj = adjust_image_adjustments(adj, AdjustmentType::Brightness, 2.0);
        assert_eq!(adj.brightness.value(), 2.0);
    }

    #[test]
    fn test_clamps_min() {
        let adj = ImageAdjustments::default();
        let adj = adjust_image_adjustments(adj, AdjustmentType::Brightness, -2.0);
        assert_eq!(adj.brightness.value(), 0.0);
    }
}
