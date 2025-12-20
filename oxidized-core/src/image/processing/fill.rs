//! Fill operations for images.
//!
//! Fill operations modify regions of an image based on selection criteria.

use std::collections::HashSet;
use super::pixel::{Pixel, colors_match};
use crate::image::buffer::ImageBuffer;

/// Flood fill starting from a point
pub fn flood_fill(
    buffer: &ImageBuffer,
    start_x: u32,
    start_y: u32,
    fill_color: Pixel,
    tolerance: u8,
) -> ImageBuffer {
    if start_x >= buffer.width || start_y >= buffer.height {
        return buffer.clone();
    }

    let mut result = buffer.clone();

    let start_idx = ((start_y * buffer.width + start_x) * 4) as usize;
    if start_idx + 3 >= buffer.data.len() {
        return buffer.clone();
    }

    let target_color: Pixel = [
        buffer.data[start_idx],
        buffer.data[start_idx + 1],
        buffer.data[start_idx + 2],
        buffer.data[start_idx + 3],
    ];

    // Don't fill if already the target color
    if colors_match(target_color, fill_color, tolerance) {
        return buffer.clone();
    }

    let mut stack = vec![(start_x, start_y)];
    let mut visited = HashSet::new();

    while let Some((x, y)) = stack.pop() {
        if visited.contains(&(x, y)) {
            continue;
        }
        visited.insert((x, y));

        let idx = ((y * buffer.width + x) * 4) as usize;
        if idx + 3 >= buffer.data.len() {
            continue;
        }

        let current_color: Pixel = [
            buffer.data[idx],
            buffer.data[idx + 1],
            buffer.data[idx + 2],
            buffer.data[idx + 3],
        ];

        if colors_match(current_color, target_color, tolerance) {
            result.data[idx] = fill_color[0];
            result.data[idx + 1] = fill_color[1];
            result.data[idx + 2] = fill_color[2];
            result.data[idx + 3] = fill_color[3];

            if x > 0 { stack.push((x - 1, y)); }
            if x < buffer.width - 1 { stack.push((x + 1, y)); }
            if y > 0 { stack.push((x, y - 1)); }
            if y < buffer.height - 1 { stack.push((x, y + 1)); }
        }
    }

    result
}

/// Fill a rectangular region
pub fn fill_rect(
    buffer: &ImageBuffer,
    x: u32,
    y: u32,
    width: u32,
    height: u32,
    color: Pixel,
) -> ImageBuffer {
    let mut result = buffer.clone();

    for dy in 0..height {
        for dx in 0..width {
            let px = x + dx;
            let py = y + dy;

            if px < buffer.width && py < buffer.height {
                let idx = ((py * buffer.width + px) * 4) as usize;
                if idx + 3 < result.data.len() {
                    result.data[idx] = color[0];
                    result.data[idx + 1] = color[1];
                    result.data[idx + 2] = color[2];
                    result.data[idx + 3] = color[3];
                }
            }
        }
    }

    result
}

/// Fill an elliptical region
pub fn fill_ellipse(
    buffer: &ImageBuffer,
    center_x: f32,
    center_y: f32,
    radius_x: f32,
    radius_y: f32,
    color: Pixel,
) -> ImageBuffer {
    let mut result = buffer.clone();

    let min_x = (center_x - radius_x).max(0.0) as u32;
    let max_x = ((center_x + radius_x) as u32).min(buffer.width - 1);
    let min_y = (center_y - radius_y).max(0.0) as u32;
    let max_y = ((center_y + radius_y) as u32).min(buffer.height - 1);

    for py in min_y..=max_y {
        for px in min_x..=max_x {
            let dx = (px as f32 - center_x) / radius_x;
            let dy = (py as f32 - center_y) / radius_y;

            if dx * dx + dy * dy <= 1.0 {
                let idx = ((py * buffer.width + px) * 4) as usize;
                if idx + 3 < result.data.len() {
                    result.data[idx] = color[0];
                    result.data[idx + 1] = color[1];
                    result.data[idx + 2] = color[2];
                    result.data[idx + 3] = color[3];
                }
            }
        }
    }

    result
}

/// Gradient fill direction
#[derive(Debug, Clone, Copy)]
pub enum GradientDirection {
    Horizontal,
    Vertical,
    DiagonalTLBR,  // Top-left to bottom-right
    DiagonalTRBL,  // Top-right to bottom-left
    Radial { center_x: f32, center_y: f32 },
}

