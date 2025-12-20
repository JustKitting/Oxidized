//! UI Descriptors - pure data for spawning UI as Bevy entities
//!
//! # The Adjunct Bridge Pattern
//!
//! This module creates "descriptors" that bundle:
//! 1. **Visual data** from our pure UI types (Button, MenuItem, etc.)
//! 2. **Behavioral adjuncts** (Pressable, Hoverable, etc.)
//!
//! These descriptors are then consumed by the Bevy application layer to spawn
//! actual entities. This keeps oxidized-core free of Bevy dependencies while
//! providing all the information needed for spawning.
//!
//! ```text
//! Pure UI Type    →    Descriptor    →    Bevy Entity
//! Button { ... }       ButtonDescriptor    Entity with Node, BackgroundColor,
//!                      + Pressable          Text, Pressed, Hovered, ...
//!                      + Hoverable
//! ```
//!
//! # Why Descriptors?
//!
//! Descriptors are the "handoff" point between functional and ECS worlds:
//! - Core types remain pure (no Bevy in oxidized-core)
//! - Adjuncts are bundled with visual data
//! - The main app can customize spawning logic
//! - Testing can verify descriptors without running Bevy
//!
//! # Usage
//!
//! ```ignore
//! use oxidized_core::ui::spawner::UiDescriptor;
//! use oxidized_core::ui::Button;
//!
//! // In oxidized-core (no Bevy):
//! let button = Button::primary("Save");
//! let descriptor = button.descriptor();
//!
//! // In oxidized (Bevy app):
//! spawn_from_descriptor(&mut commands, descriptor);
//! ```

use crate::interaction::{Checkable, Draggable, Focusable, Hoverable, Pressable, Selectable};
use crate::primitives::{Color, Depth};
use crate::ui::components::{Button, MenuItem, MenuSeparator, Panel, Toolbar};

/// Bundle of behavioral adjuncts for UI elements
///
/// Adjuncts define what behaviors an element supports. They map to
/// Bevy 0.17's headless widget components:
///
/// - `Pressable` → Bevy's `Pressed` component + `Activate` event
/// - `Hoverable` → Bevy's `Hovered` component
/// - `Checkable` → Bevy's `Checked` component
/// - `Focusable` → Bevy's focus system
/// - `Draggable` → Bevy's pointer drag events
/// - `Selectable` → Custom selection tracking
///
/// Example: A Button gets AdjunctBundle::button() which includes:
/// - Pressable: responds to press/release (Activate event)
/// - Hoverable: responds to Hovered component
/// - Focusable: can receive keyboard focus
#[derive(Debug, Clone, Default)]
pub struct AdjunctBundle {
    pub pressable: Option<Pressable>,
    pub hoverable: Option<Hoverable>,
    pub checkable: Option<Checkable>,
    pub focusable: Option<Focusable>,
    pub draggable: Option<Draggable>,
    pub selectable: Option<Selectable>,
}

impl AdjunctBundle {
    /// Full interactive button - press, hover, and focus
    pub fn button() -> Self {
        Self {
            pressable: Some(Pressable::new()),
            hoverable: Some(Hoverable::new()),
            focusable: Some(Focusable::new()),
            ..Default::default()
        }
    }

    /// Menu item - press and hover only (no keyboard focus in menus)
    pub fn menu_item() -> Self {
        Self {
            pressable: Some(Pressable::new()),
            hoverable: Some(Hoverable::new()),
            ..Default::default()
        }
    }

    /// Checkbox/toggle button - checkable + pressable
    pub fn checkbox() -> Self {
        Self {
            pressable: Some(Pressable::new()),
            hoverable: Some(Hoverable::new()),
            checkable: Some(Checkable::new()),
            focusable: Some(Focusable::new()),
            ..Default::default()
        }
    }

    /// Slider - draggable horizontally
    pub fn slider() -> Self {
        Self {
            hoverable: Some(Hoverable::new()),
            draggable: Some(Draggable::horizontal()),
            focusable: Some(Focusable::new()),
            ..Default::default()
        }
    }

    /// List item - selectable + hoverable
    pub fn list_item() -> Self {
        Self {
            pressable: Some(Pressable::new()),
            hoverable: Some(Hoverable::new()),
            selectable: Some(Selectable::new()),
            ..Default::default()
        }
    }

