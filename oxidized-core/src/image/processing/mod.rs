//! Image processing operations.
//!
//! This module contains composable operations on images:
//! - `pixel` - Lowest-level pixel primitives
//! - `blend` - Pixel and buffer blending
//! - `color` - Color adjustments (brightness, contrast, etc.)
//! - `filter` - Convolution-based filters (blur, sharpen, etc.)
//! - `fill` - Region filling operations
//!
//! All operations are pure functions that take data and return new data.
//! They compose: you can chain `grayscale |> brightness |> blur`.

pub mod pixel;
pub mod blend;
pub mod color;
pub mod filter;
pub mod fill;

// Re-export commonly used items for convenience
pub use pixel::{Pixel, PixelF32};
pub use blend::{blend_alpha, blend_mode, blend_buffers, blend_at};
pub use color::{
    to_grayscale, apply_sepia, invert_colors,
    adjust_brightness, adjust_contrast, adjust_saturation,
    apply_gamma, shift_hue, apply_chain, ColorAdjustment,
};
pub use filter::{
    Kernel, convolve,
    gaussian_blur, box_blur, sharpen, emboss, edge_detect, unsharp_mask,
};
pub use fill::{
    flood_fill, fill_rect, fill_ellipse, fill_gradient, fill_pattern,
    GradientDirection,
};
