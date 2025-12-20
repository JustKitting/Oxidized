//! Canvas - the main document state for editing
//!
//! Canvas is a pure composition of primitives. It holds:
//! - Size (buffer dimensions - the actual image)
//! - Angle (view rotation)
//! - Offset (pan position)
//! - Group (root group containing layers and nested groups)
//!
//! Zoom is NOT stored here - it's derived from the ratio of display size
//! to buffer size. The Bevy layer handles window dimensions and computes
//! the effective zoom via HasSize::scale().
//!
//! Operations on these components should use the primitives directly.
//! Canvas is a discrete entity (noun), not an operation container.

use crate::image::buffer::Group;
use crate::primitives::{Size, Angle, Offset};

/// The main canvas/document state
///
/// A pure composition: Size + Angle + Offset + Group
/// (Zoom is derived from display_size / buffer_size in the Bevy layer)
#[derive(Debug, Clone)]
pub struct Canvas {
    /// Buffer size (the actual image dimensions)
    pub size: Size,
    /// Current rotation angle
    pub rotation: Angle,
    /// Pan offset
    pub pan: Offset,
    /// Root group containing all layers and nested groups
    pub group: Group,
}

impl Canvas {
    /// Create a new empty canvas with the given size
    pub fn new(width: u32, height: u32) -> Self {
        Self {
            size: Size::new(width as f32, height as f32),
            rotation: Angle::ZERO,
            pan: Offset::ZERO,
            group: Group::root(),
        }
    }
}

impl Default for Canvas {
    fn default() -> Self {
        Self::new(1024, 1024)
    }
}

// Implement Accessor traits for Canvas (Algebra-based property access)
use crate::accessor::{
    Accessor, HasProperty,
    WidthProp, HeightProp, RotationProp, OffsetXProp, OffsetYProp,
};

impl Accessor<WidthProp, Canvas, f32> for Canvas {
    fn get(lens: &Canvas) -> f32 { lens.size.width }
    fn set(lens: &mut Canvas, value: f32) { lens.size.width = value; }
}
impl HasProperty<WidthProp> for Canvas {}

impl Accessor<HeightProp, Canvas, f32> for Canvas {
    fn get(lens: &Canvas) -> f32 { lens.size.height }
    fn set(lens: &mut Canvas, value: f32) { lens.size.height = value; }
}
impl HasProperty<HeightProp> for Canvas {}

impl Accessor<RotationProp, Canvas, f64> for Canvas {
    fn get(lens: &Canvas) -> f64 { lens.rotation.degrees() }
    fn set(lens: &mut Canvas, value: f64) { lens.rotation = Angle::from_degrees(value); }
}
impl HasProperty<RotationProp> for Canvas {}

impl Accessor<OffsetXProp, Canvas, f64> for Canvas {
    fn get(lens: &Canvas) -> f64 { lens.pan.x }
    fn set(lens: &mut Canvas, value: f64) { lens.pan.x = value; }
}
impl HasProperty<OffsetXProp> for Canvas {}

impl Accessor<OffsetYProp, Canvas, f64> for Canvas {
    fn get(lens: &Canvas) -> f64 { lens.pan.y }
    fn set(lens: &mut Canvas, value: f64) { lens.pan.y = value; }
}
impl HasProperty<OffsetYProp> for Canvas {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_canvas_creation() {
        let canvas = Canvas::new(800, 600);
        assert_eq!(canvas.size.width, 800.0);
        assert_eq!(canvas.size.height, 600.0);
        assert_eq!(canvas.group.layer_count(), 0);
    }

    #[test]
    fn test_canvas_default() {
        let canvas = Canvas::default();
        assert_eq!(canvas.size.width, 1024.0);
        assert_eq!(canvas.size.height, 1024.0);
    }

    #[test]
    fn test_canvas_primitives_compose() {
        let mut canvas = Canvas::new(100, 100);

        // Use primitives directly - zoom via HasSize::scale()
        canvas.size = canvas.size.scale(1.25); // "zoom in" = scale up display
        canvas.rotation = canvas.rotation.rotate(Angle::from_degrees(45.0));
        canvas.pan = canvas.pan.translate(10.0, 20.0);

        assert!(canvas.size.width > 100.0);
        assert!(canvas.rotation.degrees() > 0.0);
        assert_eq!(canvas.pan.x, 10.0);
    }
}