/// Fill a region with a gradient
pub fn fill_gradient(
    buffer: &ImageBuffer,
    x: u32,
    y: u32,
    width: u32,
    height: u32,
    start_color: Pixel,
    end_color: Pixel,
    direction: GradientDirection,
) -> ImageBuffer {
    let mut result = buffer.clone();

    let width_f = width as f32;
    let height_f = height as f32;
    let diagonal = (width_f * width_f + height_f * height_f).sqrt();

    for dy in 0..height {
        for dx in 0..width {
            let px = x + dx;
            let py = y + dy;

            if px >= buffer.width || py >= buffer.height {
                continue;
            }

            let t = match direction {
                GradientDirection::Horizontal => dx as f32 / width_f,
                GradientDirection::Vertical => dy as f32 / height_f,
                GradientDirection::DiagonalTLBR => {
                    (dx as f32 + dy as f32) / (width_f + height_f)
                }
                GradientDirection::DiagonalTRBL => {
                    ((width_f - dx as f32) + dy as f32) / (width_f + height_f)
                }
                GradientDirection::Radial { center_x, center_y } => {
                    let rel_cx = center_x * width_f;
                    let rel_cy = center_y * height_f;
                    let dist = ((dx as f32 - rel_cx).powi(2) + (dy as f32 - rel_cy).powi(2)).sqrt();
                    let max_dist = diagonal / 2.0;
                    (dist / max_dist).min(1.0)
                }
            };

            let color = super::pixel::lerp(start_color, end_color, t);

            let idx = ((py * buffer.width + px) * 4) as usize;
            if idx + 3 < result.data.len() {
                result.data[idx] = color[0];
                result.data[idx + 1] = color[1];
                result.data[idx + 2] = color[2];
                result.data[idx + 3] = color[3];
            }
        }
    }

    result
}

/// Fill with a pattern (tiled)
pub fn fill_pattern(
    buffer: &ImageBuffer,
    x: u32,
    y: u32,
    width: u32,
    height: u32,
    pattern: &ImageBuffer,
) -> ImageBuffer {
    let mut result = buffer.clone();

    for dy in 0..height {
        for dx in 0..width {
            let px = x + dx;
            let py = y + dy;

            if px >= buffer.width || py >= buffer.height {
                continue;
            }

            // Tile the pattern
            let pattern_x = dx % pattern.width;
            let pattern_y = dy % pattern.height;
            let pattern_idx = ((pattern_y * pattern.width + pattern_x) * 4) as usize;

            if pattern_idx + 3 < pattern.data.len() {
                let idx = ((py * buffer.width + px) * 4) as usize;
                if idx + 3 < result.data.len() {
                    result.data[idx] = pattern.data[pattern_idx];
                    result.data[idx + 1] = pattern.data[pattern_idx + 1];
                    result.data[idx + 2] = pattern.data[pattern_idx + 2];
                    result.data[idx + 3] = pattern.data[pattern_idx + 3];
                }
            }
        }
    }

    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_flood_fill() {
        let mut buffer = ImageBuffer::new(10, 10);
        buffer.fill([255, 255, 255, 255]);

        let filled = flood_fill(&buffer, 5, 5, [255, 0, 0, 255], 0);

        // All pixels should be red now
        assert_eq!(filled.get_pixel(0, 0), Some([255, 0, 0, 255]));
        assert_eq!(filled.get_pixel(9, 9), Some([255, 0, 0, 255]));
    }

    #[test]
    fn test_fill_rect() {
        let buffer = ImageBuffer::new(100, 100);
        let filled = fill_rect(&buffer, 10, 10, 50, 30, [0, 255, 0, 255]);

        assert_eq!(filled.get_pixel(20, 20), Some([0, 255, 0, 255]));
        assert_eq!(filled.get_pixel(5, 5), Some([0, 0, 0, 0])); // Outside rect
    }

    #[test]
    fn test_fill_ellipse() {
        let buffer = ImageBuffer::new(100, 100);
        let filled = fill_ellipse(&buffer, 50.0, 50.0, 20.0, 20.0, [0, 0, 255, 255]);

        // Center should be filled
        assert_eq!(filled.get_pixel(50, 50), Some([0, 0, 255, 255]));
        // Corner should not be filled
        assert_eq!(filled.get_pixel(0, 0), Some([0, 0, 0, 0]));
    }
}
