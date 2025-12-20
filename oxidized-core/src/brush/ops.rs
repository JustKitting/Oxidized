//! Pure brush operations for applying brush strokes to image buffers.
//!
//! These are pure functions: `apply(buffer, brush, point) -> new_buffer`
//! Also includes mask generation and math utilities.

use super::{Brush, Stroke, StrokePoint, calculate_brush_intensity};
use crate::image::ImageBuffer;

// ============================================================================
// Math utilities
// ============================================================================

/// Linear interpolation helper
#[inline]
pub fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

/// Smoothstep function for nice falloff curves
#[inline]
pub fn smoothstep(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

// ============================================================================
// Brush mask generation
// ============================================================================

/// Generate a brush stamp mask for a round brush
pub fn generate_round_brush_mask(size: u32, hardness: f32) -> Vec<f32> {
    let mut mask = vec![0.0f32; (size * size) as usize];
    let center = size as f32 / 2.0;
    let radius = center;

    for y in 0..size {
        for x in 0..size {
            let dx = x as f32 + 0.5 - center;
            let dy = y as f32 + 0.5 - center;
            let distance = (dx * dx + dy * dy).sqrt();
            let normalized_dist = distance / radius;

            let alpha = if normalized_dist >= 1.0 {
                0.0
            } else if hardness >= 1.0 {
                // Hard brush - sharp edge
                1.0
            } else {
                // Soft brush - smooth falloff
                let edge_start = hardness;
                if normalized_dist <= edge_start {
                    1.0
                } else {
                    // Smooth falloff from edge_start to 1.0
                    let falloff_t = (normalized_dist - edge_start) / (1.0 - edge_start);
                    1.0 - smoothstep(falloff_t)
                }
            };

            mask[(y * size + x) as usize] = alpha;
        }
    }

    mask
}

/// Generate a square brush mask
pub fn generate_square_brush_mask(size: u32, hardness: f32) -> Vec<f32> {
    let mut mask = vec![0.0f32; (size * size) as usize];
    let center = size as f32 / 2.0;

    for y in 0..size {
        for x in 0..size {
            let dx = (x as f32 + 0.5 - center).abs();
            let dy = (y as f32 + 0.5 - center).abs();
            let max_dist = dx.max(dy);
            let normalized_dist = max_dist / center;

            let alpha = if normalized_dist >= 1.0 {
                0.0
            } else if hardness >= 1.0 {
                1.0
            } else {
                let edge_start = hardness;
                if normalized_dist <= edge_start {
                    1.0
                } else {
                    let falloff_t = (normalized_dist - edge_start) / (1.0 - edge_start);
                    1.0 - smoothstep(falloff_t)
                }
            };

            mask[(y * size + x) as usize] = alpha;
        }
    }

    mask
}

// ============================================================================
// Stroke interpolation
// ============================================================================

/// Interpolate points along a stroke path with proper spacing.
/// Returns positions where brush stamps should be placed.
///
/// # Arguments
/// * `points` - The original stroke points
/// * `spacing` - Spacing as fraction of brush size (0.25 = 25%)
/// * `brush_size` - The brush diameter
pub fn interpolate_stroke_points(
    points: &[StrokePoint],
    spacing: f32,
    brush_size: f32,
) -> Vec<StrokePoint> {
    if points.is_empty() {
        return Vec::new();
    }

    if points.len() == 1 {
        return vec![points[0].clone()];
    }

    let mut result = Vec::new();
    let step_distance = brush_size * spacing.max(0.01); // Minimum 1% spacing
    let mut accumulated_distance = 0.0;

    // Always include the first point
    result.push(points[0].clone());

    for i in 1..points.len() {
        let prev = &points[i - 1];
        let curr = &points[i];

        let dx = curr.x() - prev.x();
        let dy = curr.y() - prev.y();
        let segment_length = (dx * dx + dy * dy).sqrt();

        if segment_length < 0.001 {
            continue; // Skip very short segments
        }

        let dir_x = dx / segment_length;
        let dir_y = dy / segment_length;

        // Place stamps along this segment
        while accumulated_distance + step_distance <= segment_length {
            accumulated_distance += step_distance;

            let t = accumulated_distance / segment_length;
            let interpolated = StrokePoint::new(
                prev.x() + dir_x * accumulated_distance,
                prev.y() + dir_y * accumulated_distance,
            )
            .with_pressure(lerp(prev.pressure.value() as f32, curr.pressure.value() as f32, t) as f64)
            .with_velocity(lerp(prev.velocity, curr.velocity, t));
            result.push(interpolated);
        }

        // Carry over the remaining distance to the next segment
        accumulated_distance -= segment_length;
    }

    // Always include the last point if it's not too close to the previous
    if let Some(last_result) = result.last() {
        let last_input = points.last().unwrap();
        let dist_x = last_input.x() - last_result.x();
        let dist_y = last_input.y() - last_result.y();
        let dist = (dist_x * dist_x + dist_y * dist_y).sqrt();
        if dist > step_distance * 0.5 {
            result.push(last_input.clone());
        }
    }

    result
}

// ============================================================================
// Brush application
// ============================================================================

/// Apply a brush at a single point to an image buffer.
///
/// Returns a new ImageBuffer with the brush stamp applied.
///
/// # Example
/// ```ignore
/// let new_buffer = apply_brush_at_point(&buffer, &brush, &point);
/// ```
pub fn apply_brush_at_point(buffer: &ImageBuffer, brush: &Brush, point: &StrokePoint) -> ImageBuffer {
    let radius = brush.size.width / 2.0;
    let x_start = (point.x() - radius).floor().max(0.0) as u32;
    let x_end = (point.x() + radius).ceil().min(buffer.width as f32 - 1.0) as u32;
    let y_start = (point.y() - radius).floor().max(0.0) as u32;
    let y_end = (point.y() + radius).ceil().min(buffer.height as f32 - 1.0) as u32;

    let mut new_data = buffer.data.clone();
    let brush_color = brush.color.to_rgba();

    for y in y_start..=y_end {
        for x in x_start..=x_end {
            let dx = x as f32 - point.x();
            let dy = y as f32 - point.y();
            let distance = (dx * dx + dy * dy).sqrt();

            if distance <= radius {
                let intensity = calculate_brush_intensity(distance, radius, brush.hardness.value() as f32, point.pressure.value() as f32);
                let pixel_index = ((y * buffer.width + x) * 4) as usize;

                if pixel_index + 3 < new_data.len() {
                    // Blend brush color with existing pixel
                    let r = blend_channel(new_data[pixel_index], brush_color[0], intensity);
                    let g = blend_channel(new_data[pixel_index + 1], brush_color[1], intensity);
                    let b = blend_channel(new_data[pixel_index + 2], brush_color[2], intensity);
                    let a = blend_channel(new_data[pixel_index + 3], brush_color[3], intensity);

                    new_data[pixel_index] = r;
                    new_data[pixel_index + 1] = g;
                    new_data[pixel_index + 2] = b;
                    new_data[pixel_index + 3] = a;
                }
            }
        }
    }

    ImageBuffer {
        width: buffer.width,
        height: buffer.height,
        channels: 4,
        data: new_data,
    }
}

/// Apply an entire stroke to an image buffer.
///
/// Iterates through all stroke points and applies the brush at each.
///
/// # Example
/// ```ignore
/// let new_buffer = apply_stroke(&buffer, &stroke);
/// ```
pub fn apply_stroke(buffer: &ImageBuffer, stroke: &Stroke) -> ImageBuffer {
    let mut result = buffer.clone();

    for point in &stroke.points {
        result = apply_brush_at_point(&result, &stroke.brush, point);
    }

    result
}

/// Apply brush at a single (x, y) position with default pressure.
///
/// Convenience function for simple cases without full StrokePoint data.
pub fn apply_brush_at(buffer: &ImageBuffer, brush: &Brush, x: f32, y: f32) -> ImageBuffer {
    let point = StrokePoint::new(x, y);
    apply_brush_at_point(buffer, brush, &point)
}

/// Apply brush along a line from start to end, interpolating points.
///
/// Uses brush spacing to determine how many points to apply.
pub fn apply_brush_line(
    buffer: &ImageBuffer,
    brush: &Brush,
    start_x: f32,
    start_y: f32,
    end_x: f32,
    end_y: f32,
    pressure: f32,
) -> ImageBuffer {
    let dx = end_x - start_x;
    let dy = end_y - start_y;
    let distance = (dx * dx + dy * dy).sqrt();

    // Spacing in pixels (fraction of brush size)
    let spacing_pixels = brush.size.width * brush.spacing_fraction();
    let steps = (distance / spacing_pixels).ceil() as usize;

    if steps == 0 {
        return apply_brush_at(buffer, brush, start_x, start_y);
    }

    let mut result = buffer.clone();

    for i in 0..=steps {
        let t = i as f32 / steps as f32;
        let x = start_x + dx * t;
        let y = start_y + dy * t;
        let point = StrokePoint::new(x, y).with_pressure(pressure as f64);
        result = apply_brush_at_point(&result, brush, &point);
    }

    result
}

/// Blend a single color channel with intensity.
#[inline]
fn blend_channel(base: u8, overlay: u8, intensity: f32) -> u8 {
    (base as f32 * (1.0 - intensity) + overlay as f32 * intensity) as u8
}

/// Eraser mode: removes color by reducing alpha.
pub fn apply_eraser_at_point(buffer: &ImageBuffer, brush: &Brush, point: &StrokePoint) -> ImageBuffer {
    let radius = brush.size.width / 2.0;
    let x_start = (point.x() - radius).floor().max(0.0) as u32;
    let x_end = (point.x() + radius).ceil().min(buffer.width as f32 - 1.0) as u32;
    let y_start = (point.y() - radius).floor().max(0.0) as u32;
    let y_end = (point.y() + radius).ceil().min(buffer.height as f32 - 1.0) as u32;

    let mut new_data = buffer.data.clone();

    for y in y_start..=y_end {
        for x in x_start..=x_end {
            let dx = x as f32 - point.x();
            let dy = y as f32 - point.y();
            let distance = (dx * dx + dy * dy).sqrt();

            if distance <= radius {
                let intensity = calculate_brush_intensity(distance, radius, brush.hardness.value() as f32, point.pressure.value() as f32);
                let pixel_index = ((y * buffer.width + x) * 4) as usize;

                if pixel_index + 3 < new_data.len() {
                    // Reduce alpha by intensity
                    let current_alpha = new_data[pixel_index + 3] as f32;
                    let new_alpha = (current_alpha * (1.0 - intensity)).max(0.0) as u8;
                    new_data[pixel_index + 3] = new_alpha;
                }
            }
        }
    }

    ImageBuffer {
        width: buffer.width,
        height: buffer.height,
        channels: 4,
        data: new_data,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn create_test_buffer(width: u32, height: u32) -> ImageBuffer {
        let data = vec![255u8; (width * height * 4) as usize]; // White buffer
        ImageBuffer::from_raw(width, height, data)
    }

    #[test]
    fn test_apply_brush_at_point() {
        let buffer = create_test_buffer(100, 100);
        let brush = Brush::new(10.0, [0, 0, 0, 255]); // Black brush
        let point = StrokePoint::new(50.0, 50.0);

        let result = apply_brush_at_point(&buffer, &brush, &point);

        // Check that center pixel is affected
        let center_idx = (50 * 100 + 50) * 4;
        assert!(result.data[center_idx as usize] < 255); // No longer pure white
    }

    #[test]
    fn test_apply_stroke() {
        let buffer = create_test_buffer(100, 100);
        let brush = Brush::new(5.0, [255, 0, 0, 255]); // Red brush
        let mut stroke = Stroke::new(brush, 0);
        stroke.add_point(StrokePoint::new(10.0, 10.0));
        stroke.add_point(StrokePoint::new(20.0, 20.0));

        let result = apply_stroke(&buffer, &stroke);

        // Verify dimensions preserved
        assert_eq!(result.width, buffer.width);
        assert_eq!(result.height, buffer.height);
    }

    #[test]
    fn test_apply_brush_line() {
        let buffer = create_test_buffer(100, 100);
        let brush = Brush::new(5.0, [0, 0, 255, 255]).with_spacing(0.25);

        let result = apply_brush_line(&buffer, &brush, 10.0, 10.0, 50.0, 50.0, 1.0);

        // Verify dimensions preserved
        assert_eq!(result.width, buffer.width);
    }

    #[test]
    fn test_eraser() {
        let mut buffer = create_test_buffer(100, 100);
        // Set center pixel to fully opaque red
        let center_idx = (50 * 100 + 50) * 4;
        buffer.data[center_idx as usize] = 255;
        buffer.data[center_idx as usize + 1] = 0;
        buffer.data[center_idx as usize + 2] = 0;
        buffer.data[center_idx as usize + 3] = 255;

        let brush = Brush::new(10.0, [0, 0, 0, 255]);
        let point = StrokePoint::new(50.0, 50.0);

        let result = apply_eraser_at_point(&buffer, &brush, &point);

        // Check that alpha is reduced
        assert!(result.data[center_idx as usize + 3] < 255);
    }
}
