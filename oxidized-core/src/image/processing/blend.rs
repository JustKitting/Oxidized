//! Pixel and buffer blending operations.
//!
//! All blend modes follow the Porter-Duff compositing model.
//! These operations compose: blend two pixels → blend two buffers.
//!
//! Uses Channel for type-safe saturation instead of raw clamping.

use super::pixel::Pixel;
use crate::image::buffer::{BlendMode, ImageBuffer};
use crate::primitives::Channel;

/// Blend two pixels with simple alpha interpolation
#[inline]
pub fn blend_alpha(base: Pixel, overlay: Pixel, alpha: f32) -> Pixel {
    let inv_alpha = 1.0 - alpha;
    [
        (base[0] as f32 * inv_alpha + overlay[0] as f32 * alpha) as u8,
        (base[1] as f32 * inv_alpha + overlay[1] as f32 * alpha) as u8,
        (base[2] as f32 * inv_alpha + overlay[2] as f32 * alpha) as u8,
        base[3].max(overlay[3]),
    ]
}

/// Blend two pixels using the specified blend mode
pub fn blend_mode(base: Pixel, overlay: Pixel, mode: BlendMode) -> Pixel {
    match mode {
        BlendMode::Normal => blend_normal(base, overlay),
        BlendMode::Multiply => blend_multiply(base, overlay),
        BlendMode::Screen => blend_screen(base, overlay),
        BlendMode::Overlay => blend_overlay(base, overlay),
        BlendMode::SoftLight => blend_soft_light(base, overlay),
        BlendMode::HardLight => blend_hard_light(base, overlay),
        BlendMode::ColorDodge => blend_color_dodge(base, overlay),
        BlendMode::ColorBurn => blend_color_burn(base, overlay),
        BlendMode::Darken => blend_darken(base, overlay),
        BlendMode::Lighten => blend_lighten(base, overlay),
        _ => blend_normal(base, overlay),
    }
}

// =============================================================================
// Individual blend mode implementations
// =============================================================================

/// Normal blend: overlay replaces base based on alpha
#[inline]
pub fn blend_normal(base: Pixel, overlay: Pixel) -> Pixel {
    let alpha = overlay[3] as f32 / 255.0;
    let inv_alpha = 1.0 - alpha;

    [
        (overlay[0] as f32 * alpha + base[0] as f32 * inv_alpha) as u8,
        (overlay[1] as f32 * alpha + base[1] as f32 * inv_alpha) as u8,
        (overlay[2] as f32 * alpha + base[2] as f32 * inv_alpha) as u8,
        base[3].max(overlay[3]),
    ]
}

/// Multiply: darkens the image (good for shadows)
#[inline]
pub fn blend_multiply(base: Pixel, overlay: Pixel) -> Pixel {
    [
        ((base[0] as u16 * overlay[0] as u16) / 255) as u8,
        ((base[1] as u16 * overlay[1] as u16) / 255) as u8,
        ((base[2] as u16 * overlay[2] as u16) / 255) as u8,
        base[3].max(overlay[3]),
    ]
}

/// Screen: lightens the image (opposite of multiply)
#[inline]
pub fn blend_screen(base: Pixel, overlay: Pixel) -> Pixel {
    [
        255 - ((255 - base[0]) as u16 * (255 - overlay[0]) as u16 / 255) as u8,
        255 - ((255 - base[1]) as u16 * (255 - overlay[1]) as u16 / 255) as u8,
        255 - ((255 - base[2]) as u16 * (255 - overlay[2]) as u16 / 255) as u8,
        base[3].max(overlay[3]),
    ]
}

/// Overlay: combines multiply and screen
#[inline]
pub fn blend_overlay(base: Pixel, overlay: Pixel) -> Pixel {
    fn channel(b: u8, o: u8) -> u8 {
        if b < 128 {
            ((2 * b as u16 * o as u16) / 255) as u8
        } else {
            255 - ((2 * (255 - b) as u16 * (255 - o) as u16) / 255) as u8
        }
    }

    [
        channel(base[0], overlay[0]),
        channel(base[1], overlay[1]),
        channel(base[2], overlay[2]),
        base[3].max(overlay[3]),
    ]
}

