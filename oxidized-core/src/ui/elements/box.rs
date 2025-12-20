//! Box - a rectangular visual region

use crate::primitives::{Color, Depth, Opacity, Size};

/// Box - a rectangular visual region
///
/// Composed from: Color + Opacity + Size + Depth
/// The fundamental container element.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Box {
    /// Background color
    pub color: Color,
    /// Box opacity
    pub opacity: Opacity,
    /// Dimensions
    pub size: Size,
    /// Z-order
    pub depth: Depth,
}

impl Box {
    pub fn new(size: Size) -> Self {
        Self {
            color: Color::SURFACE_1,
            opacity: Opacity::new(1.0),
            size,
            depth: Depth::CONTENT,
        }
    }

    pub fn with_color(mut self, color: Color) -> Self {
        self.color = color;
        self
    }

    pub fn with_opacity(mut self, opacity: Opacity) -> Self {
        self.opacity = opacity;
        self
    }

    pub fn with_size(mut self, size: Size) -> Self {
        self.size = size;
        self
    }

    pub fn with_depth(mut self, depth: Depth) -> Self {
        self.depth = depth;
        self
    }

    /// Create a panel box (standard container)
    pub fn panel(width: f32, height: f32) -> Self {
        Self::new(Size::new(width, height))
            .with_color(Color::SURFACE_2)
            .with_depth(Depth::PANEL)
    }

    /// Create a toolbar box
    pub fn toolbar(width: f32, height: f32) -> Self {
        Self::new(Size::new(width, height))
            .with_color(Color::SURFACE_1)
            .with_depth(Depth::TOOLBAR)
    }

    /// Create a modal backdrop
    pub fn modal_backdrop() -> Self {
        Self::new(Size::new(0.0, 0.0)) // Full screen, size handled by layout
            .with_color(Color::BLACK)
            .with_opacity(Opacity::new(0.6))
            .with_depth(Depth::OVERLAY)
    }

    /// Create an invisible box (for layout purposes)
    pub fn invisible(width: f32, height: f32) -> Self {
        Self::new(Size::new(width, height))
            .with_opacity(Opacity::new(0.0))
    }
}

impl Default for Box {
    fn default() -> Self {
        Self::new(Size::default())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn box_builder_pattern() {
        let panel = Box::panel(200.0, 400.0);
        assert_eq!(panel.size.width, 200.0);
        assert_eq!(panel.color, Color::SURFACE_2);
        assert_eq!(panel.depth, Depth::PANEL);
    }
}
