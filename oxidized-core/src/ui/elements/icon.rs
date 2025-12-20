//! Icon - a small visual symbol

use crate::primitives::{Color, Opacity, Size};

/// Icon - a small visual symbol
///
/// Composed from: Color + Opacity + Size
/// Represents an icon (glyph, image, or symbol).
#[derive(Debug, Clone, PartialEq)]
pub struct Icon {
    /// Icon identifier (name or path)
    pub id: String,
    /// Icon color (for monochrome icons)
    pub color: Color,
    /// Icon opacity
    pub opacity: Opacity,
    /// Icon size
    pub size: Size,
}

impl Icon {
    pub fn new(id: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            color: Color::TEXT_PRIMARY,
            opacity: Opacity::new(1.0),
            size: Size::ICON_MD,
        }
    }

    pub fn with_color(mut self, color: Color) -> Self {
        self.color = color;
        self
    }

    pub fn with_opacity(mut self, opacity: Opacity) -> Self {
        self.opacity = opacity;
        self
    }

    pub fn with_size(mut self, size: Size) -> Self {
        self.size = size;
        self
    }

    /// Small icon (16px)
    pub fn small(id: impl Into<String>) -> Self {
        Self::new(id).with_size(Size::ICON_SM)
    }

    /// Medium icon (24px) - default
    pub fn medium(id: impl Into<String>) -> Self {
        Self::new(id).with_size(Size::ICON_MD)
    }

    /// Large icon (32px)
    pub fn large(id: impl Into<String>) -> Self {
        Self::new(id).with_size(Size::ICON_LG)
    }
}

impl Default for Icon {
    fn default() -> Self {
        Self::new("")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn icon_sizes() {
        assert_eq!(Icon::small("brush").size, Size::ICON_SM);
        assert_eq!(Icon::medium("brush").size, Size::ICON_MD);
        assert_eq!(Icon::large("brush").size, Size::ICON_LG);
    }
}
