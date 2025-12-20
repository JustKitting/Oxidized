//! Generic 2D transform system.
//!
//! Transforms are universal operations that can apply to:
//! - Points and coordinates
//! - Images and buffers
//! - Layers (position, scale, rotation)
//! - Selections and regions
//! - Brush stamps
//! - UI elements
//!
//! Uses primitives: Offset for points, Size for dimensions, Angle for rotation
//! The core primitive is Transform2D which wraps glam::Affine2.

use glam::{Affine2, Vec2};
use std::ops::Mul;
use crate::primitives::{Offset, Size, Angle};

/// A 2D rectangle (origin + size) using primitives
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rect2D {
    pub origin: Offset,
    pub size: Size,
}

impl Rect2D {
    pub fn new(x: f64, y: f64, width: f32, height: f32) -> Self {
        Self {
            origin: Offset::new(x, y),
            size: Size::new(width, height),
        }
    }

    pub fn from_points(p1: Offset, p2: Offset) -> Self {
        let x = p1.x.min(p2.x);
        let y = p1.y.min(p2.y);
        let width = (p1.x - p2.x).abs() as f32;
        let height = (p1.y - p2.y).abs() as f32;
        Self::new(x, y, width, height)
    }

    /// Check if point is inside
    pub fn contains(&self, point: Offset) -> bool {
        point.x >= self.origin.x
            && point.x <= self.origin.x + self.size.width as f64
            && point.y >= self.origin.y
            && point.y <= self.origin.y + self.size.height as f64
    }

    /// Get center point
    pub fn center(&self) -> Offset {
        Offset::new(
            self.origin.x + self.size.width as f64 / 2.0,
            self.origin.y + self.size.height as f64 / 2.0,
        )
    }

    /// Get the four corners
    pub fn corners(&self) -> [Offset; 4] {
        [
            self.origin,
            Offset::new(self.origin.x + self.size.width as f64, self.origin.y),
            Offset::new(self.origin.x + self.size.width as f64, self.origin.y + self.size.height as f64),
            Offset::new(self.origin.x, self.origin.y + self.size.height as f64),
        ]
    }

    /// Get bounding box after applying a transform
    pub fn bounds_after_transform(&self, transform: &Transform2D) -> Self {
        let corners = self.corners();
        let transformed: Vec<Offset> = corners.iter().map(|p| transform.apply_point(*p)).collect();

        let min_x = transformed.iter().map(|p| p.x).fold(f64::INFINITY, f64::min);
        let max_x = transformed.iter().map(|p| p.x).fold(f64::NEG_INFINITY, f64::max);
        let min_y = transformed.iter().map(|p| p.y).fold(f64::INFINITY, f64::min);
        let max_y = transformed.iter().map(|p| p.y).fold(f64::NEG_INFINITY, f64::max);

        Self::new(min_x, min_y, (max_x - min_x) as f32, (max_y - min_y) as f32)
    }
}

/// A 2D affine transformation.
///
/// Internally wraps glam::Affine2 for reliable matrix operations.
/// Can represent any combination of:
/// - Translation (tx, ty)
/// - Rotation
/// - Scale
/// - Shear
/// - Flip
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Transform2D {
    inner: Affine2,
}

impl Default for Transform2D {
    fn default() -> Self {
        Self::IDENTITY
    }
}

impl Transform2D {
    /// Identity transform (no change)
    pub const IDENTITY: Transform2D = Transform2D {
        inner: Affine2::IDENTITY,
    };

    /// Create from raw matrix elements [a, b, c, d, tx, ty]
    /// Layout:
    /// | a  b  tx |
    /// | c  d  ty |
    /// | 0  0  1  |
    pub fn new(a: f32, b: f32, c: f32, d: f32, tx: f32, ty: f32) -> Self {
        Self {
            inner: Affine2::from_cols_array(&[a, c, b, d, tx, ty]),
        }
    }

    /// Create a translation transform
    pub fn translate(tx: f32, ty: f32) -> Self {
        Self {
            inner: Affine2::from_translation(Vec2::new(tx, ty)),
        }
    }

    /// Create a scale transform (uniform)
    pub fn scale(factor: f32) -> Self {
        Self {
            inner: Affine2::from_scale(Vec2::new(factor, factor)),
        }
    }

    /// Create a non-uniform scale transform
    pub fn scale_xy(sx: f32, sy: f32) -> Self {
        Self {
            inner: Affine2::from_scale(Vec2::new(sx, sy)),
        }
    }