    /// Panel/window - draggable freely
    pub fn draggable_panel() -> Self {
        Self {
            draggable: Some(Draggable::new()),
            ..Default::default()
        }
    }

    /// No interactivity - purely decorative element
    pub fn none() -> Self {
        Self::default()
    }

    /// Check if any behavior is enabled
    pub fn is_interactive(&self) -> bool {
        self.pressable.is_some()
            || self.hoverable.is_some()
            || self.checkable.is_some()
            || self.focusable.is_some()
            || self.draggable.is_some()
            || self.selectable.is_some()
    }
}

/// Descriptor for spawning a Button as Bevy entities
///
/// Contains all visual data plus behavioral adjuncts. The Bevy app layer
/// uses this to spawn the complete entity with all components.
#[derive(Debug, Clone)]
pub struct ButtonDescriptor {
    pub label: String,
    pub width: f32,
    pub height: f32,
    pub font_size: f32,
    pub text_color: Color,
    pub background_color: Color,
    pub hover_color: Color,
    pub pressed_color: Color,
    pub padding_h: f32,
    pub padding_v: f32,
    /// Behavioral adjuncts - defines what events this button responds to
    pub adjuncts: AdjunctBundle,
}

impl From<&Button> for ButtonDescriptor {
    fn from(button: &Button) -> Self {
        Self {
            label: button.label.content.clone(),
            width: button.background.size.width,
            height: button.background.size.height,
            font_size: button.label.font_size,
            text_color: button.label.color,
            background_color: button.background.color,
            hover_color: Color::SURFACE_3, // Default hover color
            pressed_color: Color::ACCENT,
            padding_h: Button::PADDING_H,
            padding_v: Button::PADDING_V,
            adjuncts: AdjunctBundle::button(),
        }
    }
}

/// Descriptor for spawning a MenuItem as Bevy entities
#[derive(Debug, Clone)]
pub struct MenuItemDescriptor {
    pub label: String,
    pub shortcut: Option<String>,
    pub width: f32,
    pub height: f32,
    pub font_size: f32,
    pub text_color: Color,
    pub shortcut_color: Color,
    pub background_color: Color,
    pub hover_color: Color,
    pub padding_h: f32,
    pub padding_v: f32,
    pub enabled: bool,
    /// Behavioral adjuncts - disabled items get AdjunctBundle::none()
    pub adjuncts: AdjunctBundle,
}

impl From<&MenuItem> for MenuItemDescriptor {
    fn from(item: &MenuItem) -> Self {
        let height = MenuItem::PADDING_V * 2.0 + MenuItem::FONT_SIZE;
        Self {
            label: item.label.content.clone(),
            shortcut: item.shortcut.clone(),
            width: item.width,
            height,
            font_size: MenuItem::FONT_SIZE,
            text_color: item.label.color,
            shortcut_color: Color::new(0.5, 0.5, 0.5),
            background_color: item.color,
            hover_color: item.hover_color,
            padding_h: MenuItem::PADDING_H,
            padding_v: MenuItem::PADDING_V,
            enabled: item.enabled,
            adjuncts: if item.enabled {
                AdjunctBundle::menu_item()
            } else {
                AdjunctBundle::none()
            },
        }
    }
}

/// Descriptor for spawning a MenuSeparator as Bevy entities
#[derive(Debug, Clone)]
pub struct MenuSeparatorDescriptor {
    /// Separator line height (typically 1px)
    pub height: f32,
    /// Line color
    pub color: Color,
    /// Vertical margin above and below
    pub margin_v: f32,
}

impl From<&MenuSeparator> for MenuSeparatorDescriptor {
    fn from(sep: &MenuSeparator) -> Self {
        Self {
            height: sep.height,
            color: sep.color,
            margin_v: sep.margin_v,
        }
    }
}

/// Descriptor for spawning a Panel as Bevy entities
#[derive(Debug, Clone)]
pub struct PanelDescriptor {
    pub width: f32,
    pub height: f32,
    pub background_color: Color,
    pub padding: f32,
    pub depth: Depth,
}

impl From<&Panel> for PanelDescriptor {
    fn from(panel: &Panel) -> Self {
        Self {
            width: panel.background.size.width,
            height: panel.background.size.height,
            background_color: panel.background.color,
            padding: panel.padding.size.width.max(panel.padding.size.height),
            depth: panel.background.depth,
        }
    }
}

