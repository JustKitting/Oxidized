//! Path - Vector path primitives for shape rendering
//!
//! Paths are the foundation for vector-based UI elements. They define
//! the outline of shapes that can be filled or stroked.

#[cfg(feature = "reflect")]
use bevy_reflect::Reflect;

/// A 2D point
#[derive(Debug, Clone, Copy, PartialEq, Default)]
#[cfg_attr(feature = "reflect", derive(Reflect))]
pub struct Point2D {
    pub x: f32,
    pub y: f32,
}

impl Point2D {
    pub fn new(x: f32, y: f32) -> Self {
        Self { x, y }
    }
}

/// Path segment types
#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "reflect", derive(Reflect))]
pub enum PathSegment {
    /// Move to point (start new subpath)
    MoveTo(Point2D),
    /// Line to point
    LineTo(Point2D),
    /// Quadratic bezier curve (control point, end point)
    QuadTo(Point2D, Point2D),
    /// Cubic bezier curve (control1, control2, end)
    CubicTo(Point2D, Point2D, Point2D),
    /// Close the current subpath
    Close,
}

/// Path command - simplified command enum for common operations
#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "reflect", derive(Reflect))]
pub enum PathCommand {
    MoveTo { x: f32, y: f32 },
    LineTo { x: f32, y: f32 },
    QuadTo { cx: f32, cy: f32, x: f32, y: f32 },
    CubicTo { c1x: f32, c1y: f32, c2x: f32, c2y: f32, x: f32, y: f32 },
    ArcTo { rx: f32, ry: f32, rotation: f32, large_arc: bool, sweep: bool, x: f32, y: f32 },
    Close,
}

/// A vector path composed of segments
#[derive(Debug, Clone, PartialEq, Default)]
#[cfg_attr(feature = "reflect", derive(Reflect))]
pub struct Path {
    pub segments: Vec<PathSegment>,
}

impl Path {
    pub fn new() -> Self {
        Self { segments: Vec::new() }
    }

    /// Create a path from commands
    pub fn from_commands(commands: Vec<PathCommand>) -> Self {
        let segments = commands.into_iter().map(|cmd| match cmd {
            PathCommand::MoveTo { x, y } => PathSegment::MoveTo(Point2D::new(x, y)),
            PathCommand::LineTo { x, y } => PathSegment::LineTo(Point2D::new(x, y)),
            PathCommand::QuadTo { cx, cy, x, y } => {
                PathSegment::QuadTo(Point2D::new(cx, cy), Point2D::new(x, y))
            }
            PathCommand::CubicTo { c1x, c1y, c2x, c2y, x, y } => {
                PathSegment::CubicTo(
                    Point2D::new(c1x, c1y),
                    Point2D::new(c2x, c2y),
                    Point2D::new(x, y),
                )
            }
            PathCommand::ArcTo { x, y, .. } => {
                // Simplified: convert arc to line for now
                // Full arc support would require arc-to-bezier conversion
                PathSegment::LineTo(Point2D::new(x, y))
            }
            PathCommand::Close => PathSegment::Close,
        }).collect();
        Self { segments }
    }

    /// Create a rectangle path
    pub fn rect(x: f32, y: f32, width: f32, height: f32) -> Self {
        Self {
            segments: vec![
                PathSegment::MoveTo(Point2D::new(x, y)),
                PathSegment::LineTo(Point2D::new(x + width, y)),
                PathSegment::LineTo(Point2D::new(x + width, y + height)),
                PathSegment::LineTo(Point2D::new(x, y + height)),
                PathSegment::Close,
            ],
        }
    }

    /// Create a rounded rectangle path
    pub fn rounded_rect(x: f32, y: f32, width: f32, height: f32, radius: f32) -> Self {
        let r = radius.min(width / 2.0).min(height / 2.0);

        // Bezier control point factor for approximating quarter circle
        let k = 0.5522847498; // (4/3) * tan(pi/8)
        let c = r * k as f32;

        Self {
            segments: vec![
                // Start at top-left, after corner
                PathSegment::MoveTo(Point2D::new(x + r, y)),
                // Top edge
                PathSegment::LineTo(Point2D::new(x + width - r, y)),
                // Top-right corner
                PathSegment::CubicTo(
                    Point2D::new(x + width - r + c, y),
                    Point2D::new(x + width, y + r - c),
                    Point2D::new(x + width, y + r),
                ),
                // Right edge
                PathSegment::LineTo(Point2D::new(x + width, y + height - r)),
                // Bottom-right corner
                PathSegment::CubicTo(
                    Point2D::new(x + width, y + height - r + c),
                    Point2D::new(x + width - r + c, y + height),
                    Point2D::new(x + width - r, y + height),
                ),
                // Bottom edge
                PathSegment::LineTo(Point2D::new(x + r, y + height)),
                // Bottom-left corner
                PathSegment::CubicTo(
                    Point2D::new(x + r - c, y + height),
                    Point2D::new(x, y + height - r + c),
                    Point2D::new(x, y + height - r),
                ),
                // Left edge
                PathSegment::LineTo(Point2D::new(x, y + r)),
                // Top-left corner
                PathSegment::CubicTo(
                    Point2D::new(x, y + r - c),
                    Point2D::new(x + r - c, y),
                    Point2D::new(x + r, y),
                ),
                PathSegment::Close,
            ],
        }
    }

