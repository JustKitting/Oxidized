//! Pixel-level primitives for composable image operations.
//!
//! These are the lowest-level building blocks. All higher-level
//! operations are built by composing these primitives.
//!
//! Uses Channel for type-safe saturation instead of raw clamping.

use crate::primitives::Channel;

/// A pixel as 4 floats for precision during computation
pub type PixelF32 = [f32; 4];

/// A pixel as 4 bytes for storage (array form for buffer interop)
pub type Pixel = [u8; 4];

/// Convert byte pixel to float pixel (0.0 - 255.0 range)
#[inline]
pub fn to_f32(pixel: Pixel) -> PixelF32 {
    [
        pixel[0] as f32,
        pixel[1] as f32,
        pixel[2] as f32,
        pixel[3] as f32,
    ]
}

/// Convert float pixel to byte pixel using Channel's type-safe saturation
#[inline]
pub fn to_u8(pixel: PixelF32) -> Pixel {
    [
        Channel::from_f32(pixel[0]).value(),
        Channel::from_f32(pixel[1]).value(),
        Channel::from_f32(pixel[2]).value(),
        Channel::from_f32(pixel[3]).value(),
    ]
}

/// Convert byte pixel to normalized float (0.0 - 1.0 range)
#[inline]
pub fn to_normalized(pixel: Pixel) -> PixelF32 {
    [
        Channel::new(pixel[0]).normalized(),
        Channel::new(pixel[1]).normalized(),
        Channel::new(pixel[2]).normalized(),
        Channel::new(pixel[3]).normalized(),
    ]
}

/// Convert normalized float (0.0 - 1.0) to byte pixel
#[inline]
pub fn from_normalized(pixel: PixelF32) -> Pixel {
    [
        Channel::from_normalized(pixel[0]).value(),
        Channel::from_normalized(pixel[1]).value(),
        Channel::from_normalized(pixel[2]).value(),
        Channel::from_normalized(pixel[3]).value(),
    ]
}

/// Calculate luminance using standard coefficients
#[inline]
pub fn luminance(pixel: Pixel) -> f32 {
    0.299 * pixel[0] as f32 + 0.587 * pixel[1] as f32 + 0.114 * pixel[2] as f32
}

/// Calculate luminance from float pixel
#[inline]
pub fn luminance_f32(pixel: PixelF32) -> f32 {
    0.299 * pixel[0] + 0.587 * pixel[1] + 0.114 * pixel[2]
}

/// Linear interpolation between two pixels
#[inline]
pub fn lerp(a: Pixel, b: Pixel, t: f32) -> Pixel {
    let inv_t = 1.0 - t;
    [
        (a[0] as f32 * inv_t + b[0] as f32 * t) as u8,
        (a[1] as f32 * inv_t + b[1] as f32 * t) as u8,
        (a[2] as f32 * inv_t + b[2] as f32 * t) as u8,
        (a[3] as f32 * inv_t + b[3] as f32 * t) as u8,
    ]
}

/// Linear interpolation between two float pixels
#[inline]
pub fn lerp_f32(a: PixelF32, b: PixelF32, t: f32) -> PixelF32 {
    let inv_t = 1.0 - t;
    [
        a[0] * inv_t + b[0] * t,
        a[1] * inv_t + b[1] * t,
        a[2] * inv_t + b[2] * t,
        a[3] * inv_t + b[3] * t,
    ]
}

/// Apply a function to RGB channels, preserving alpha
#[inline]
pub fn map_rgb<F>(pixel: Pixel, f: F) -> Pixel
where
    F: Fn(u8) -> u8,
{
    [f(pixel[0]), f(pixel[1]), f(pixel[2]), pixel[3]]
}

/// Apply a function to RGB channels (f32), preserving alpha
#[inline]
pub fn map_rgb_f32<F>(pixel: PixelF32, f: F) -> PixelF32
where
    F: Fn(f32) -> f32,
{
    [f(pixel[0]), f(pixel[1]), f(pixel[2]), pixel[3]]
}

