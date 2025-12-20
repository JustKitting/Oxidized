//! Pure brush adjustment operations.
//!
//! These are stateless functions that transform brush state.
//! ECS systems call these as thunks.

use super::Brush;
use crate::primitives::{Size, Hardness, Opacity, Color};

/// Adjust brush size by delta, clamped to valid range.
pub fn adjust_size(brush: Brush, delta: f32, min: f32, max: f32) -> Brush {
    let new_size = (brush.size.width + delta).clamp(min, max);
    Brush {
        size: Size::square(new_size),
        ..brush
    }
}

/// Set brush size to exact value.
pub fn set_size(brush: Brush, size: f32) -> Brush {
    Brush {
        size: Size::square(size.max(1.0)),
        ..brush
    }
}

/// Adjust brush hardness by delta, clamped to [0.0, 1.0].
pub fn adjust_hardness(brush: Brush, delta: f64) -> Brush {
    let new_hardness = (brush.hardness.value() + delta).clamp(0.0, 1.0);
    Brush {
        hardness: Hardness::new(new_hardness),
        ..brush
    }
}

/// Set brush hardness to exact value.
pub fn set_hardness(brush: Brush, hardness: f64) -> Brush {
    Brush {
        hardness: Hardness::new(hardness.clamp(0.0, 1.0)),
        ..brush
    }
}

/// Adjust brush opacity by delta, clamped to [0.0, 1.0].
pub fn adjust_opacity(brush: Brush, delta: f64) -> Brush {
    let new_opacity = (brush.opacity.value() + delta).clamp(0.0, 1.0);
    Brush {
        opacity: Opacity::new(new_opacity),
        ..brush
    }
}

/// Set brush opacity to exact value.
pub fn set_opacity(brush: Brush, opacity: f64) -> Brush {
    Brush {
        opacity: Opacity::new(opacity.clamp(0.0, 1.0)),
        ..brush
    }
}

/// Set brush color.
pub fn set_color(brush: Brush, color: Color) -> Brush {
    Brush { color, ..brush }
}

/// Cycle through a predefined color palette.
pub fn cycle_color(brush: Brush) -> Brush {
    let current_rgba = brush.color.to_rgba();
    let next_color = match current_rgba {
        [0, 0, 0, 255] => Color::WHITE,
        [255, 255, 255, 255] => Color::RED,
        [255, 0, 0, 255] => Color::GREEN,
        [0, 255, 0, 255] => Color::BLUE,
        [0, 0, 255, 255] => Color::from_rgba(255, 255, 0, 255),      // Yellow
        [255, 255, 0, 255] => Color::from_rgba(0, 255, 255, 255),    // Cyan
        [0, 255, 255, 255] => Color::from_rgba(255, 0, 255, 255),    // Magenta
        [255, 0, 255, 255] => Color::from_rgba(128, 128, 128, 255),  // Gray
        [128, 128, 128, 255] => Color::from_rgba(255, 128, 0, 255),  // Orange
        [255, 128, 0, 255] => Color::from_rgba(128, 255, 0, 255),    // Lime
        [128, 255, 0, 255] => Color::from_rgba(0, 128, 255, 255),    // Sky Blue
        [0, 128, 255, 255] => Color::from_rgba(128, 0, 255, 255),    // Purple
        _ => Color::BLACK,
    };
    Brush {
        color: next_color,
        ..brush
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_adjust_size() {
        let brush = Brush::default();
        let adjusted = adjust_size(brush.clone(), 5.0, 1.0, 200.0);
        assert_eq!(adjusted.size.width, brush.size.width + 5.0);
    }

    #[test]
    fn test_adjust_size_clamps() {
        let brush = Brush::default().with_size(198.0);
        let adjusted = adjust_size(brush, 10.0, 1.0, 200.0);
        assert_eq!(adjusted.size.width, 200.0);
    }

    #[test]
    fn test_set_opacity() {
        let brush = Brush::default();
        let adjusted = set_opacity(brush, 0.5);
        assert!((adjusted.opacity.value() - 0.5).abs() < 0.001);
    }

    #[test]
    fn test_cycle_color() {
        let brush = Brush::default(); // BLACK
        let cycled = cycle_color(brush);
        assert_eq!(cycled.color.to_rgba(), [255, 255, 255, 255]); // WHITE
    }
}