    /// Create a circle path (approximated with bezier curves)
    pub fn circle(cx: f32, cy: f32, radius: f32) -> Self {
        let k = 0.5522847498_f32; // Bezier constant for circle approximation
        let c = radius * k;

        Self {
            segments: vec![
                PathSegment::MoveTo(Point2D::new(cx + radius, cy)),
                // Right to bottom
                PathSegment::CubicTo(
                    Point2D::new(cx + radius, cy + c),
                    Point2D::new(cx + c, cy + radius),
                    Point2D::new(cx, cy + radius),
                ),
                // Bottom to left
                PathSegment::CubicTo(
                    Point2D::new(cx - c, cy + radius),
                    Point2D::new(cx - radius, cy + c),
                    Point2D::new(cx - radius, cy),
                ),
                // Left to top
                PathSegment::CubicTo(
                    Point2D::new(cx - radius, cy - c),
                    Point2D::new(cx - c, cy - radius),
                    Point2D::new(cx, cy - radius),
                ),
                // Top to right
                PathSegment::CubicTo(
                    Point2D::new(cx + c, cy - radius),
                    Point2D::new(cx + radius, cy - c),
                    Point2D::new(cx + radius, cy),
                ),
                PathSegment::Close,
            ],
        }
    }

    /// Create an ellipse path
    pub fn ellipse(cx: f32, cy: f32, rx: f32, ry: f32) -> Self {
        let kx = rx * 0.5522847498_f32;
        let ky = ry * 0.5522847498_f32;

        Self {
            segments: vec![
                PathSegment::MoveTo(Point2D::new(cx + rx, cy)),
                PathSegment::CubicTo(
                    Point2D::new(cx + rx, cy + ky),
                    Point2D::new(cx + kx, cy + ry),
                    Point2D::new(cx, cy + ry),
                ),
                PathSegment::CubicTo(
                    Point2D::new(cx - kx, cy + ry),
                    Point2D::new(cx - rx, cy + ky),
                    Point2D::new(cx - rx, cy),
                ),
                PathSegment::CubicTo(
                    Point2D::new(cx - rx, cy - ky),
                    Point2D::new(cx - kx, cy - ry),
                    Point2D::new(cx, cy - ry),
                ),
                PathSegment::CubicTo(
                    Point2D::new(cx + kx, cy - ry),
                    Point2D::new(cx + rx, cy - ky),
                    Point2D::new(cx + rx, cy),
                ),
                PathSegment::Close,
            ],
        }
    }

    /// Create a pill/capsule shape (rectangle with rounded ends)
    pub fn pill(x: f32, y: f32, width: f32, height: f32) -> Self {
        let radius = height.min(width) / 2.0;
        Self::rounded_rect(x, y, width, height, radius)
    }

    /// Create a regular polygon path
    pub fn polygon(cx: f32, cy: f32, radius: f32, sides: u32) -> Self {
        let mut segments = Vec::with_capacity(sides as usize + 2);
        let angle_step = std::f32::consts::TAU / sides as f32;
        // Start from top
        let start_angle = -std::f32::consts::FRAC_PI_2;

        for i in 0..=sides {
            let angle = start_angle + angle_step * i as f32;
            let px = cx + radius * angle.cos();
            let py = cy + radius * angle.sin();

            if i == 0 {
                segments.push(PathSegment::MoveTo(Point2D::new(px, py)));
            } else {
                segments.push(PathSegment::LineTo(Point2D::new(px, py)));
            }
        }
        segments.push(PathSegment::Close);

        Self { segments }
    }

    /// Create a star path
    pub fn star(cx: f32, cy: f32, outer_radius: f32, inner_radius: f32, points: u32) -> Self {
        let mut segments = Vec::with_capacity(points as usize * 2 + 2);
        let angle_step = std::f32::consts::TAU / (points * 2) as f32;
        let start_angle = -std::f32::consts::FRAC_PI_2;

        for i in 0..=(points * 2) {
            let radius = if i % 2 == 0 { outer_radius } else { inner_radius };
            let angle = start_angle + angle_step * i as f32;
            let px = cx + radius * angle.cos();
            let py = cy + radius * angle.sin();

            if i == 0 {
                segments.push(PathSegment::MoveTo(Point2D::new(px, py)));
            } else {
                segments.push(PathSegment::LineTo(Point2D::new(px, py)));
            }
        }
        segments.push(PathSegment::Close);

        Self { segments }
    }

    /// Add a segment to the path
    pub fn push(&mut self, segment: PathSegment) {
        self.segments.push(segment);
    }

    /// Check if path is empty
    pub fn is_empty(&self) -> bool {
        self.segments.is_empty()
    }

    /// Get segment count
    pub fn len(&self) -> usize {
        self.segments.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rect_path() {
        let path = Path::rect(0.0, 0.0, 100.0, 50.0);
        assert_eq!(path.len(), 5); // MoveTo + 3 LineTo + Close
    }

    #[test]
    fn rounded_rect_path() {
        let path = Path::rounded_rect(0.0, 0.0, 100.0, 50.0, 10.0);
        assert!(!path.is_empty());
    }

    #[test]
    fn circle_path() {
        let path = Path::circle(50.0, 50.0, 25.0);
        assert_eq!(path.len(), 6); // MoveTo + 4 CubicTo + Close
    }
}