    /// Create a rotation transform from Angle primitive
    pub fn rotate(angle: Angle) -> Self {
        Self {
            inner: Affine2::from_angle(angle.radians() as f32),
        }
    }

    /// Create a rotation transform (angle in radians)
    pub fn rotate_radians(radians: f32) -> Self {
        Self {
            inner: Affine2::from_angle(radians),
        }
    }

    /// Create a shear transform
    pub fn shear(shx: f32, shy: f32) -> Self {
        Self::new(1.0, shx, shy, 1.0, 0.0, 0.0)
    }

    /// Create a horizontal flip
    pub fn flip_horizontal() -> Self {
        Self {
            inner: Affine2::from_scale(Vec2::new(-1.0, 1.0)),
        }
    }

    /// Create a vertical flip
    pub fn flip_vertical() -> Self {
        Self {
            inner: Affine2::from_scale(Vec2::new(1.0, -1.0)),
        }
    }

    /// Create a transform that scales and translates to fit src into dst
    pub fn fit(src: Rect2D, dst: Rect2D) -> Self {
        let sx = dst.size.width / src.size.width;
        let sy = dst.size.height / src.size.height;
        let tx = dst.origin.x as f32 - src.origin.x as f32 * sx;
        let ty = dst.origin.y as f32 - src.origin.y as f32 * sy;
        Self::new(sx, 0.0, 0.0, sy, tx, ty)
    }

    /// Compose with another transform: first apply self, then apply other
    pub fn then(&self, other: &Transform2D) -> Self {
        Self {
            inner: other.inner * self.inner,
        }
    }

    /// Apply translation after this transform
    pub fn translated(&self, tx: f32, ty: f32) -> Self {
        self.then(&Transform2D::translate(tx, ty))
    }

    /// Apply scale after this transform
    pub fn scaled(&self, factor: f32) -> Self {
        self.then(&Transform2D::scale(factor))
    }

    /// Apply rotation after this transform
    pub fn rotated(&self, angle: Angle) -> Self {
        self.then(&Transform2D::rotate(angle))
    }

    /// Compute the inverse transform (if it exists)
    pub fn inverse(&self) -> Option<Self> {
        let det = self.inner.matrix2.determinant();
        if det.abs() < 0.0001 {
            return None;
        }
        Some(Self {
            inner: self.inner.inverse(),
        })
    }

    /// Apply this transform to an Offset point
    pub fn apply_point(&self, point: Offset) -> Offset {
        let v = self.inner.transform_point2(Vec2::new(point.x as f32, point.y as f32));
        Offset::new(v.x as f64, v.y as f64)
    }

    /// Apply this transform to a Size (ignores translation)
    pub fn apply_size(&self, size: Size) -> Size {
        let v = self.inner.matrix2 * Vec2::new(size.width, size.height);
        Size::new(v.x.abs(), v.y.abs())
    }

    /// Check if this is the identity transform
    pub fn is_identity(&self) -> bool {
        self.inner == Affine2::IDENTITY
    }

    /// Check if this is a pure translation
    pub fn is_translation(&self) -> bool {
        let m = self.inner.matrix2;
        (m.x_axis.x - 1.0).abs() < 0.0001
            && m.x_axis.y.abs() < 0.0001
            && m.y_axis.x.abs() < 0.0001
            && (m.y_axis.y - 1.0).abs() < 0.0001
    }

    /// Get the translation component as Offset
    pub fn translation(&self) -> Offset {
        Offset::new(self.inner.translation.x as f64, self.inner.translation.y as f64)
    }

    /// Get the scale component (approximate, assumes no rotation)
    pub fn scale_factor(&self) -> (f32, f32) {
        let m = self.inner.matrix2;
        (
            (m.x_axis.x * m.x_axis.x + m.x_axis.y * m.x_axis.y).sqrt(),
            (m.y_axis.x * m.y_axis.x + m.y_axis.y * m.y_axis.y).sqrt(),
        )
    }

    /// Get the rotation angle as Angle primitive
    pub fn rotation(&self) -> Angle {
        let m = self.inner.matrix2;
        Angle::new(m.x_axis.y.atan2(m.x_axis.x) as f64)
    }

    /// Get raw matrix elements [a, b, c, d, tx, ty]
    pub fn to_array(&self) -> [f32; 6] {
        let m = self.inner.matrix2;
        let t = self.inner.translation;
        [m.x_axis.x, m.y_axis.x, m.x_axis.y, m.y_axis.y, t.x, t.y]
    }
}

impl Mul for Transform2D {
    type Output = Transform2D;

    fn mul(self, rhs: Transform2D) -> Transform2D {
        self.then(&rhs)
    }
}

