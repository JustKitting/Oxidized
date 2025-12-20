//! Brush and stroke types for oxidized-core.
//!
//! Pure data structures for representing brush settings and stroke data.
//! Composed from primitives: Size, Hardness, Opacity, Color, Shape, Quantity, Offset

pub mod ops;
pub mod adjustments;
pub mod painting;
pub mod presets;

use crate::coords::BufferPos;
use crate::primitives::{Size, Hardness, Opacity, Color, Shape, Quantity, Offset};

/// Brush dynamics settings for pressure/velocity sensitivity
#[derive(Debug, Clone)]
pub struct BrushDynamics {
    pub pressure_sensitivity: Opacity,
    pub velocity_sensitivity: Opacity,
    pub tilt_sensitivity: Opacity,
}

impl Default for BrushDynamics {
    fn default() -> Self {
        Self {
            pressure_sensitivity: Opacity::new(0.7),
            velocity_sensitivity: Opacity::new(0.5),
            tilt_sensitivity: Opacity::new(0.3),
        }
    }
}

/// Brush settings for painting operations.
///
/// Composed from primitives: Size + Hardness + Opacity + Color + Shape + Quantity
#[derive(Debug, Clone)]
pub struct Brush {
    pub size: Size,
    pub hardness: Hardness,
    pub opacity: Opacity,
    pub spacing: Quantity,
    pub color: Color,
    pub shape: Shape,
    pub dynamics: BrushDynamics,
}

impl Default for Brush {
    fn default() -> Self {
        Self {
            size: Size::square(10.0),
            hardness: Hardness::new(0.8),
            opacity: Opacity::new(1.0),
            spacing: Quantity::new(10), // 10% spacing
            color: Color::BLACK,
            shape: Shape::Circle,
            dynamics: BrushDynamics::default(),
        }
    }
}

// Implement Accessor traits for Brush (Algebra-based property access)
use crate::accessor::{
    Accessor, HasProperty,
    WidthProp, HeightProp, OpacityProp, HardnessProp,
};

impl Accessor<WidthProp, Brush, f32> for Brush {
    fn get(lens: &Brush) -> f32 { lens.size.width }
    fn set(lens: &mut Brush, value: f32) { lens.size.width = value; }
}
impl HasProperty<WidthProp> for Brush {}

impl Accessor<HeightProp, Brush, f32> for Brush {
    fn get(lens: &Brush) -> f32 { lens.size.height }
    fn set(lens: &mut Brush, value: f32) { lens.size.height = value; }
}
impl HasProperty<HeightProp> for Brush {}

impl Accessor<OpacityProp, Brush, f64> for Brush {
    fn get(lens: &Brush) -> f64 { lens.opacity.value() }
    fn set(lens: &mut Brush, value: f64) { lens.opacity = Opacity::new(value); }
}
impl HasProperty<OpacityProp> for Brush {}

impl Accessor<HardnessProp, Brush, f64> for Brush {
    fn get(lens: &Brush) -> f64 { lens.hardness.value() }
    fn set(lens: &mut Brush, value: f64) { lens.hardness = Hardness::new(value); }
}
impl HasProperty<HardnessProp> for Brush {}

// Color accessors - Color internally uses f64 (0.0-1.0)
impl Accessor<crate::accessor::RedProp, Brush, f64> for Brush {
    fn get(lens: &Brush) -> f64 { lens.color.r() }
    fn set(lens: &mut Brush, value: f64) {
        let c = lens.color;
        lens.color = Color::rgba(value, c.g(), c.b(), c.a());
    }
}
impl HasProperty<crate::accessor::RedProp> for Brush {}

impl Accessor<crate::accessor::GreenProp, Brush, f64> for Brush {
    fn get(lens: &Brush) -> f64 { lens.color.g() }
    fn set(lens: &mut Brush, value: f64) {
        let c = lens.color;
        lens.color = Color::rgba(c.r(), value, c.b(), c.a());
    }
}
impl HasProperty<crate::accessor::GreenProp> for Brush {}

