//! Brush - painting tool composed from primitives

use crate::ui::elements::Spacer;
use crate::primitives::{Color, Hardness, Opacity, Quantity, Shape, Size};

/// Brush - painting tool composed from primitives
///
/// Composed from: Color + Opacity + Hardness + Size + Shape + Quantity(flow)
/// This is the compositional representation; brush dynamics and stroke
/// generation are handled by oxidized-core::brush operations.
#[derive(Debug, Clone, PartialEq)]
pub struct Brush {
    /// Brush color
    pub color: Color,
    /// Overall opacity
    pub opacity: Opacity,
    /// Edge hardness
    pub hardness: Hardness,
    /// Brush size (diameter)
    pub size: Size,
    /// Brush tip shape
    pub shape: Shape,
    /// Flow rate (quantity per stroke)
    pub flow: Quantity,
    /// Spacing between dabs (as factor of size)
    pub spacing: Spacer,
}

impl Brush {
    pub fn new() -> Self {
        Self {
            color: Color::BLACK,
            opacity: Opacity::new(1.0),
            hardness: Hardness::new(0.5),
            size: Size::square(20.0),
            shape: Shape::Circle,
            flow: Quantity::new(100),
            spacing: Spacer::invisible(0.25, 0.0), // 25% of size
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

    pub fn with_hardness(mut self, hardness: Hardness) -> Self {
        self.hardness = hardness;
        self
    }

    pub fn with_size(mut self, diameter: f32) -> Self {
        self.size = Size::square(diameter);
        self
    }

    pub fn with_shape(mut self, shape: Shape) -> Self {
        self.shape = shape;
        self
    }

    pub fn with_flow(mut self, flow: u32) -> Self {
        self.flow = Quantity::new(flow);
        self
    }

    /// Soft round brush
    pub fn soft_round(diameter: f32) -> Self {
        Self::new()
            .with_size(diameter)
            .with_shape(Shape::Circle)
            .with_hardness(Hardness::new(0.0))
    }

    /// Hard round brush
    pub fn hard_round(diameter: f32) -> Self {
        Self::new()
            .with_size(diameter)
            .with_shape(Shape::Circle)
            .with_hardness(Hardness::new(1.0))
    }

    /// Eraser brush (white, hard)
    pub fn eraser(diameter: f32) -> Self {
        Self::new()
            .with_size(diameter)
            .with_color(Color::WHITE)
            .with_hardness(Hardness::new(1.0))
    }

    /// Airbrush (soft, low flow)
    pub fn airbrush(diameter: f32) -> Self {
        Self::new()
            .with_size(diameter)
            .with_hardness(Hardness::new(0.25))
            .with_flow(30)
            .with_opacity(Opacity::new(0.3))
    }
}

impl Default for Brush {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn brush_composition() {
        let brush = Brush::soft_round(40.0)
            .with_color(Color::RED)
            .with_opacity(Opacity::new(0.8));

        assert_eq!(brush.size.width, 40.0);
        assert!(brush.hardness.is_soft());
        assert_eq!(brush.color, Color::RED);
    }

    #[test]
    fn brush_presets() {
        let soft = Brush::soft_round(20.0);
        assert!(soft.hardness.is_soft());

        let hard = Brush::hard_round(20.0);
        assert!(hard.hardness.is_hard());

        let airbrush = Brush::airbrush(30.0);
        assert!(airbrush.flow.value() < 50);
    }
}
