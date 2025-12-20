//! Shape drawing algorithms for rasterization.
//!
//! Pure functions for drawing shapes to image buffers.
//! Uses Offset primitive for positions.
//! These are classic computer graphics algorithms:
//! - Bresenham line algorithm
//! - Midpoint ellipse algorithm
//! - Rectangle rasterization

use crate::image::buffer::ImageBuffer;
use crate::primitives::Offset;

// =============================================================================
// Shape Types
// =============================================================================

/// Types of shapes
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ShapeType {
    #[default]
    Rectangle,
    Ellipse,
    Line,
}

/// Shape tool state
#[derive(Clone, Debug, Default)]
pub struct ShapeState {
    pub is_drawing: bool,
    pub start_x: Option<f32>,
    pub start_y: Option<f32>,
    pub shape_type: ShapeType,
    pub filled: bool,
    pub stroke_width: f32,
}

impl ShapeState {
    pub fn start_shape(&mut self, x: f32, y: f32) {
        self.is_drawing = true;
        self.start_x = Some(x);
        self.start_y = Some(y);
    }

    pub fn end_shape(&mut self) {
        self.is_drawing = false;
        self.start_x = None;
        self.start_y = None;
    }

    pub fn set_shape_type(&mut self, shape_type: ShapeType) {
        self.shape_type = shape_type;
    }
}

// =============================================================================
// Shape Drawing Functions
// =============================================================================

/// Set a single pixel in the buffer with bounds checking.
///
/// This is the fundamental operation all shape drawing builds upon.
pub fn set_pixel(buffer: &mut ImageBuffer, x: i32, y: i32, color: [u8; 4]) {
    if x < 0 || y < 0 || x >= buffer.width as i32 || y >= buffer.height as i32 {
        return;
    }
    buffer.set_pixel(x as u32, y as u32, color);
}

/// Draw a rectangle outline with the given thickness.
///
/// Draws the four edges of the rectangle with the specified stroke width.
pub fn draw_rectangle_outline(
    buffer: &mut ImageBuffer,
    start: Offset,
    end: Offset,
    color: [u8; 4],
    thickness: f64,
) {
    let min_x = (start.x.min(end.x)) as i32;
    let max_x = (start.x.max(end.x)) as i32;
    let min_y = (start.y.min(end.y)) as i32;
    let max_y = (start.y.max(end.y)) as i32;
    let t = (thickness / 2.0).ceil() as i32;

    // Top and bottom edges
    for dy in -t..=t {
        for x in min_x..=max_x {
            set_pixel(buffer, x, min_y + dy, color);
            set_pixel(buffer, x, max_y + dy, color);
        }
    }

    // Left and right edges
    for dx in -t..=t {
        for y in min_y..=max_y {
            set_pixel(buffer, min_x + dx, y, color);
            set_pixel(buffer, max_x + dx, y, color);
        }
    }
}

/// Draw a filled rectangle.
pub fn draw_rectangle_filled(
    buffer: &mut ImageBuffer,
    start: Offset,
    end: Offset,
    color: [u8; 4],
) {
    let min_x = (start.x.min(end.x)) as i32;
    let max_x = (start.x.max(end.x)) as i32;
    let min_y = (start.y.min(end.y)) as i32;
    let max_y = (start.y.max(end.y)) as i32;

    for y in min_y..=max_y {
        for x in min_x..=max_x {
            set_pixel(buffer, x, y, color);
        }
    }
}

