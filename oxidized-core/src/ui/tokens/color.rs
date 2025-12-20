//! Color tokens - predefined color constants

use crate::primitives::Color;

impl Color {
    // Surfaces (dark theme hierarchy)
    pub const SURFACE_0: Self = Self::rgb(0.12, 0.12, 0.12); // Darkest (menu bar)
    pub const SURFACE_1: Self = Self::rgb(0.18, 0.18, 0.18); // Containers
    pub const SURFACE_2: Self = Self::rgb(0.22, 0.22, 0.22); // Panels
    pub const SURFACE_3: Self = Self::rgb(0.28, 0.28, 0.28); // Elevated/hover

    // Semantic colors
    pub const ACCENT: Self = Self::rgb(0.3, 0.5, 0.9);       // Primary action
    pub const ACCENT_HOVER: Self = Self::rgb(0.4, 0.6, 1.0); // Primary hover
    pub const SUCCESS: Self = Self::rgb(0.3, 0.7, 0.4);      // Success state
    pub const WARNING: Self = Self::rgb(0.9, 0.7, 0.2);      // Warning state
    pub const DANGER: Self = Self::rgb(0.8, 0.3, 0.3);       // Error/destructive

    // Text colors
    pub const TEXT: Self = Self::rgb(0.92, 0.92, 0.92);           // Default text (alias for TEXT_PRIMARY)
    pub const TEXT_PRIMARY: Self = Self::rgb(0.92, 0.92, 0.92);   // Primary text
    pub const TEXT_SECONDARY: Self = Self::rgb(0.65, 0.65, 0.65); // Secondary text
    pub const TEXT_DISABLED: Self = Self::rgb(0.45, 0.45, 0.45);  // Disabled text

    // Canvas
    pub const CANVAS_BG: Self = Self::rgb(0.25, 0.25, 0.25);      // Canvas background
    pub const CHECKERBOARD_LIGHT: Self = Self::rgb(0.6, 0.6, 0.6);
    pub const CHECKERBOARD_DARK: Self = Self::rgb(0.4, 0.4, 0.4);

    // Pure colors are in primitives::Color (BLACK, WHITE, RED, GREEN, BLUE, TRANSPARENT)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn surface_hierarchy() {
        // Verify surfaces get progressively lighter
        assert!(Color::SURFACE_0.r() < Color::SURFACE_1.r());
        assert!(Color::SURFACE_1.r() < Color::SURFACE_2.r());
        assert!(Color::SURFACE_2.r() < Color::SURFACE_3.r());
    }
}
