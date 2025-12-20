//! Spacer - a visual spacing element

use crate::primitives::{Color, Opacity, Size};

/// Spacer - a visual spacing element
/// Unlike abstract "padding", a Spacer is a real visual element
/// with its own properties. Can be invisible (opacity 0) or visible.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Spacer {
    pub size: Size,
    pub color: Color,
    pub opacity: Opacity,
}

impl Spacer {
    pub const fn new(size: Size, color: Color, opacity: Opacity) -> Self {
        Self { size, color, opacity }
    }

    /// Create an invisible spacer (just takes up space)
    pub fn invisible(width: f32, height: f32) -> Self {
        Self {
            size: Size::new(width, height),
            color: Color::default(),
            opacity: Opacity::new(0.0),
        }
    }

    /// Create a visible spacer with a color
    pub fn visible(width: f32, height: f32, color: Color) -> Self {
        Self {
            size: Size::new(width, height),
            color,
            opacity: Opacity::new(1.0),
        }
    }
}

impl Default for Spacer {
    fn default() -> Self {
        Self::invisible(0.0, 0.0)
    }
}
