//! MenuItem - compact menu entry for dropdowns

use crate::ui::elements::{Icon, Text};
use crate::primitives::{Color, Size};
use super::button::font_metrics;

/// Text alignment within the menu item
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub enum Alignment {
    #[default]
    Left,
    Center,
    Right,
}

/// MenuItem - compact left-aligned menu entry
///
/// Designed for dropdown menus and context menus.
/// Tighter spacing than Button, left-aligned text.
#[derive(Debug, Clone, PartialEq)]
pub struct MenuItem {
    /// Item label
    pub label: Text,
    /// Optional keyboard shortcut display
    pub shortcut: Option<String>,
    /// Optional icon (left side)
    pub icon: Option<Icon>,
    /// Background color
    pub color: Color,
    /// Hover color
    pub hover_color: Color,
    /// Item width (height is auto-calculated)
    pub width: f32,
    /// Text alignment
    pub alignment: Alignment,
    /// Whether this item is enabled
    pub enabled: bool,
}

impl MenuItem {
    /// Horizontal padding (each side)
    pub const PADDING_H: f32 = 8.0;
    /// Vertical padding (each side)
    pub const PADDING_V: f32 = 4.0;
    /// Space between icon and text
    pub const ICON_SPACING: f32 = 6.0;
    /// Space between label and shortcut
    pub const SHORTCUT_SPACING: f32 = 24.0;
    /// Default menu width
    pub const DEFAULT_WIDTH: f32 = 200.0;
    /// Font size for menu items
    pub const FONT_SIZE: f32 = 13.0;

    /// Create a new menu item
    pub fn new(label: impl Into<String>) -> Self {
        let label_str: String = label.into();
        Self {
            label: Text::new(&label_str).with_font_size(Self::FONT_SIZE),
            shortcut: None,
            icon: None,
            color: Color::SURFACE_2,
            hover_color: Color::ACCENT,
            width: Self::DEFAULT_WIDTH,
            alignment: Alignment::Left,
            enabled: true,
        }
    }

    /// Create a menu item with a keyboard shortcut
    pub fn with_shortcut(label: impl Into<String>, shortcut: impl Into<String>) -> Self {
        Self::new(label).shortcut(shortcut)
    }

    /// Add a keyboard shortcut
    pub fn shortcut(mut self, shortcut: impl Into<String>) -> Self {
        self.shortcut = Some(shortcut.into());
        self
    }

    /// Add an icon
    pub fn with_icon(mut self, icon: Icon) -> Self {
        self.icon = Some(icon);
        self
    }

    /// Set the width
    pub fn with_width(mut self, width: f32) -> Self {
        self.width = width;
        self
    }

    /// Set background color
    pub fn with_color(mut self, color: Color) -> Self {
        self.color = color;
        self
    }

    /// Set hover color
    pub fn with_hover_color(mut self, color: Color) -> Self {
        self.hover_color = color;
        self
    }

    /// Set enabled state
    pub fn with_enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    /// Disable this item
    pub fn disabled(mut self) -> Self {
        self.enabled = false;
        self
    }

    /// Calculate the height based on content
    pub fn height(&self) -> f32 {
        let text_height = font_metrics::text_height(Self::FONT_SIZE);
        let icon_height = self.icon.as_ref().map(|i| i.size.height).unwrap_or(0.0);
        let content_height = text_height.max(icon_height);
        content_height + Self::PADDING_V * 2.0
    }

    /// Calculate minimum width needed for content
    pub fn min_width(&self) -> f32 {
        let icon_width = self.icon.as_ref()
            .map(|i| i.size.width + Self::ICON_SPACING)
            .unwrap_or(0.0);

        let label_width = font_metrics::text_width(self.label.content.len(), Self::FONT_SIZE);

        let shortcut_width = self.shortcut.as_ref()
            .map(|s| Self::SHORTCUT_SPACING + font_metrics::text_width(s.len(), Self::FONT_SIZE))
            .unwrap_or(0.0);

        icon_width + label_width + shortcut_width + Self::PADDING_H * 2.0
    }

    /// Get the size of this menu item
    pub fn size(&self) -> Size {
        Size::new(self.width, self.height())
    }

    /// Create a separator (horizontal line)
    pub fn separator() -> MenuSeparator {
        MenuSeparator {
            color: Color::SURFACE_3,
            height: 1.0,
            margin_v: 4.0,
        }
    }
}

impl Default for MenuItem {
    fn default() -> Self {
        Self::new("Menu Item")
    }
}

/// Menu separator - a horizontal dividing line
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MenuSeparator {
    pub color: Color,
    pub height: f32,
    pub margin_v: f32,
}

impl MenuSeparator {
    /// Total height including margins
    pub fn total_height(&self) -> f32 {
        self.height + self.margin_v * 2.0
    }
}

impl Default for MenuSeparator {
    fn default() -> Self {
        MenuItem::separator()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn menu_item_sizing() {
        let item = MenuItem::new("Open");
        assert!(item.height() > 0.0);
        assert!(item.min_width() > 0.0);
    }

    #[test]
    fn menu_item_with_shortcut() {
        let item = MenuItem::with_shortcut("Save", "Ctrl+S");
        assert!(item.shortcut.is_some());
        assert_eq!(item.shortcut.unwrap(), "Ctrl+S");
    }

    #[test]
    fn menu_item_min_width_includes_shortcut() {
        let without = MenuItem::new("Save");
        let with = MenuItem::with_shortcut("Save", "Ctrl+S");

        assert!(with.min_width() > without.min_width());
    }

    #[test]
    fn separator_height() {
        let sep = MenuItem::separator();
        assert_eq!(sep.total_height(), 9.0); // 1 + 4*2
    }
}
