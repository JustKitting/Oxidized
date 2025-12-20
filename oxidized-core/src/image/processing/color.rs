//! Color adjustment operations.
//!
//! These operations transform pixel colors. They compose:
//! - Pixel-level transforms (can be applied individually)
//! - Buffer-level operations (apply to entire image)
//! - Can be chained: grayscale |> brightness |> contrast
//!
//! Uses Channel for type-safe saturation instead of raw clamping.

use super::pixel::{Pixel, luminance, transform_rgb};
use crate::image::buffer::ImageBuffer;
use crate::primitives::Channel;

// =============================================================================
// Color transformation matrices (3x3 row-major)
// =============================================================================

/// Standard grayscale conversion matrix (ITU-R BT.601)
pub const GRAYSCALE_MATRIX: [f32; 9] = [
    0.299, 0.587, 0.114,
    0.299, 0.587, 0.114,
    0.299, 0.587, 0.114,
];

/// Sepia tone conversion matrix
pub const SEPIA_MATRIX: [f32; 9] = [
    0.393, 0.769, 0.189,
    0.349, 0.686, 0.168,
    0.272, 0.534, 0.131,
];

// =============================================================================
// Pixel-level color operations
// =============================================================================

/// Convert a single pixel to grayscale
#[inline]
pub fn pixel_grayscale(pixel: Pixel) -> Pixel {
    let gray = luminance(pixel) as u8;
    [gray, gray, gray, pixel[3]]
}

/// Apply sepia tone to a single pixel
#[inline]
pub fn pixel_sepia(pixel: Pixel) -> Pixel {
    transform_rgb(pixel, &SEPIA_MATRIX)
}

/// Invert colors of a single pixel
#[inline]
pub fn pixel_invert(pixel: Pixel) -> Pixel {
    [255 - pixel[0], 255 - pixel[1], 255 - pixel[2], pixel[3]]
}

/// Adjust brightness of a single pixel (factor > 1.0 = brighter)
#[inline]
pub fn pixel_brightness(pixel: Pixel, factor: f32) -> Pixel {
    [
        Channel::from_f32(pixel[0] as f32 * factor).value(),
        Channel::from_f32(pixel[1] as f32 * factor).value(),
        Channel::from_f32(pixel[2] as f32 * factor).value(),
        pixel[3],
    ]
}

/// Adjust contrast of a single pixel (factor > 1.0 = more contrast)
#[inline]
pub fn pixel_contrast(pixel: Pixel, factor: f32) -> Pixel {
    [
        Channel::from_f32((pixel[0] as f32 - 128.0) * factor + 128.0).value(),
        Channel::from_f32((pixel[1] as f32 - 128.0) * factor + 128.0).value(),
        Channel::from_f32((pixel[2] as f32 - 128.0) * factor + 128.0).value(),
        pixel[3],
    ]
}

/// Adjust saturation of a single pixel (0.0 = grayscale, 1.0 = original, >1.0 = more saturated)
#[inline]
pub fn pixel_saturation(pixel: Pixel, factor: f32) -> Pixel {
    let lum = luminance(pixel);
    [
        Channel::from_f32(lum + (pixel[0] as f32 - lum) * factor).value(),
        Channel::from_f32(lum + (pixel[1] as f32 - lum) * factor).value(),
        Channel::from_f32(lum + (pixel[2] as f32 - lum) * factor).value(),
        pixel[3],
    ]
}

/// Apply gamma correction to a single pixel
#[inline]
pub fn pixel_gamma(pixel: Pixel, gamma: f32) -> Pixel {
    let inv_gamma = 1.0 / gamma;
    [
        Channel::from_normalized((pixel[0] as f32 / 255.0).powf(inv_gamma)).value(),
        Channel::from_normalized((pixel[1] as f32 / 255.0).powf(inv_gamma)).value(),
        Channel::from_normalized((pixel[2] as f32 / 255.0).powf(inv_gamma)).value(),
        pixel[3],
    ]
}

