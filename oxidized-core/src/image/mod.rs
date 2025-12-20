//! Image handling module for oxidized-core.
//!
//! This module contains pure data types and operations for image manipulation,
//! without any ECS or framework dependencies.
//!
//! # Structure
//!
//! - **buffer**: Entity types (ImageBuffer, ImageLayer, BlendMode)
//! - **processing**: Composable operations (pixel, blend, color, filter, fill)

pub mod buffer;
pub mod processing;

// Re-export buffer types (entities)
pub use buffer::{BlendMode, ImageBuffer, ImageLayer, Group, GroupItem};

// Re-export commonly used processing operations
pub use processing::{
    // Pixel primitives
    Pixel, PixelF32,
    // Blending
    blend_alpha, blend_mode, blend_buffers, blend_at,
    // Color adjustments
    to_grayscale, apply_sepia, invert_colors,
    adjust_brightness, adjust_contrast, adjust_saturation,
    // Filters
    gaussian_blur, box_blur, sharpen, emboss, edge_detect,
    // Fills
    flood_fill, fill_rect, fill_ellipse,
};
