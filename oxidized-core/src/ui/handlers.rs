//! UI Handler Types
//!
//! Types used for UI interaction handling in the lens-based DSL.
//! These are data types only - no thunk-pattern Input/Output structs.

// =============================================================================
// Slider Types
// =============================================================================

/// Which slider type is being interacted with
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SliderType {
    BrushSize,
    BrushHardness,
    BrushOpacity,
    Brightness,
    Contrast,
    Saturation,
}

// =============================================================================
// Tool Types
// =============================================================================

/// Tool types that can be switched to via keyboard or UI
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ToolSwitch {
    Brush,
    Eraser,
    Move,
    Zoom,
    ColorPicker,
    Text,
    Rectangle,
    Rotate,
    Reflect,
    Gradient,
    RectangularSelection,
    EllipticalSelection,
}

// =============================================================================
// Key Codes (Bevy-decoupled)
// =============================================================================

/// Key codes for keyboard handling (mirrors Bevy's but decoupled)
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum KeyCode {
    KeyB, KeyE, KeyV, KeyZ, KeyI, KeyT, KeyR, KeyF, KeyG, KeyM, KeyN,
    Home, Digit0, Digit1, Digit2, Digit3, Digit4, Digit5, Digit6, Digit7, Digit8, Digit9,
    BracketLeft, BracketRight,
    ShiftLeft, ShiftRight, ControlLeft, ControlRight,
}
