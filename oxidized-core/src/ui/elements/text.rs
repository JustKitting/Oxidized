//! Text - a string rendered with visual properties

use crate::primitives::{Color, Opacity};
use super::Spacer;

/// Text - a string rendered with visual properties
///
/// Composed from: Color + Opacity + Size + Spacer
/// Position/transform handled by Bevy's Transform.
#[derive(Debug, Clone, PartialEq)]
pub struct Text {
    /// The text content
    pub content: String,
    /// Text color
    pub color: Color,
    /// Text opacity
    pub opacity: Opacity,
    /// Font size (height determines size, width is auto)
    pub font_size: f32,
    /// Letter spacing
    pub letter_spacing: Spacer,
    /// Line height spacing
    pub line_spacing: Spacer,
}

impl Text {
    pub fn new(content: impl Into<String>) -> Self {
        Self {
            content: content.into(),
            color: Color::TEXT_PRIMARY,
            opacity: Opacity::new(1.0),
            font_size: 14.0,
            letter_spacing: Spacer::invisible(0.0, 0.0),
            line_spacing: Spacer::invisible(0.0, 4.0),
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

    pub fn with_font_size(mut self, size: f32) -> Self {
        self.font_size = size;
        self
    }

    pub fn with_letter_spacing(mut self, spacing: f32) -> Self {
        self.letter_spacing = Spacer::h(spacing);
        self
    }

    pub fn with_line_spacing(mut self, spacing: f32) -> Self {
        self.line_spacing = Spacer::v(spacing);
        self
    }

    /// Create label text (standard UI text)
    pub fn label(content: impl Into<String>) -> Self {
        Self::new(content)
            .with_font_size(14.0)
            .with_color(Color::TEXT_PRIMARY)
    }

    /// Create title text (larger, prominent)
    pub fn title(content: impl Into<String>) -> Self {
        Self::new(content)
            .with_font_size(18.0)
            .with_color(Color::TEXT_PRIMARY)
    }

    /// Create caption text (smaller, secondary)
    pub fn caption(content: impl Into<String>) -> Self {
        Self::new(content)
            .with_font_size(11.0)
            .with_color(Color::TEXT_SECONDARY)
    }

    /// Create disabled text
    pub fn disabled(content: impl Into<String>) -> Self {
        Self::new(content)
            .with_color(Color::TEXT_DISABLED)
            .with_opacity(Opacity::new(0.5))
    }
}

impl Default for Text {
    fn default() -> Self {
        Self::new("")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn text_builder_pattern() {
        let text = Text::new("Hello")
            .with_color(Color::ACCENT)
            .with_font_size(18.0)
            .with_opacity(Opacity::new(0.9));

        assert_eq!(text.content, "Hello");
        assert_eq!(text.color, Color::ACCENT);
        assert_eq!(text.font_size, 18.0);
    }

    #[test]
    fn text_presets() {
        let label = Text::label("Label");
        assert_eq!(label.font_size, 14.0);

        let title = Text::title("Title");
        assert_eq!(title.font_size, 18.0);

        let caption = Text::caption("Caption");
        assert_eq!(caption.font_size, 11.0);
    }
}
