//! Toolbar - horizontal/vertical bar of tool buttons

use crate::ui::elements::Spacer;
use crate::primitives::{Color, Depth};
use super::Panel;

/// Toolbar - horizontal/vertical bar of tool buttons
///
/// Composed from: Panel with specific styling
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Toolbar {
    /// The panel that forms the toolbar container
    pub panel: Panel,
    /// Space between items
    pub item_spacing: Spacer,
}

impl Toolbar {
    pub fn new(width: f32, height: f32) -> Self {
        Self {
            panel: Panel::new(width, height)
                .with_color(Color::SURFACE_0)
                .with_depth(Depth::TOOLBAR)
                .with_padding(Spacer::xs()),
            item_spacing: Spacer::xs(),
        }
    }

    /// Horizontal toolbar (menu bar style)
    pub fn horizontal(height: f32) -> Self {
        Self::new(0.0, height) // Width fills parent
    }

    /// Vertical toolbar (tool palette style)
    pub fn vertical(width: f32) -> Self {
        Self::new(width, 0.0) // Height fills parent
    }
}

impl Default for Toolbar {
    fn default() -> Self {
        Self::horizontal(36.0)
    }
}
