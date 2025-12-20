//! Button - interactive clickable element

use crate::ui::elements::{Box, Icon, Spacer, Text};
use crate::primitives::{Color, Depth, Size};

/// Font metrics for size calculations
/// These are approximate values for a typical monospace/UI font
pub mod font_metrics {
    /// Average character width at font size 14.0
    pub const CHAR_WIDTH_14: f32 = 8.0;
    /// Character height at font size 14.0
    pub const CHAR_HEIGHT_14: f32 = 14.0;

    /// Calculate approximate text width for a given string and font size
    pub const fn text_width(char_count: usize, font_size: f32) -> f32 {
        let scale = font_size / 14.0;
        (char_count as f32) * CHAR_WIDTH_14 * scale
    }

    /// Calculate approximate text height for a given font size
    pub const fn text_height(font_size: f32) -> f32 {
        let scale = font_size / 14.0;
        CHAR_HEIGHT_14 * scale
    }
}

/// Button sizing mode
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ButtonSizing {
    /// Automatically size to fit content
    Auto,
    /// Fixed size (validated at creation)
    Fixed,
}

/// Button - interactive clickable element
///
/// Composed from: Text + Box (background) + Spacer (padding)
/// Click behavior is attached via systems, not encoded here.
#[derive(Debug, Clone, PartialEq)]
pub struct Button {
    /// Button label
    pub label: Text,
    /// Background box
    pub background: Box,
    /// Inner padding
    pub padding: Spacer,
    /// Optional icon
    pub icon: Option<Icon>,
    /// Sizing mode
    pub sizing: ButtonSizing,
}

impl Button {
    /// Default horizontal padding (each side)
    pub const PADDING_H: f32 = 12.0;
    /// Default vertical padding (each side)
    pub const PADDING_V: f32 = 6.0;
    /// Icon spacing from text
    pub const ICON_SPACING: f32 = 6.0;

    /// Create a new button with auto-sizing based on text
    pub fn new(label: impl Into<String>) -> Self {
        let label_str: String = label.into();
        let text = Text::label(&label_str);
        let size = Self::calculate_size(&label_str, text.font_size, None);

        Self {
            label: text,
            background: Box::new(size)
                .with_color(Color::SURFACE_2)
                .with_depth(Depth::CONTENT),
            padding: Spacer::invisible(Self::PADDING_H, Self::PADDING_V),
            icon: None,
            sizing: ButtonSizing::Auto,
        }
    }

    /// Create a button with a fixed size
    /// Panics if the size is too small to fit the text
    #[track_caller]
    pub fn with_fixed_size(label: impl Into<String>, width: f32, height: f32) -> Self {
        let label_str: String = label.into();
        let text = Text::label(&label_str);
        let min_size = Self::calculate_size(&label_str, text.font_size, None);

        if width < min_size.width {
            panic!(
                "Button width {} is too small for text '{}'. Minimum required: {}",
                width, label_str, min_size.width
            );
        }
        if height < min_size.height {
            panic!(
                "Button height {} is too small for text '{}'. Minimum required: {}",
                height, label_str, min_size.height
            );
        }

        Self {
            label: text,
            background: Box::new(Size::new(width, height))
                .with_color(Color::SURFACE_2)
                .with_depth(Depth::CONTENT),
            padding: Spacer::invisible(Self::PADDING_H, Self::PADDING_V),
            icon: None,
            sizing: ButtonSizing::Fixed,
        }
    }

    /// Calculate the minimum size needed for button content
    pub fn calculate_size(text: &str, font_size: f32, icon: Option<&Icon>) -> Size {
        let text_width = font_metrics::text_width(text.len(), font_size);
        let text_height = font_metrics::text_height(font_size);

        let icon_width = icon.map(|i| i.size.width + Self::ICON_SPACING).unwrap_or(0.0);

        let content_width = text_width + icon_width;
        let content_height = text_height;

        Size::new(
            content_width + Self::PADDING_H * 2.0,
            content_height + Self::PADDING_V * 2.0,
        )
    }

    /// Get the minimum size required for this button
    pub fn min_size(&self) -> Size {
        Self::calculate_size(&self.label.content, self.label.font_size, self.icon.as_ref())
    }

    /// Recalculate and apply auto-sizing
    pub fn auto_size(mut self) -> Self {
        let size = self.min_size();
        self.background.size = size;
        self.sizing = ButtonSizing::Auto;
        self
    }