/// Descriptor for spawning a Toolbar as Bevy entities
#[derive(Debug, Clone)]
pub struct ToolbarDescriptor {
    pub panel: PanelDescriptor,
    pub orientation: ToolbarOrientation,
    pub item_spacing: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ToolbarOrientation {
    Horizontal,
    Vertical,
}

impl From<&Toolbar> for ToolbarDescriptor {
    fn from(toolbar: &Toolbar) -> Self {
        // Determine orientation based on panel dimensions
        let orientation = if toolbar.panel.background.size.width > toolbar.panel.background.size.height
        {
            ToolbarOrientation::Horizontal
        } else {
            ToolbarOrientation::Vertical
        };

        Self {
            panel: PanelDescriptor::from(&toolbar.panel),
            orientation,
            item_spacing: 4.0,
        }
    }
}

/// Trait for types that can provide a descriptor for Bevy spawning
/// This allows the core types to remain pure while providing spawn information
pub trait UiDescriptor {
    type Descriptor;
    fn descriptor(&self) -> Self::Descriptor;
}

impl UiDescriptor for Button {
    type Descriptor = ButtonDescriptor;
    fn descriptor(&self) -> Self::Descriptor {
        ButtonDescriptor::from(self)
    }
}

impl UiDescriptor for MenuItem {
    type Descriptor = MenuItemDescriptor;
    fn descriptor(&self) -> Self::Descriptor {
        MenuItemDescriptor::from(self)
    }
}

impl UiDescriptor for MenuSeparator {
    type Descriptor = MenuSeparatorDescriptor;
    fn descriptor(&self) -> Self::Descriptor {
        MenuSeparatorDescriptor::from(self)
    }
}

impl UiDescriptor for Panel {
    type Descriptor = PanelDescriptor;
    fn descriptor(&self) -> Self::Descriptor {
        PanelDescriptor::from(self)
    }
}

impl UiDescriptor for Toolbar {
    type Descriptor = ToolbarDescriptor;
    fn descriptor(&self) -> Self::Descriptor {
        ToolbarDescriptor::from(self)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn button_to_descriptor() {
        let button = Button::primary("Test");
        let desc = button.descriptor();

        assert_eq!(desc.label, "Test");
        assert!(desc.width > 0.0);
        assert!(desc.height > 0.0);
        assert!(desc.adjuncts.pressable.is_some());
        assert!(desc.adjuncts.hoverable.is_some());
        assert!(desc.adjuncts.focusable.is_some());
    }

    #[test]
    fn menu_item_to_descriptor() {
        let item = MenuItem::new("Open");
        let desc = item.descriptor();

        assert_eq!(desc.label, "Open");
        assert!(desc.enabled);
        assert!(desc.adjuncts.pressable.is_some());
    }

    #[test]
    fn menu_item_with_shortcut_descriptor() {
        let item = MenuItem::with_shortcut("Save", "Ctrl+S");
        let desc = item.descriptor();

        assert_eq!(desc.label, "Save");
        assert_eq!(desc.shortcut, Some("Ctrl+S".to_string()));
    }

    #[test]
    fn disabled_menu_item_has_no_interactivity() {
        let item = MenuItem::new("Disabled").disabled();
        let desc = item.descriptor();

        assert!(!desc.enabled);
        assert!(!desc.adjuncts.is_interactive());
    }

    #[test]
    fn panel_to_descriptor() {
        let panel = Panel::new(200.0, 300.0);
        let desc = panel.descriptor();

        assert_eq!(desc.width, 200.0);
        assert_eq!(desc.height, 300.0);
    }

    #[test]
    fn adjunct_bundle_presets() {
        let button = AdjunctBundle::button();
        assert!(button.pressable.is_some());
        assert!(button.hoverable.is_some());
        assert!(button.focusable.is_some());
        assert!(button.is_interactive());

        let checkbox = AdjunctBundle::checkbox();
        assert!(checkbox.checkable.is_some());

        let slider = AdjunctBundle::slider();
        assert!(slider.draggable.is_some());

        let none = AdjunctBundle::none();
        assert!(!none.is_interactive());
    }

}
