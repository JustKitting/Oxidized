//! Spacer tokens - predefined spacing constants

use crate::primitives::Color;
use crate::ui::elements::Spacer;

impl Spacer {
    /// 4px invisible spacer
    pub fn xs() -> Self {
        Self::invisible(4.0, 4.0)
    }

    /// 8px invisible spacer
    pub fn sm() -> Self {
        Self::invisible(8.0, 8.0)
    }

    /// 16px invisible spacer
    pub fn md() -> Self {
        Self::invisible(16.0, 16.0)
    }

    /// 24px invisible spacer
    pub fn lg() -> Self {
        Self::invisible(24.0, 24.0)
    }

    /// 32px invisible spacer
    pub fn xl() -> Self {
        Self::invisible(32.0, 32.0)
    }

    /// Horizontal spacer (width only)
    pub fn h(width: f32) -> Self {
        Self::invisible(width, 0.0)
    }

    /// Vertical spacer (height only)
    pub fn v(height: f32) -> Self {
        Self::invisible(0.0, height)
    }

    /// Divider line (1px, visible)
    pub fn divider_h(width: f32) -> Self {
        Self::visible(width, 1.0, Color::SURFACE_3)
    }

    /// Divider line (1px, visible)
    pub fn divider_v(height: f32) -> Self {
        Self::visible(1.0, height, Color::SURFACE_3)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spacer_sizes() {
        assert_eq!(Spacer::xs().size.width, 4.0);
        assert_eq!(Spacer::sm().size.width, 8.0);
        assert_eq!(Spacer::md().size.width, 16.0);
        assert_eq!(Spacer::lg().size.width, 24.0);
    }
}
