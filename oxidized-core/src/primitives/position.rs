//! Position Constraints - Declarative UI positioning
//!
//! Position constraints define how UI elements are positioned relative to
//! their container or screen. This enables responsive layouts without
//! manual pixel calculations.

#[cfg(feature = "reflect")]
use bevy_reflect::Reflect;

/// A constraint value that can be absolute (pixels) or relative (percentage)
#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "reflect", derive(Reflect))]
pub enum ConstraintVal {
    /// Fixed pixel value
    Px(f32),
    /// Percentage of container (0.0 to 1.0)
    Percent(f32),
    /// Center in container
    Center,
    /// Auto (use default or computed value)
    Auto,
}

impl Default for ConstraintVal {
    fn default() -> Self {
        Self::Px(0.0)
    }
}

impl ConstraintVal {
    /// Create a zero pixel value
    pub fn zero() -> Self {
        Self::Px(0.0)
    }

    /// Create a pixel value
    pub fn px(v: f32) -> Self {
        Self::Px(v)
    }

    /// Create a percentage value (0-100 scale, will be normalized)
    pub fn percent(v: f32) -> Self {
        Self::Percent(v / 100.0)
    }

    /// Create a normalized percentage value (0.0-1.0 scale)
    pub fn fraction(v: f32) -> Self {
        Self::Percent(v)
    }

    /// Resolve the value given a container size
    pub fn resolve(&self, container_size: f32) -> f32 {
        match self {
            Self::Px(v) => *v,
            Self::Percent(p) => container_size * p,
            Self::Center => container_size / 2.0,
            Self::Auto => 0.0,
        }
    }

    /// Check if this is an auto value
    pub fn is_auto(&self) -> bool {
        matches!(self, Self::Auto)
    }
}

/// Anchor point for positioning (which point of the element aligns to the constraint)
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[cfg_attr(feature = "reflect", derive(Reflect))]
pub enum PositionAnchor {
    /// Top-left corner
    #[default]
    TopLeft,
    /// Top edge center
    TopCenter,
    /// Top-right corner
    TopRight,
    /// Left edge center
    CenterLeft,
    /// Center of element
    Center,
    /// Right edge center
    CenterRight,
    /// Bottom-left corner
    BottomLeft,
    /// Bottom edge center
    BottomCenter,
    /// Bottom-right corner
    BottomRight,
}

impl PositionAnchor {
    /// Get the offset multipliers for this anchor (0.0 = start, 0.5 = center, 1.0 = end)
    pub fn offset_factors(&self) -> (f32, f32) {
        match self {
            Self::TopLeft => (0.0, 0.0),
            Self::TopCenter => (0.5, 0.0),
            Self::TopRight => (1.0, 0.0),
            Self::CenterLeft => (0.0, 0.5),
            Self::Center => (0.5, 0.5),
            Self::CenterRight => (1.0, 0.5),
            Self::BottomLeft => (0.0, 1.0),
            Self::BottomCenter => (0.5, 1.0),
            Self::BottomRight => (1.0, 1.0),
        }
    }

    /// Apply anchor offset to a position given element size
    pub fn apply_offset(&self, x: f32, y: f32, width: f32, height: f32) -> (f32, f32) {
        let (fx, fy) = self.offset_factors();
        (x - width * fx, y - height * fy)
    }
}

/// Position constraint for UI elements
///
/// Defines how an element is positioned within its container.
/// The anchor determines which point of the element aligns with the x/y position.
///
/// Note: Size is intentionally NOT part of position constraints - it belongs
/// to the `HasSize` trait. Position and size are orthogonal atoms that compose
/// independently in the lens system.
#[derive(Debug, Clone, PartialEq, Default)]
#[cfg_attr(feature = "reflect", derive(Reflect))]
pub struct PositionConstraint {
    /// X position constraint
    pub x: ConstraintVal,
    /// Y position constraint
    pub y: ConstraintVal,
    /// Which point of the element the position refers to
    pub anchor: PositionAnchor,
}

impl PositionConstraint {
    /// Create a new position constraint
    pub fn new(x: ConstraintVal, y: ConstraintVal) -> Self {
        Self {
            x,
            y,
            anchor: PositionAnchor::TopLeft,
        }
    }

    /// Create a position at fixed pixel coordinates
    pub fn at(x: f32, y: f32) -> Self {
        Self::new(ConstraintVal::Px(x), ConstraintVal::Px(y))
    }

    /// Create a centered position
    pub fn centered() -> Self {
        Self {
            x: ConstraintVal::Center,
            y: ConstraintVal::Center,
            anchor: PositionAnchor::Center,
        }
    }

    /// Set the anchor point
    pub fn with_anchor(mut self, anchor: PositionAnchor) -> Self {
        self.anchor = anchor;
        self
    }

    /// Resolve position given container dimensions and element size
    /// Element size comes from the HasSize trait, not from this constraint
    pub fn resolve(&self, container_width: f32, container_height: f32, elem_width: f32, elem_height: f32) -> (f32, f32) {
        let x = self.x.resolve(container_width);
        let y = self.y.resolve(container_height);
        self.anchor.apply_offset(x, y, elem_width, elem_height)
    }
}

/// Behavior trait for types with position constraints
pub trait HasConstrainedPosition {
    fn position_constraint(&self) -> &PositionConstraint;
    fn set_position_constraint(&mut self, c: PositionConstraint);

    /// Resolve position given container size and element size
    fn resolved_position(&self, container_width: f32, container_height: f32) -> (f32, f32) {
        // Default element size of 0 - override if element has known size
        self.position_constraint().resolve(container_width, container_height, 0.0, 0.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn constraint_val_resolve() {
        assert_eq!(ConstraintVal::Px(50.0).resolve(100.0), 50.0);
        assert_eq!(ConstraintVal::Percent(0.5).resolve(100.0), 50.0);
        assert_eq!(ConstraintVal::Center.resolve(100.0), 50.0);
    }

    #[test]
    fn position_anchor_offset() {
        // Top-left: no offset
        let (x, y) = PositionAnchor::TopLeft.apply_offset(100.0, 100.0, 50.0, 30.0);
        assert_eq!((x, y), (100.0, 100.0));

        // Center: offset by half size
        let (x, y) = PositionAnchor::Center.apply_offset(100.0, 100.0, 50.0, 30.0);
        assert_eq!((x, y), (75.0, 85.0));

        // Bottom-right: offset by full size
        let (x, y) = PositionAnchor::BottomRight.apply_offset(100.0, 100.0, 50.0, 30.0);
        assert_eq!((x, y), (50.0, 70.0));
    }

    #[test]
    fn position_constraint_resolve() {
        let constraint = PositionConstraint::at(100.0, 200.0);
        let (x, y) = constraint.resolve(800.0, 600.0, 50.0, 30.0);
        assert_eq!((x, y), (100.0, 200.0));

        let centered = PositionConstraint::centered();
        let (x, y) = centered.resolve(800.0, 600.0, 100.0, 50.0);
        assert_eq!((x, y), (350.0, 275.0)); // 400 - 50, 300 - 25
    }
}
