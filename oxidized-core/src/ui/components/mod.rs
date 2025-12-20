//! UI Components - higher-level compositions from elements and primitives
//!
//! These combine elements (Text, Box, Icon) into complete UI components.
//! Behaviors (click, hover, drag) are handled by separate systems.

mod brush;
mod button;
mod menu_item;
mod panel;
mod toolbar;

pub use brush::Brush;
pub use button::{Button, ButtonSizing, font_metrics};
pub use menu_item::{MenuItem, MenuSeparator, Alignment};
pub use panel::Panel;
pub use toolbar::Toolbar;
