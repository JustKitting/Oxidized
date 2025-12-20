//! Size tokens - predefined size constants

use crate::primitives::Size;

impl Size {
    // Icons
    pub const ICON_XS: Self = Self::square(12.0);
    pub const ICON_SM: Self = Self::square(16.0);
    pub const ICON_MD: Self = Self::square(24.0);
    pub const ICON_LG: Self = Self::square(32.0);
    pub const ICON_XL: Self = Self::square(48.0);

    // Buttons
    pub const BUTTON_SM: Self = Self::new(60.0, 24.0);
    pub const BUTTON_MD: Self = Self::new(80.0, 32.0);
    pub const BUTTON_LG: Self = Self::new(120.0, 40.0);

    // Tool buttons (square)
    pub const TOOL_SM: Self = Self::square(28.0);
    pub const TOOL_MD: Self = Self::square(36.0);
    pub const TOOL_LG: Self = Self::square(44.0);

    // Panels
    pub const PANEL_NARROW: Self = Self::new(200.0, 0.0);  // height auto
    pub const PANEL_MEDIUM: Self = Self::new(280.0, 0.0);
    pub const PANEL_WIDE: Self = Self::new(360.0, 0.0);
}