    pub fn with_icon(mut self, icon: Icon) -> Self {
        self.icon = Some(icon);
        // Recalculate size if auto-sizing
        if self.sizing == ButtonSizing::Auto {
            self.background.size = self.min_size();
        }
        self
    }

    pub fn with_color(mut self, color: Color) -> Self {
        self.background.color = color;
        self
    }

    /// Set explicit size (validates that text fits)
    #[track_caller]
    pub fn with_size(mut self, size: Size) -> Self {
        let min = self.min_size();
        if size.width < min.width {
            panic!(
                "Button width {} is too small for text '{}'. Minimum required: {}",
                size.width, self.label.content, min.width
            );
        }
        if size.height < min.height {
            panic!(
                "Button height {} is too small for text '{}'. Minimum required: {}",
                size.height, self.label.content, min.height
            );
        }
        self.background.size = size;
        self.sizing = ButtonSizing::Fixed;
        self
    }

    /// Set size without validation (use when you know what you're doing)
    pub fn with_size_unchecked(mut self, size: Size) -> Self {
        self.background.size = size;
        self.sizing = ButtonSizing::Fixed;
        self
    }

    pub fn with_font_size(mut self, font_size: f32) -> Self {
        self.label.font_size = font_size;
        // Recalculate size if auto-sizing
        if self.sizing == ButtonSizing::Auto {
            self.background.size = self.min_size();
        }
        self
    }

    /// Primary action button (accent color)
    pub fn primary(label: impl Into<String>) -> Self {
        Self::new(label).with_color(Color::ACCENT)
    }

    /// Danger/destructive button
    pub fn danger(label: impl Into<String>) -> Self {
        Self::new(label).with_color(Color::DANGER)
    }

    /// Success button
    pub fn success(label: impl Into<String>) -> Self {
        Self::new(label).with_color(Color::SUCCESS)
    }

    /// Icon-only button (small, square)
    pub fn icon_button(icon: Icon) -> Self {
        let size = Size::new(
            icon.size.width + Self::PADDING_H * 2.0,
            icon.size.height + Self::PADDING_V * 2.0,
        );
        Self {
            label: Text::new(""),
            background: Box::new(size)
                .with_color(Color::SURFACE_2),
            padding: Spacer::invisible(Self::PADDING_H, Self::PADDING_V),
            icon: Some(icon),
            sizing: ButtonSizing::Auto,
        }
    }

    /// Tool button (toolbar style)
    pub fn tool(icon: Icon) -> Self {
        Self::icon_button(icon)
            .with_color(Color::SURFACE_1)
    }

    /// Menu item button (full width, left-aligned)
    pub fn menu_item(label: impl Into<String>) -> Self {
        Self::new(label)
            .with_color(Color::SURFACE_2)
            .with_font_size(13.0)
    }
}

impl Default for Button {
    fn default() -> Self {
        Self::new("Button")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn button_auto_sizes() {
        let short = Button::new("OK");
        let long = Button::new("Cancel Changes");

        assert!(long.background.size.width > short.background.size.width);
    }

    #[test]
    fn button_min_size_calculation() {
        let btn = Button::new("Test");
        let min = btn.min_size();

        // Should include padding
        assert!(min.width > font_metrics::text_width(4, 14.0));
        assert!(min.height > font_metrics::text_height(14.0));
    }

    #[test]
    fn button_with_valid_fixed_size() {
        let btn = Button::with_fixed_size("OK", 100.0, 40.0);
        assert_eq!(btn.background.size.width, 100.0);
        assert_eq!(btn.background.size.height, 40.0);
    }

    #[test]
    #[should_panic(expected = "too small")]
    fn button_rejects_too_small_width() {
        let _ = Button::with_fixed_size("This is a long label", 20.0, 40.0);
    }

    #[test]
    #[should_panic(expected = "too small")]
    fn button_rejects_too_small_height() {
        let _ = Button::with_fixed_size("OK", 100.0, 5.0);
    }

    #[test]
    fn button_builder() {
        let btn = Button::primary("Save");

        assert_eq!(btn.label.content, "Save");
        assert_eq!(btn.background.color, Color::ACCENT);
    }

    #[test]
    fn button_with_icon_resizes() {
        let btn_no_icon = Button::new("Save");
        let btn_with_icon = Button::new("Save").with_icon(Icon::small("disk"));

        assert!(btn_with_icon.background.size.width > btn_no_icon.background.size.width);
    }
}