/// Apply hue shift to a single pixel (shift in degrees, 0-360)
pub fn pixel_hue_shift(pixel: Pixel, shift: f32) -> Pixel {
    // Convert RGB to HSL
    let r = pixel[0] as f32 / 255.0;
    let g = pixel[1] as f32 / 255.0;
    let b = pixel[2] as f32 / 255.0;

    let max = r.max(g).max(b);
    let min = r.min(g).min(b);
    let delta = max - min;

    let l = (max + min) / 2.0;

    if delta < 0.001 {
        // Achromatic - no hue to shift
        return pixel;
    }

    let s = if l > 0.5 {
        delta / (2.0 - max - min)
    } else {
        delta / (max + min)
    };

    let mut h = if (max - r).abs() < 0.001 {
        ((g - b) / delta) % 6.0
    } else if (max - g).abs() < 0.001 {
        (b - r) / delta + 2.0
    } else {
        (r - g) / delta + 4.0
    };

    h = h * 60.0;
    if h < 0.0 {
        h += 360.0;
    }

    // Apply shift
    h = (h + shift) % 360.0;
    if h < 0.0 {
        h += 360.0;
    }

    // Convert back to RGB
    let c = (1.0 - (2.0 * l - 1.0).abs()) * s;
    let x = c * (1.0 - ((h / 60.0) % 2.0 - 1.0).abs());
    let m = l - c / 2.0;

    let (r1, g1, b1) = if h < 60.0 {
        (c, x, 0.0)
    } else if h < 120.0 {
        (x, c, 0.0)
    } else if h < 180.0 {
        (0.0, c, x)
    } else if h < 240.0 {
        (0.0, x, c)
    } else if h < 300.0 {
        (x, 0.0, c)
    } else {
        (c, 0.0, x)
    };

    [
        Channel::from_normalized(r1 + m).value(),
        Channel::from_normalized(g1 + m).value(),
        Channel::from_normalized(b1 + m).value(),
        pixel[3],
    ]
}

// =============================================================================
// Buffer-level operations (composed from pixel operations)
// =============================================================================

/// Apply a pixel transformation to an entire buffer
pub fn map_buffer<F>(buffer: &ImageBuffer, f: F) -> ImageBuffer
where
    F: Fn(Pixel) -> Pixel,
{
    let mut result = Vec::with_capacity(buffer.data.len());
    let data_len = buffer.data.len();

    let mut i = 0;
    while i + 3 < data_len {
        let pixel = [
            buffer.data[i],
            buffer.data[i + 1],
            buffer.data[i + 2],
            buffer.data[i + 3],
        ];
        let transformed = f(pixel);
        result.extend_from_slice(&transformed);
        i += 4;
    }

    ImageBuffer::from_raw(buffer.width, buffer.height, result)
}

/// Convert buffer to grayscale
pub fn to_grayscale(buffer: &ImageBuffer) -> ImageBuffer {
    map_buffer(buffer, pixel_grayscale)
}

/// Apply sepia tone to buffer
pub fn apply_sepia(buffer: &ImageBuffer) -> ImageBuffer {
    map_buffer(buffer, pixel_sepia)
}

/// Invert buffer colors
pub fn invert_colors(buffer: &ImageBuffer) -> ImageBuffer {
    map_buffer(buffer, pixel_invert)
}

/// Adjust buffer brightness
pub fn adjust_brightness(buffer: &ImageBuffer, factor: f32) -> ImageBuffer {
    map_buffer(buffer, |p| pixel_brightness(p, factor))
}

/// Adjust buffer contrast
pub fn adjust_contrast(buffer: &ImageBuffer, factor: f32) -> ImageBuffer {
    map_buffer(buffer, |p| pixel_contrast(p, factor))
}

/// Adjust buffer saturation
pub fn adjust_saturation(buffer: &ImageBuffer, factor: f32) -> ImageBuffer {
    map_buffer(buffer, |p| pixel_saturation(p, factor))
}

/// Apply gamma correction to buffer
pub fn apply_gamma(buffer: &ImageBuffer, gamma: f32) -> ImageBuffer {
    map_buffer(buffer, |p| pixel_gamma(p, gamma))
}