/// Trait for types that can be transformed
pub trait Transformable {
    type Output;
    fn transform(&self, transform: &Transform2D) -> Self::Output;
}

impl Transformable for Offset {
    type Output = Offset;

    fn transform(&self, transform: &Transform2D) -> Offset {
        transform.apply_point(*self)
    }
}

impl Transformable for Rect2D {
    type Output = Rect2D;

    fn transform(&self, transform: &Transform2D) -> Rect2D {
        self.bounds_after_transform(transform)
    }
}

// =============================================================================
// Common transform builders for specific use cases
// =============================================================================

/// Build a transform to rotate around a specific center point
pub fn rotate_around(center: Offset, angle: Angle) -> Transform2D {
    Transform2D::translate(-(center.x as f32), -(center.y as f32))
        .then(&Transform2D::rotate(angle))
        .then(&Transform2D::translate(center.x as f32, center.y as f32))
}

/// Build a transform to scale from a specific center point
pub fn scale_around(center: Offset, factor: f32) -> Transform2D {
    Transform2D::translate(-(center.x as f32), -(center.y as f32))
        .then(&Transform2D::scale(factor))
        .then(&Transform2D::translate(center.x as f32, center.y as f32))
}

/// Build a transform to flip horizontally around a center x
pub fn flip_horizontal_around(center_x: f64) -> Transform2D {
    Transform2D::translate(-(center_x as f32), 0.0)
        .then(&Transform2D::flip_horizontal())
        .then(&Transform2D::translate(center_x as f32, 0.0))
}

/// Build a transform to flip vertically around a center y
pub fn flip_vertical_around(center_y: f64) -> Transform2D {
    Transform2D::translate(0.0, -(center_y as f32))
        .then(&Transform2D::flip_vertical())
        .then(&Transform2D::translate(0.0, center_y as f32))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_identity() {
        let point = Offset::new(10.0, 20.0);
        let result = Transform2D::IDENTITY.apply_point(point);
        assert!((result.x - 10.0).abs() < 0.001);
        assert!((result.y - 20.0).abs() < 0.001);
    }

    #[test]
    fn test_translate() {
        let point = Offset::new(10.0, 20.0);
        let t = Transform2D::translate(5.0, -3.0);
        let result = t.apply_point(point);
        assert!((result.x - 15.0).abs() < 0.001);
        assert!((result.y - 17.0).abs() < 0.001);
    }

    #[test]
    fn test_scale() {
        let point = Offset::new(10.0, 20.0);
        let t = Transform2D::scale(2.0);
        let result = t.apply_point(point);
        assert!((result.x - 20.0).abs() < 0.001);
        assert!((result.y - 40.0).abs() < 0.001);
    }

    #[test]
    fn test_rotate_90() {
        let point = Offset::new(1.0, 0.0);
        let t = Transform2D::rotate(Angle::from_degrees(90.0));
        let result = t.apply_point(point);
        assert!(result.x.abs() < 0.001);
        assert!((result.y - 1.0).abs() < 0.001);
    }

    #[test]
    fn test_compose() {
        let point = Offset::new(1.0, 1.0);
        let t = Transform2D::scale(2.0).then(&Transform2D::translate(3.0, 0.0));
        let result = t.apply_point(point);
        assert!((result.x - 5.0).abs() < 0.001); // 1*2 + 3
        assert!((result.y - 2.0).abs() < 0.001); // 1*2
    }

    #[test]
    fn test_inverse() {
        let point = Offset::new(10.0, 20.0);
        let t = Transform2D::translate(5.0, -3.0).then(&Transform2D::scale(2.0));

        let transformed = t.apply_point(point);
        let inv = t.inverse().unwrap();
        let back = inv.apply_point(transformed);

        assert!((back.x - point.x).abs() < 0.01);
        assert!((back.y - point.y).abs() < 0.01);
    }

    #[test]
    fn test_rect_contains() {
        let rect = Rect2D::new(10.0, 20.0, 100.0, 50.0);
        assert!(rect.contains(Offset::new(50.0, 40.0)));
        assert!(!rect.contains(Offset::new(5.0, 40.0)));
    }

    #[test]
    fn test_rotate_around_center() {
        let center = Offset::new(5.0, 5.0);
        let point = Offset::new(5.0, 0.0); // 5 units below center

        let t = rotate_around(center, Angle::from_degrees(90.0));
        let result = t.apply_point(point);

        // Should be 5 units to the left of center
        assert!((result.x - 10.0).abs() < 0.01);
        assert!((result.y - 5.0).abs() < 0.01);
    }
}