/// Apply a matrix transformation to RGB channels
/// matrix is [3][3] in row-major order: [r_out = m[0..3] dot [r,g,b], ...]
#[inline]
pub fn transform_rgb(pixel: Pixel, matrix: &[f32; 9]) -> Pixel {
    let r = pixel[0] as f32;
    let g = pixel[1] as f32;
    let b = pixel[2] as f32;

    [
        Channel::from_f32(matrix[0] * r + matrix[1] * g + matrix[2] * b).value(),
        Channel::from_f32(matrix[3] * r + matrix[4] * g + matrix[5] * b).value(),
        Channel::from_f32(matrix[6] * r + matrix[7] * g + matrix[8] * b).value(),
        pixel[3],
    ]
}

/// Check if two pixels match within a tolerance
#[inline]
pub fn colors_match(a: Pixel, b: Pixel, tolerance: u8) -> bool {
    let tol = tolerance as i16;
    (a[0] as i16 - b[0] as i16).abs() <= tol
        && (a[1] as i16 - b[1] as i16).abs() <= tol
        && (a[2] as i16 - b[2] as i16).abs() <= tol
        && (a[3] as i16 - b[3] as i16).abs() <= tol
}

/// Extract individual channels
#[inline]
pub fn channels(pixel: Pixel) -> (u8, u8, u8, u8) {
    (pixel[0], pixel[1], pixel[2], pixel[3])
}

/// Create pixel from individual channels
#[inline]
pub fn from_channels(r: u8, g: u8, b: u8, a: u8) -> Pixel {
    [r, g, b, a]
}

/// Premultiply alpha (for correct blending)
#[inline]
pub fn premultiply_alpha(pixel: Pixel) -> PixelF32 {
    let alpha = pixel[3] as f32 / 255.0;
    [
        pixel[0] as f32 * alpha,
        pixel[1] as f32 * alpha,
        pixel[2] as f32 * alpha,
        pixel[3] as f32,
    ]
}

/// Unpremultiply alpha
#[inline]
pub fn unpremultiply_alpha(pixel: PixelF32) -> Pixel {
    let alpha = pixel[3] / 255.0;
    if alpha < 0.001 {
        return [0, 0, 0, 0];
    }
    [
        Channel::from_f32(pixel[0] / alpha).value(),
        Channel::from_f32(pixel[1] / alpha).value(),
        Channel::from_f32(pixel[2] / alpha).value(),
        Channel::from_f32(pixel[3]).value(),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_luminance() {
        // Pure white should be 255
        assert!((luminance([255, 255, 255, 255]) - 255.0).abs() < 0.1);
        // Pure black should be 0
        assert!((luminance([0, 0, 0, 255]) - 0.0).abs() < 0.1);
        // Green has highest weight
        assert!(luminance([0, 255, 0, 255]) > luminance([255, 0, 0, 255]));
    }

    #[test]
    fn test_lerp() {
        let black = [0, 0, 0, 255];
        let white = [255, 255, 255, 255];

        let mid = lerp(black, white, 0.5);
        assert_eq!(mid[0], 127);
        assert_eq!(mid[1], 127);
        assert_eq!(mid[2], 127);
    }

    #[test]
    fn test_colors_match() {
        let a = [100, 100, 100, 255];
        let b = [105, 95, 100, 255];

        assert!(colors_match(a, b, 10));
        assert!(!colors_match(a, b, 3));
    }

    #[test]
    fn test_normalized_roundtrip() {
        let pixel = [128, 64, 192, 255];
        let normalized = to_normalized(pixel);
        let back = from_normalized(normalized);

        // Should be within 1 due to rounding
        assert!((pixel[0] as i16 - back[0] as i16).abs() <= 1);
        assert!((pixel[1] as i16 - back[1] as i16).abs() <= 1);
        assert!((pixel[2] as i16 - back[2] as i16).abs() <= 1);
    }
}
