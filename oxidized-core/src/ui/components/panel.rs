//! Panel - container for other UI elements

use crate::ui::elements::{Box, Spacer};
use crate::primitives::{Color, Depth};

/// Panel - container for other UI elements
///
/// Composed from: Box (background) + Spacer (padding)
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Panel {
    /// Background box
    pub background: Box,
    /// Inner padding
    pub padding: Spacer,
}

impl Panel {
    pub fn new(width: f32, height: f32) -> Self {
        Self {
            background: Box::panel(width, height),
            padding: Spacer::md(),
        }
    }

    pub fn with_color(mut self, color: Color) -> Self {
        self.background.color = color;
        self
    }

    pub fn with_depth(mut self, depth: Depth) -> Self {
        self.background.depth = depth;
        self
    }

    pub fn with_padding(mut self, padding: Spacer) -> Self {
        self.padding = padding;
        self
    }

    /// Side panel (narrow, full height)
    pub fn side() -> Self {
        Self::new(240.0, 0.0) // Height fills parent
            .with_color(Color::SURFACE_1)
    }

    /// Properties panel (right side, medium width)
    pub fn properties() -> Self {
        Self::new(280.0, 0.0)
            .with_color(Color::SURFACE_1)
    }

    /// Floating panel (elevated)
    pub fn floating(width: f32, height: f32) -> Self {
        Self::new(width, height)
            .with_color(Color::SURFACE_2)
            .with_depth(Depth::OVERLAY)
    }
}

impl Default for Panel {
    fn default() -> Self {
        Self::new(200.0, 200.0)
    }
}