impl Accessor<crate::accessor::BlueProp, Brush, f64> for Brush {
    fn get(lens: &Brush) -> f64 { lens.color.b() }
    fn set(lens: &mut Brush, value: f64) {
        let c = lens.color;
        lens.color = Color::rgba(c.r(), c.g(), value, c.a());
    }
}
impl HasProperty<crate::accessor::BlueProp> for Brush {}

impl Accessor<crate::accessor::AlphaProp, Brush, f64> for Brush {
    fn get(lens: &Brush) -> f64 { lens.color.a() }
    fn set(lens: &mut Brush, value: f64) {
        let c = lens.color;
        lens.color = Color::rgba(c.r(), c.g(), c.b(), value);
    }
}
impl HasProperty<crate::accessor::AlphaProp> for Brush {}

impl Brush {
    /// Create a new brush with the given size and color
    pub fn new(size: f32, color: [u8; 4]) -> Self {
        Self {
            size: Size::square(size),
            color: Color::from_rgba(color[0], color[1], color[2], color[3]),
            ..Default::default()
        }
    }

    /// Set the brush size
    pub fn with_size(mut self, size: f32) -> Self {
        self.size = Size::square(size);
        self
    }

    /// Set the brush hardness (0.0 = soft edge, 1.0 = hard edge)
    pub fn with_hardness(mut self, hardness: f64) -> Self {
        self.hardness = Hardness::new(hardness);
        self
    }

    /// Set the brush opacity (0.0 = transparent, 1.0 = opaque)
    pub fn with_opacity(mut self, opacity: f64) -> Self {
        self.opacity = Opacity::new(opacity);
        self
    }

    /// Set the brush spacing (percentage of brush size between stamps)
    pub fn with_spacing(mut self, spacing: f32) -> Self {
        self.spacing = Quantity::new((spacing * 100.0) as u32);
        self
    }

    /// Set the brush color
    pub fn with_color(mut self, color: [u8; 4]) -> Self {
        self.color = Color::from_rgba(color[0], color[1], color[2], color[3]);
        self
    }

    /// Set the brush shape
    pub fn with_shape(mut self, shape: Shape) -> Self {
        self.shape = shape;
        self
    }

    /// Get spacing as fraction (for compatibility)
    pub fn spacing_fraction(&self) -> f32 {
        self.spacing.value() as f32 / 100.0
    }
}

/// A single point in a stroke with tablet input data
/// Uses Offset for position
#[derive(Debug, Clone)]
pub struct StrokePoint {
    pub position: Offset,
    pub pressure: Opacity,
    pub velocity: f32,
    pub tilt: Offset,
}

impl StrokePoint {
    /// Create a new stroke point
    pub fn new(x: f32, y: f32) -> Self {
        Self {
            position: Offset::new(x as f64, y as f64),
            pressure: Opacity::new(1.0),
            velocity: 0.0,
            tilt: Offset::ZERO,
        }
    }

    /// Accessors for compatibility
    pub fn x(&self) -> f32 { self.position.x as f32 }
    pub fn y(&self) -> f32 { self.position.y as f32 }

    /// Set pressure (0.0 to 1.0)
    pub fn with_pressure(mut self, pressure: f64) -> Self {
        self.pressure = Opacity::new(pressure);
        self
    }

    /// Set velocity
    pub fn with_velocity(mut self, velocity: f32) -> Self {
        self.velocity = velocity;
        self
    }

    /// Convert to buffer position (truncates to integer coordinates)
    pub fn to_buffer_pos(&self) -> BufferPos {
        BufferPos::new(self.position.x.max(0.0) as u32, self.position.y.max(0.0) as u32)
    }

    /// Distance to another point
    pub fn distance_to(&self, other: &StrokePoint) -> f32 {
        self.position.distance(&other.position) as f32
    }
}

/// A complete stroke consisting of multiple points
#[derive(Debug, Clone)]
pub struct Stroke {
    pub points: Vec<StrokePoint>,
    pub brush: Brush,
    pub layer_index: usize,
    pub timestamp: std::time::SystemTime,
}