/// Shift hue of entire buffer
pub fn shift_hue(buffer: &ImageBuffer, shift: f32) -> ImageBuffer {
    map_buffer(buffer, |p| pixel_hue_shift(p, shift))
}

/// Apply a color matrix to buffer
pub fn apply_matrix(buffer: &ImageBuffer, matrix: &[f32; 9]) -> ImageBuffer {
    map_buffer(buffer, |p| transform_rgb(p, matrix))
}

// =============================================================================
// Composable adjustment chains
// =============================================================================

/// A color adjustment that can be chained
#[derive(Debug, Clone)]
pub enum ColorAdjustment {
    Brightness(f32),
    Contrast(f32),
    Saturation(f32),
    Gamma(f32),
    HueShift(f32),
    Grayscale,
    Sepia,
    Invert,
    Matrix([f32; 9]),
}

impl ColorAdjustment {
    /// Apply this adjustment to a pixel
    pub fn apply_pixel(&self, pixel: Pixel) -> Pixel {
        match self {
            ColorAdjustment::Brightness(f) => pixel_brightness(pixel, *f),
            ColorAdjustment::Contrast(f) => pixel_contrast(pixel, *f),
            ColorAdjustment::Saturation(f) => pixel_saturation(pixel, *f),
            ColorAdjustment::Gamma(g) => pixel_gamma(pixel, *g),
            ColorAdjustment::HueShift(h) => pixel_hue_shift(pixel, *h),
            ColorAdjustment::Grayscale => pixel_grayscale(pixel),
            ColorAdjustment::Sepia => pixel_sepia(pixel),
            ColorAdjustment::Invert => pixel_invert(pixel),
            ColorAdjustment::Matrix(m) => transform_rgb(pixel, m),
        }
    }

    /// Apply this adjustment to a buffer
    pub fn apply_buffer(&self, buffer: &ImageBuffer) -> ImageBuffer {
        map_buffer(buffer, |p| self.apply_pixel(p))
    }
}

/// Apply a chain of adjustments to a buffer
pub fn apply_chain(buffer: &ImageBuffer, adjustments: &[ColorAdjustment]) -> ImageBuffer {
    if adjustments.is_empty() {
        return buffer.clone();
    }

    map_buffer(buffer, |mut pixel| {
        for adj in adjustments {
            pixel = adj.apply_pixel(pixel);
        }
        pixel
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_pixel_grayscale() {
        let red = [255, 0, 0, 255];
        let gray = pixel_grayscale(red);
        // Red should become ~76 (0.299 * 255)
        assert!(gray[0] > 70 && gray[0] < 80);
        assert_eq!(gray[0], gray[1]);
        assert_eq!(gray[1], gray[2]);
    }

    #[test]
    fn test_pixel_invert() {
        let pixel = [100, 150, 200, 255];
        let inverted = pixel_invert(pixel);
        assert_eq!(inverted[0], 155);
        assert_eq!(inverted[1], 105);
        assert_eq!(inverted[2], 55);
        assert_eq!(inverted[3], 255);
    }

    #[test]
    fn test_pixel_brightness() {
        let pixel = [100, 100, 100, 255];
        let brighter = pixel_brightness(pixel, 1.5);
        assert_eq!(brighter[0], 150);

        // Test clamping
        let bright = pixel_brightness(pixel, 3.0);
        assert_eq!(bright[0], 255);
    }

    #[test]
    fn test_buffer_grayscale() {
        let buffer = ImageBuffer::from_raw(2, 1, vec![255, 0, 0, 255, 0, 255, 0, 255]); // Red, Green

        let gray = to_grayscale(&buffer);
        // R and G channels should be equal (grayscale)
        assert_eq!(gray.data[0], gray.data[1]);
        assert_eq!(gray.data[4], gray.data[5]);
    }

    #[test]
    fn test_adjustment_chain() {
        let buffer = ImageBuffer::from_raw(1, 1, vec![128, 128, 128, 255]);

        let chain = vec![
            ColorAdjustment::Brightness(1.2),
            ColorAdjustment::Contrast(1.1),
        ];

        let result = apply_chain(&buffer, &chain);
        // Just verify it produces valid output
        assert_eq!(result.data.len(), 4);
    }
}