/// Soft light: gentler version of overlay
#[inline]
pub fn blend_soft_light(base: Pixel, overlay: Pixel) -> Pixel {
    fn channel(b: f32, o: f32) -> u8 {
        let b_norm = b / 255.0;
        let o_norm = o / 255.0;

        let result = if o_norm <= 0.5 {
            b_norm - (1.0 - 2.0 * o_norm) * b_norm * (1.0 - b_norm)
        } else {
            let d = if b_norm <= 0.25 {
                ((16.0 * b_norm - 12.0) * b_norm + 4.0) * b_norm
            } else {
                b_norm.sqrt()
            };
            b_norm + (2.0 * o_norm - 1.0) * (d - b_norm)
        };

        Channel::from_normalized(result).value()
    }

    [
        channel(base[0] as f32, overlay[0] as f32),
        channel(base[1] as f32, overlay[1] as f32),
        channel(base[2] as f32, overlay[2] as f32),
        base[3].max(overlay[3]),
    ]
}

/// Hard light: inverse of overlay
#[inline]
pub fn blend_hard_light(base: Pixel, overlay: Pixel) -> Pixel {
    fn channel(b: u8, o: u8) -> u8 {
        if o < 128 {
            ((2 * b as u16 * o as u16) / 255) as u8
        } else {
            255 - ((2 * (255 - b) as u16 * (255 - o) as u16) / 255) as u8
        }
    }

    [
        channel(base[0], overlay[0]),
        channel(base[1], overlay[1]),
        channel(base[2], overlay[2]),
        base[3].max(overlay[3]),
    ]
}

/// Color dodge: brightens base color
#[inline]
pub fn blend_color_dodge(base: Pixel, overlay: Pixel) -> Pixel {
    fn channel(b: u8, o: u8) -> u8 {
        if o >= 255 {
            255
        } else {
            ((b as u16 * 255) / (255 - o as u16)).min(255) as u8
        }
    }

    [
        channel(base[0], overlay[0]),
        channel(base[1], overlay[1]),
        channel(base[2], overlay[2]),
        base[3].max(overlay[3]),
    ]
}

/// Color burn: darkens base color
#[inline]
pub fn blend_color_burn(base: Pixel, overlay: Pixel) -> Pixel {
    fn channel(b: u8, o: u8) -> u8 {
        if o == 0 {
            0
        } else {
            255 - (((255 - b as u16) * 255) / o as u16).min(255) as u8
        }
    }

    [
        channel(base[0], overlay[0]),
        channel(base[1], overlay[1]),
        channel(base[2], overlay[2]),
        base[3].max(overlay[3]),
    ]
}

/// Darken: keeps the darker pixel
#[inline]
pub fn blend_darken(base: Pixel, overlay: Pixel) -> Pixel {
    [
        base[0].min(overlay[0]),
        base[1].min(overlay[1]),
        base[2].min(overlay[2]),
        base[3].max(overlay[3]),
    ]
}

/// Lighten: keeps the lighter pixel
#[inline]
pub fn blend_lighten(base: Pixel, overlay: Pixel) -> Pixel {
    [
        base[0].max(overlay[0]),
        base[1].max(overlay[1]),
        base[2].max(overlay[2]),
        base[3].max(overlay[3]),
    ]
}

// =============================================================================
// Buffer-level operations (composed from pixel operations)
// =============================================================================

