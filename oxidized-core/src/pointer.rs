//! Pointer - represents a pointing device (mouse, stylus, touch)
//!
//! The pointer is an entity composed of offset (position) and pressed state.
//! Uses standard OffsetX/OffsetY props for position.

use crate::accessor::{Accessor, HasProperty, OffsetXProp, OffsetYProp, PressedProp};
use crate::primitives::Offset;

/// A pointing device state
///
/// Contains position (as Offset) and button state. Can represent mouse, stylus, or touch.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Pointer {
    /// Position in world coordinates
    pub offset: Offset,
    /// Primary button pressed (left mouse, stylus tip, touch contact)
    pub pressed: bool,
}

impl Pointer {
    /// Create a new pointer at origin
    pub fn new() -> Self {
        Self::default()
    }

    /// Create a pointer at a specific position
    pub fn at(x: f64, y: f64) -> Self {
        Self {
            offset: Offset::new(x, y),
            pressed: false,
        }
    }

    /// Get X position
    pub fn x(&self) -> f64 {
        self.offset.x
    }

    /// Get Y position
    pub fn y(&self) -> f64 {
        self.offset.y
    }

    /// Update position
    pub fn set_position(&mut self, x: f64, y: f64) {
        self.offset.x = x;
        self.offset.y = y;
    }

    /// Check if pointer is within rectangular bounds (center + size)
    pub fn in_bounds(&self, center_x: f64, center_y: f64, width: f64, height: f64) -> bool {
        let half_w = width / 2.0;
        let half_h = height / 2.0;
        self.offset.x >= center_x - half_w
            && self.offset.x <= center_x + half_w
            && self.offset.y >= center_y - half_h
            && self.offset.y <= center_y + half_h
    }
}

// =============================================================================
// Accessor Implementations - reuse OffsetX/OffsetY props
// =============================================================================

impl Accessor<OffsetXProp, Pointer, f64> for Pointer {
    fn get(ptr: &Pointer) -> f64 {
        ptr.offset.x
    }
    fn set(ptr: &mut Pointer, value: f64) {
        ptr.offset.x = value;
    }
}
impl HasProperty<OffsetXProp> for Pointer {}

impl Accessor<OffsetYProp, Pointer, f64> for Pointer {
    fn get(ptr: &Pointer) -> f64 {
        ptr.offset.y
    }
    fn set(ptr: &mut Pointer, value: f64) {
        ptr.offset.y = value;
    }
}
impl HasProperty<OffsetYProp> for Pointer {}

impl Accessor<PressedProp, Pointer, bool> for Pointer {
    fn get(ptr: &Pointer) -> bool {
        ptr.pressed
    }
    fn set(ptr: &mut Pointer, value: bool) {
        ptr.pressed = value;
    }
}
impl HasProperty<PressedProp> for Pointer {}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::algebra::{Add, Toggle};

    #[test]
    fn test_pointer_accessors() {
        let mut ptr = Pointer::at(100.0, 200.0);

        assert_eq!(<Pointer as Accessor<OffsetXProp, Pointer, f64>>::get(&ptr), 100.0);
        assert_eq!(<Pointer as Accessor<OffsetYProp, Pointer, f64>>::get(&ptr), 200.0);

        <Pointer as Accessor<OffsetXProp, Pointer, f64>>::map(&mut ptr, Add(10.0));
        assert_eq!(ptr.x(), 110.0);
    }

    #[test]
    fn test_pointer_pressed() {
        let mut ptr = Pointer::new();
        assert!(!ptr.pressed);

        <Pointer as Accessor<PressedProp, Pointer, bool>>::map(&mut ptr, Toggle);
        assert!(ptr.pressed);
    }

    #[test]
    fn test_in_bounds() {
        let ptr = Pointer::at(100.0, 100.0);

        // Pointer at center of box
        assert!(ptr.in_bounds(100.0, 100.0, 50.0, 50.0));

        // Pointer outside
        assert!(!ptr.in_bounds(200.0, 200.0, 50.0, 50.0));
    }
}
