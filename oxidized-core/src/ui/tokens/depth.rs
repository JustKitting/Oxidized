//! Depth tokens - predefined z-order constants

use crate::primitives::Depth;

impl Depth {
    pub const BACKGROUND: Self = Self(-100);   // Behind everything
    pub const CANVAS: Self = Self(0);          // Main canvas
    pub const CONTENT: Self = Self(10);        // Normal content
    pub const PANEL: Self = Self(50);          // Side panels
    pub const TOOLBAR: Self = Self(60);        // Toolbars
    pub const DROPDOWN: Self = Self(100);      // Dropdowns/menus
    pub const OVERLAY: Self = Self(150);       // Overlays
    pub const MODAL: Self = Self(200);         // Modal dialogs
    pub const TOOLTIP: Self = Self(250);       // Tooltips (highest)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn depth_ordering() {
        assert!(Depth::BACKGROUND.value() < Depth::CANVAS.value());
        assert!(Depth::CANVAS.value() < Depth::CONTENT.value());
        assert!(Depth::CONTENT.value() < Depth::MODAL.value());
        assert!(Depth::MODAL.value() < Depth::TOOLTIP.value());
    }
}