/// Draw a line using Bresenham's algorithm with thickness.
///
/// This is the classic integer-only line drawing algorithm,
/// extended with a circular brush for thickness.
pub fn draw_line(
    buffer: &mut ImageBuffer,
    start: Offset,
    end: Offset,
    color: [u8; 4],
    thickness: f64,
) {
    let x0 = start.x as i32;
    let y0 = start.y as i32;
    let x1 = end.x as i32;
    let y1 = end.y as i32;

    let dx = (x1 - x0).abs();
    let dy = -(y1 - y0).abs();
    let sx = if x0 < x1 { 1 } else { -1 };
    let sy = if y0 < y1 { 1 } else { -1 };
    let mut err = dx + dy;

    let mut x = x0;
    let mut y = y0;
    let t = (thickness / 2.0).ceil() as i32;

    loop {
        // Draw a filled circle at each point for thickness
        for tx in -t..=t {
            for ty in -t..=t {
                if tx * tx + ty * ty <= t * t {
                    set_pixel(buffer, x + tx, y + ty, color);
                }
            }
        }

        if x == x1 && y == y1 {
            break;
        }

        let e2 = 2 * err;
        if e2 >= dy {
            err += dy;
            x += sx;
        }
        if e2 <= dx {
            err += dx;
            y += sy;
        }
    }
}

/// Draw an ellipse outline using the midpoint ellipse algorithm.
///
/// The ellipse is specified by center point and radii.
pub fn draw_ellipse_outline(
    buffer: &mut ImageBuffer,
    center: Offset,
    radius_x: i32,
    radius_y: i32,
    color: [u8; 4],
    thickness: f64,
) {
    let cx = center.x as i32;
    let cy = center.y as i32;
    let rx = radius_x;
    let ry = radius_y;
    let t = (thickness / 2.0).ceil() as i32;

    if rx == 0 || ry == 0 {
        return;
    }

    let mut x = 0i32;
    let mut y = ry;
    let rx2 = (rx * rx) as i64;
    let ry2 = (ry * ry) as i64;
    let mut px = 0i64;
    let mut py = 2 * rx2 * y as i64;

    // Initial points with thickness
    for dt in -t..=t {
        set_pixel(buffer, cx + x, cy + y + dt, color);
        set_pixel(buffer, cx - x, cy + y + dt, color);
        set_pixel(buffer, cx + x, cy - y + dt, color);
        set_pixel(buffer, cx - x, cy - y + dt, color);
    }

    // Region 1
    let mut p = ry2 - rx2 * ry as i64 + rx2 / 4;
    while px < py {
        x += 1;
        px += 2 * ry2;
        if p < 0 {
            p += ry2 + px;
        } else {
            y -= 1;
            py -= 2 * rx2;
            p += ry2 + px - py;
        }
        for dt in -t..=t {
            set_pixel(buffer, cx + x + dt, cy + y, color);
            set_pixel(buffer, cx - x + dt, cy + y, color);
            set_pixel(buffer, cx + x + dt, cy - y, color);
            set_pixel(buffer, cx - x + dt, cy - y, color);
        }
    }

    // Region 2
    p = ry2 * (x as i64 * 2 + 1) * (x as i64 * 2 + 1) / 4
        + rx2 * (y as i64 - 1) * (y as i64 - 1)
        - rx2 * ry2;
    while y > 0 {
        y -= 1;
        py -= 2 * rx2;
        if p > 0 {
            p += rx2 - py;
        } else {
            x += 1;
            px += 2 * ry2;
            p += rx2 - py + px;
        }
        for dt in -t..=t {
            set_pixel(buffer, cx + x, cy + y + dt, color);
            set_pixel(buffer, cx - x, cy + y + dt, color);
            set_pixel(buffer, cx + x, cy - y + dt, color);
            set_pixel(buffer, cx - x, cy - y + dt, color);
        }
    }
}

/// Draw a filled ellipse.
///
/// Uses a scanline approach for efficiency.
pub fn draw_ellipse_filled(
    buffer: &mut ImageBuffer,
    center: Offset,
    radius_x: i32,
    radius_y: i32,
    color: [u8; 4],
) {
    let cx = center.x as i32;
    let cy = center.y as i32;
    let rx = radius_x.max(1);
    let ry = radius_y.max(1);
    let rx_f = rx as f32;
    let ry_f = ry as f32;

    for y in -ry..=ry {
        let y_ratio = y as f32 / ry_f;
        if y_ratio.abs() <= 1.0 {
            let x_extent = (rx_f * (1.0 - y_ratio * y_ratio).sqrt()) as i32;
            for x in -x_extent..=x_extent {
                set_pixel(buffer, cx + x, cy + y, color);
            }
        }
    }
}