/// Blend two buffers together using a blend mode and opacity
pub fn blend_buffers(
    base: &ImageBuffer,
    overlay: &ImageBuffer,
    mode: BlendMode,
    opacity: f32,
) -> ImageBuffer {
    let min_width = base.width.min(overlay.width);
    let min_height = base.height.min(overlay.height);

    let mut result = Vec::with_capacity((min_width * min_height * 4) as usize);

    for y in 0..min_height {
        for x in 0..min_width {
            let base_idx = ((y * base.width + x) * 4) as usize;
            let overlay_idx = ((y * overlay.width + x) * 4) as usize;

            let base_pixel = [
                base.data[base_idx],
                base.data[base_idx + 1],
                base.data[base_idx + 2],
                base.data[base_idx + 3],
            ];

            let overlay_pixel = [
                overlay.data[overlay_idx],
                overlay.data[overlay_idx + 1],
                overlay.data[overlay_idx + 2],
                (overlay.data[overlay_idx + 3] as f32 * opacity) as u8,
            ];

            let blended = blend_mode(base_pixel, overlay_pixel, mode);

            result.extend_from_slice(&blended);
        }
    }

    ImageBuffer::from_raw(min_width, min_height, result)
}

/// Blend overlay buffer onto base at a specific position
pub fn blend_at(
    base: &ImageBuffer,
    overlay: &ImageBuffer,
    x: i32,
    y: i32,
    mode: BlendMode,
    opacity: f32,
) -> ImageBuffer {
    let mut result = base.clone();

    for oy in 0..overlay.height as i32 {
        for ox in 0..overlay.width as i32 {
            let bx = x + ox;
            let by = y + oy;

            if bx < 0 || bx >= base.width as i32 || by < 0 || by >= base.height as i32 {
                continue;
            }

            let base_idx = ((by as u32 * base.width + bx as u32) * 4) as usize;
            let overlay_idx = ((oy as u32 * overlay.width + ox as u32) * 4) as usize;

            let base_pixel = [
                base.data[base_idx],
                base.data[base_idx + 1],
                base.data[base_idx + 2],
                base.data[base_idx + 3],
            ];

            let overlay_pixel = [
                overlay.data[overlay_idx],
                overlay.data[overlay_idx + 1],
                overlay.data[overlay_idx + 2],
                (overlay.data[overlay_idx + 3] as f32 * opacity) as u8,
            ];

            let blended = blend_mode(base_pixel, overlay_pixel, mode);

            result.data[base_idx] = blended[0];
            result.data[base_idx + 1] = blended[1];
            result.data[base_idx + 2] = blended[2];
            result.data[base_idx + 3] = blended[3];
        }
    }

    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_blend_normal_full_alpha() {
        let base = [100, 100, 100, 255];
        let overlay = [200, 200, 200, 255];

        let result = blend_normal(base, overlay);
        assert_eq!(result[0], 200);
        assert_eq!(result[1], 200);
        assert_eq!(result[2], 200);
    }

    #[test]
    fn test_blend_normal_half_alpha() {
        let base = [0, 0, 0, 255];
        let overlay = [200, 200, 200, 127];

        let result = blend_normal(base, overlay);
        // 127/255 ≈ 0.498, so result ≈ 200 * 0.498 ≈ 99
        assert!(result[0] > 90 && result[0] < 110);
    }

    #[test]
    fn test_blend_multiply() {
        let white = [255, 255, 255, 255];
        let gray = [128, 128, 128, 255];

        let result = blend_multiply(white, gray);
        assert_eq!(result[0], 128);
    }

    #[test]
    fn test_blend_screen() {
        let black = [0, 0, 0, 255];
        let gray = [128, 128, 128, 255];

        let result = blend_screen(black, gray);
        assert_eq!(result[0], 128);
    }

    #[test]
    fn test_blend_darken() {
        let a = [100, 200, 50, 255];
        let b = [150, 100, 100, 255];

        let result = blend_darken(a, b);
        assert_eq!(result[0], 100);
        assert_eq!(result[1], 100);
        assert_eq!(result[2], 50);
    }

    #[test]
    fn test_blend_lighten() {
        let a = [100, 200, 50, 255];
        let b = [150, 100, 100, 255];

        let result = blend_lighten(a, b);
        assert_eq!(result[0], 150);
        assert_eq!(result[1], 200);
        assert_eq!(result[2], 100);
    }
}