impl Stroke {
    /// Create a new stroke with the given brush
    pub fn new(brush: Brush, layer_index: usize) -> Self {
        Self {
            points: Vec::new(),
            brush,
            layer_index,
            timestamp: std::time::SystemTime::now(),
        }
    }

    /// Add a point to the stroke
    pub fn add_point(&mut self, point: StrokePoint) {
        self.points.push(point);
    }

    /// Add a point and return self for chaining (builder pattern)
    pub fn with_point(mut self, point: StrokePoint) -> Self {
        self.points.push(point);
        self
    }

    /// Check if the stroke is empty
    pub fn is_empty(&self) -> bool {
        self.points.is_empty()
    }

    /// Get the number of points
    pub fn len(&self) -> usize {
        self.points.len()
    }

    /// Get the bounding box of the stroke (min_x, min_y, max_x, max_y)
    pub fn bounding_box(&self) -> Option<(f32, f32, f32, f32)> {
        if self.points.is_empty() {
            return None;
        }

        let radius = self.brush.size.width / 2.0;
        let mut min_x = f32::MAX;
        let mut min_y = f32::MAX;
        let mut max_x = f32::MIN;
        let mut max_y = f32::MIN;

        for point in &self.points {
            min_x = min_x.min(point.x() - radius);
            min_y = min_y.min(point.y() - radius);
            max_x = max_x.max(point.x() + radius);
            max_y = max_y.max(point.y() + radius);
        }

        Some((min_x, min_y, max_x, max_y))
    }
}

/// Calculate brush intensity at a given distance from center.
///
/// This is a pure function used by brush rendering.
pub fn calculate_brush_intensity(distance: f32, radius: f32, hardness: f32, pressure: f32) -> f32 {
    if distance >= radius {
        return 0.0;
    }

    let normalized_distance = distance / radius;
    let falloff = if hardness >= 1.0 {
        0.0
    } else {
        ((1.0 - normalized_distance) / (1.0 - hardness)).powf(2.0)
    };

    let base_intensity = if normalized_distance <= hardness {
        1.0
    } else {
        falloff
    };

    base_intensity * pressure
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_brush_default() {
        let brush = Brush::default();
        assert_eq!(brush.size.width, 10.0);
        assert_eq!(brush.hardness.value(), 0.8);
    }

    #[test]
    fn test_brush_builder() {
        let brush = Brush::default()
            .with_size(20.0)
            .with_hardness(0.5)
            .with_color([255, 0, 0, 255]);

        assert_eq!(brush.size.width, 20.0);
        assert_eq!(brush.hardness.value(), 0.5);
    }

    #[test]
    fn test_stroke_point_distance() {
        let p1 = StrokePoint::new(0.0, 0.0);
        let p2 = StrokePoint::new(3.0, 4.0);
        assert!((p1.distance_to(&p2) - 5.0).abs() < 0.001);
    }

    #[test]
    fn test_stroke_bounding_box() {
        let brush = Brush::default().with_size(10.0); // radius = 5
        let mut stroke = Stroke::new(brush, 0);
        stroke.add_point(StrokePoint::new(10.0, 10.0));
        stroke.add_point(StrokePoint::new(20.0, 20.0));

        let bbox = stroke.bounding_box().unwrap();
        assert_eq!(bbox.0, 5.0);  // min_x = 10 - 5
        assert_eq!(bbox.1, 5.0);  // min_y = 10 - 5
        assert_eq!(bbox.2, 25.0); // max_x = 20 + 5
        assert_eq!(bbox.3, 25.0); // max_y = 20 + 5
    }

    #[test]
    fn test_brush_intensity() {
        // At center
        let intensity = calculate_brush_intensity(0.0, 10.0, 0.8, 1.0);
        assert_eq!(intensity, 1.0);

        // Outside radius
        let intensity = calculate_brush_intensity(15.0, 10.0, 0.8, 1.0);
        assert_eq!(intensity, 0.0);

        // Half pressure
        let intensity = calculate_brush_intensity(0.0, 10.0, 0.8, 0.5);
        assert_eq!(intensity, 0.5);
    }
}