/// Draw a circle outline (special case of ellipse with equal radii).
pub fn draw_circle_outline(
    buffer: &mut ImageBuffer,
    center: Offset,
    radius: i32,
    color: [u8; 4],
    thickness: f64,
) {
    draw_ellipse_outline(buffer, center, radius, radius, color, thickness)
}

/// Draw a filled circle (special case of ellipse with equal radii).
pub fn draw_circle_filled(
    buffer: &mut ImageBuffer,
    center: Offset,
    radius: i32,
    color: [u8; 4],
) {
    draw_ellipse_filled(buffer, center, radius, radius, color)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_set_pixel_bounds() {
        let mut buffer = ImageBuffer::new(10, 10);

        // Valid pixel
        set_pixel(&mut buffer, 5, 5, [255, 0, 0, 255]);
        assert_eq!(buffer.get_pixel(5, 5), Some([255, 0, 0, 255]));

        // Out of bounds - should not panic
        set_pixel(&mut buffer, -1, 5, [255, 0, 0, 255]);
        set_pixel(&mut buffer, 5, -1, [255, 0, 0, 255]);
        set_pixel(&mut buffer, 100, 5, [255, 0, 0, 255]);
        set_pixel(&mut buffer, 5, 100, [255, 0, 0, 255]);
    }

    #[test]
    fn test_draw_rectangle_filled() {
        let mut buffer = ImageBuffer::new(20, 20);
        let start = Offset::new(5.0, 5.0);
        let end = Offset::new(10.0, 10.0);

        draw_rectangle_filled(&mut buffer, start, end, [255, 0, 0, 255]);

        // Check corners
        assert_eq!(buffer.get_pixel(5, 5), Some([255, 0, 0, 255]));
        assert_eq!(buffer.get_pixel(10, 10), Some([255, 0, 0, 255]));
        assert_eq!(buffer.get_pixel(5, 10), Some([255, 0, 0, 255]));
        assert_eq!(buffer.get_pixel(10, 5), Some([255, 0, 0, 255]));

        // Check inside
        assert_eq!(buffer.get_pixel(7, 7), Some([255, 0, 0, 255]));

        // Check outside
        assert_eq!(buffer.get_pixel(4, 4), Some([0, 0, 0, 0]));
        assert_eq!(buffer.get_pixel(11, 11), Some([0, 0, 0, 0]));
    }

    #[test]
    fn test_draw_line() {
        let mut buffer = ImageBuffer::new(20, 20);
        let start = Offset::new(0.0, 0.0);
        let end = Offset::new(10.0, 10.0);

        draw_line(&mut buffer, start, end, [255, 0, 0, 255], 1.0);

        // Diagonal line should hit these points
        assert_eq!(buffer.get_pixel(0, 0), Some([255, 0, 0, 255]));
        assert_eq!(buffer.get_pixel(5, 5), Some([255, 0, 0, 255]));
        assert_eq!(buffer.get_pixel(10, 10), Some([255, 0, 0, 255]));
    }

    #[test]
    fn test_draw_circle_filled() {
        let mut buffer = ImageBuffer::new(20, 20);
        let center = Offset::new(10.0, 10.0);

        draw_circle_filled(&mut buffer, center, 5, [255, 0, 0, 255]);

        // Center should be filled
        assert_eq!(buffer.get_pixel(10, 10), Some([255, 0, 0, 255]));

        // Points on the circle should be filled
        assert_eq!(buffer.get_pixel(10, 5), Some([255, 0, 0, 255]));
        assert_eq!(buffer.get_pixel(10, 15), Some([255, 0, 0, 255]));

        // Points outside should not be filled
        assert_eq!(buffer.get_pixel(0, 0), Some([0, 0, 0, 0]));
    }
}
