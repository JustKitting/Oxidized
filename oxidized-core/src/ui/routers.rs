//! UI Utility Functions
//!
//! Pure utility functions for UI operations. These are simple transformations
//! that can be used directly or wrapped by UIAction implementations.

use crate::BlendMode;
use super::adjustments::{ImageAdjustments, reset_adjustments as reset_adj};
use super::handlers::ToolSwitch;

// =============================================================================
// Tool Utilities
// =============================================================================

/// Check if a tool allows canvas panning
pub fn tool_allows_panning(tool: ToolSwitch) -> bool {
    !matches!(
        tool,
        ToolSwitch::Brush
            | ToolSwitch::Eraser
            | ToolSwitch::RectangularSelection
            | ToolSwitch::EllipticalSelection
    )
}

// =============================================================================
// Adjustment History
// =============================================================================

/// Push to history stack, returns (new_undo_stack, cleared_redo_stack)
pub fn push_history(
    mut undo_stack: Vec<ImageAdjustments>,
    current: ImageAdjustments,
    max_size: usize,
) -> (Vec<ImageAdjustments>, Vec<ImageAdjustments>) {
    undo_stack.push(current);
    if undo_stack.len() > max_size {
        undo_stack.remove(0);
    }
    (undo_stack, Vec::new()) // Clear redo
}

/// Reset adjustments to defaults
pub fn reset_adjustments() -> ImageAdjustments {
    reset_adj()
}

// =============================================================================
// Layer Utilities
// =============================================================================

/// Toggle visibility (simple boolean flip)
pub fn toggle_visibility(visible: bool) -> bool {
    !visible
}

/// Toggle lock (simple boolean flip)
pub fn toggle_lock(locked: bool) -> bool {
    !locked
}

/// Cycle to next blend mode
pub fn cycle_blend_mode(mode: BlendMode) -> BlendMode {
    match mode {
        BlendMode::Normal => BlendMode::Multiply,
        BlendMode::Multiply => BlendMode::Screen,
        BlendMode::Screen => BlendMode::Overlay,
        BlendMode::Overlay => BlendMode::SoftLight,
        BlendMode::SoftLight => BlendMode::HardLight,
        BlendMode::HardLight => BlendMode::ColorDodge,
        BlendMode::ColorDodge => BlendMode::ColorBurn,
        BlendMode::ColorBurn => BlendMode::Darken,
        BlendMode::Darken => BlendMode::Lighten,
        BlendMode::Lighten => BlendMode::Hue,
        BlendMode::Hue => BlendMode::Saturation,
        BlendMode::Saturation => BlendMode::Color,
        BlendMode::Color => BlendMode::Luminosity,
        BlendMode::Luminosity => BlendMode::Normal,
    }
}

/// Cycle through preset layer names
pub fn cycle_layer_name(current_name: &str) -> &'static str {
    match current_name {
        "Layer" => "Background",
        "Background" => "Foreground",
        "Foreground" => "Effect",
        "Effect" => "Mask",
        "Mask" => "Adjustment",
        _ => "Layer",
    }
}

/// Move layer up in stack - returns new index or None if can't move
pub fn move_layer_up(current_index: usize) -> Option<usize> {
    current_index.checked_sub(1)
}

/// Move layer down in stack - returns new index or None if can't move
pub fn move_layer_down(current_index: usize, stack_len: usize) -> Option<usize> {
    if current_index + 1 < stack_len {
        Some(current_index + 1)
    } else {
        None
    }
}

/// Generate a new layer name based on count
pub fn new_layer_name(count: usize) -> String {
    format!("Layer {}", count + 1)
}

/// Generate a duplicated layer name
pub fn duplicate_layer_name(original: &str) -> String {
    format!("{} Copy", original)
}

// =============================================================================
// Backwards Compatibility Aliases
// =============================================================================

// Keep these for now to avoid breaking existing code
pub use self::push_history as route_push_history;
pub use self::reset_adjustments as route_reset_adjustments;
pub use self::cycle_blend_mode as route_cycle_blend_mode;
pub use self::move_layer_up as route_move_layer_up;
pub use self::move_layer_down as route_move_layer_down;
pub use self::new_layer_name as route_new_layer_name;
pub use self::duplicate_layer_name as route_duplicate_layer_name;
