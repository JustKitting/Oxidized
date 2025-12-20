//! Interaction Adjuncts - functional contracts for Bevy 0.17's widget system
//!
//! # Architecture
//!
//! These types form a bridge between our pure functional UI types and Bevy's
//! component-based interaction system. They are "adjuncts" - they define
//! behavioral contracts that pair with Bevy's native components.
//!
//! ## Bevy 0.17 Widget Components
//!
//! Bevy 0.17 introduced headless widgets with these key components:
//! - `Pressed` - true while button is held down
//! - `Hovered` - true while pointer is over element
//! - `Checked` - checkbox/radio toggle state
//! - `InteractionDisabled` - element is grayed out and non-interactive
//! - `Activate` event - triggered when widget is activated (click released)
//!
//! ## The Adjunct Pattern
//!
//! ```text
//! Pure Core Types          Adjuncts              Bevy 0.17 Components
//! ─────────────────        ────────              ────────────────────
//! Button { color, size }   Pressable { ... }  ←→ Pressed, Activate event
//! MenuItem { label }       Hoverable { ... }  ←→ Hovered component
//! Checkbox { ... }         Checkable { ... }  ←→ Checked component
//! Panel { ... }            Draggable { ... }  ←→ Pointer events + Drag
//! ```
//!
//! The adjunct describes *what behavior is available* and *how to respond*.
//! Bevy systems read components and fire events; our systems check adjuncts.
//!
//! ## Why Adjuncts?
//!
//! 1. **Decoupling**: UI types remain pure data, no framework dependencies
//! 2. **Composition**: Behaviors compose independently of visual structure
//! 3. **Testability**: Adjuncts can be unit tested without Bevy
//! 4. **Flexibility**: Same adjunct can map to different Bevy versions
//! 5. **Styling**: Adjuncts carry visual feedback info (hover color, etc.)
//!
//! ## Example Flow (Button)
//!
//! ```text
//! 1. Button::primary("Save") creates pure data
//! 2. Spawner attaches Pressable adjunct + Bevy Button component
//! 3. User clicks → Bevy sets Pressed component to true
//! 4. User releases → Bevy triggers Activate event
//! 5. Our observer checks: if Pressable.enabled → fire action
//! ```
//!
//! This module is separate from `primitives` because interactions
//! represent behaviors/events rather than visual properties.

use crate::primitives::Color;

// ============================================================================
// Pressable - responds to press/release (buttons, menu items)
// ============================================================================

/// Pressable - element responds to press and release events
///
/// Maps to Bevy 0.17's `Pressed` component and `Activate` event.
/// The `Activate` event fires when the button is released (not pressed),
/// which is the expected click behavior.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Pressable {
    /// Whether press/release is enabled
    pub enabled: bool,
    /// Color while being pressed (optional override)
    pub pressed_color: Option<Color>,
}

impl Pressable {
    pub const fn new() -> Self {
        Self {
            enabled: true,
            pressed_color: None,
        }
    }

    pub fn with_color(mut self, color: Color) -> Self {
        self.pressed_color = Some(color);
        self
    }

    pub const fn disabled() -> Self {
        Self {
            enabled: false,
            pressed_color: None,
        }
    }

    pub const fn is_enabled(&self) -> bool {
        self.enabled
    }
}

impl Default for Pressable {
    fn default() -> Self {
        Self::new()
    }
}

// ============================================================================
// Hoverable - responds to pointer hover
// ============================================================================

/// Hoverable - element responds to mouse hover
///
/// Maps to Bevy 0.17's `Hovered` component. This is a boolean component
/// that Bevy maintains automatically for interactive UI nodes.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Hoverable {
    /// Whether hover detection is enabled
    pub enabled: bool,
    /// Color when hovered (optional override)
    pub hover_color: Option<Color>,
}

impl Hoverable {
    pub const fn new() -> Self {
        Self {
            enabled: true,
            hover_color: None,
        }
    }

    pub fn with_color(mut self, color: Color) -> Self {
        self.hover_color = Some(color);
        self
    }

    pub const fn disabled() -> Self {
        Self {
            enabled: false,
            hover_color: None,
        }
    }

    pub const fn is_enabled(&self) -> bool {
        self.enabled
    }
}

impl Default for Hoverable {
    fn default() -> Self {
        Self::new()
    }
}

// ============================================================================
// Checkable - toggle state (checkboxes, radio buttons)
// ============================================================================

/// Checkable - element can be toggled on/off
///
/// Maps to Bevy 0.17's `Checked` component. Use for checkboxes,
/// radio buttons, and toggle buttons.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Checkable {
    /// Whether checking/unchecking is enabled
    pub enabled: bool,
    /// Current checked state
    pub checked: bool,
    /// Color when checked (optional override)
    pub checked_color: Option<Color>,
}

impl Checkable {
    pub const fn new() -> Self {
        Self {
            enabled: true,
            checked: false,
            checked_color: None,
        }
    }

    pub const fn checked() -> Self {
        Self {
            enabled: true,
            checked: true,
            checked_color: None,
        }
    }

    pub fn with_color(mut self, color: Color) -> Self {
        self.checked_color = Some(color);
        self
    }

    pub const fn disabled() -> Self {
        Self {
            enabled: false,
            checked: false,
            checked_color: None,
        }
    }

    pub const fn is_enabled(&self) -> bool {
        self.enabled
    }

    pub const fn is_checked(&self) -> bool {
        self.checked
    }
}

impl Default for Checkable {
    fn default() -> Self {
        Self::new()
    }
}

// ============================================================================
// Focusable - keyboard focus and tab navigation
// ============================================================================

/// Focusable - element can receive keyboard focus
///
/// Works with Bevy's focus system. Tab navigation follows tab_index.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Focusable {
    /// Whether element can receive focus
    pub enabled: bool,
    /// Tab order index (lower = earlier in tab sequence)
    pub tab_index: i32,
    /// Color when focused (optional override)
    pub focus_color: Option<Color>,
}

impl Focusable {
    pub const fn new() -> Self {
        Self {
            enabled: true,
            tab_index: 0,
            focus_color: None,
        }
    }

    pub const fn with_tab_index(mut self, index: i32) -> Self {
        self.tab_index = index;
        self
    }

    pub fn with_color(mut self, color: Color) -> Self {
        self.focus_color = Some(color);
        self
    }

    pub const fn disabled() -> Self {
        Self {
            enabled: false,
            tab_index: 0,
            focus_color: None,
        }
    }

    pub const fn is_enabled(&self) -> bool {
        self.enabled
    }
}

impl Default for Focusable {
    fn default() -> Self {
        Self::new()
    }
}

// ============================================================================
// Draggable - drag and drop, sliders
// ============================================================================

/// Draggable - element can be dragged
///
/// Maps to Bevy's pointer events for drag operations. Useful for
/// panels, sliders, and drag-and-drop functionality.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Draggable {
    /// Whether dragging is enabled
    pub enabled: bool,
    /// Constrain to horizontal axis only (sliders)
    pub horizontal_only: bool,
    /// Constrain to vertical axis only (vertical sliders)
    pub vertical_only: bool,
}

impl Draggable {
    pub const fn new() -> Self {
        Self {
            enabled: true,
            horizontal_only: false,
            vertical_only: false,
        }
    }

    pub const fn horizontal() -> Self {
        Self {
            enabled: true,
            horizontal_only: true,
            vertical_only: false,
        }
    }

    pub const fn vertical() -> Self {
        Self {
            enabled: true,
            horizontal_only: false,
            vertical_only: true,
        }
    }

    pub const fn disabled() -> Self {
        Self {
            enabled: false,
            horizontal_only: false,
            vertical_only: false,
        }
    }

    pub const fn is_enabled(&self) -> bool {
        self.enabled
    }
}

// ============================================================================
// Selectable - list/grid selection
// ============================================================================

/// Selectable - element can be selected (like in a list)
///
/// For list items, grid cells, etc. where one or more items can be selected.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Selectable {
    /// Whether selection is enabled
    pub enabled: bool,
    /// Whether currently selected
    pub selected: bool,
    /// Color when selected (optional override)
    pub selected_color: Option<Color>,
}

impl Selectable {
    pub const fn new() -> Self {
        Self {
            enabled: true,
            selected: false,
            selected_color: None,
        }
    }

    pub fn with_color(mut self, color: Color) -> Self {
        self.selected_color = Some(color);
        self
    }

    pub const fn selected(mut self) -> Self {
        self.selected = true;
        self
    }

    pub const fn is_enabled(&self) -> bool {
        self.enabled
    }

    pub const fn is_selected(&self) -> bool {
        self.selected
    }
}

impl Default for Selectable {
    fn default() -> Self {
        Self::new()
    }
}

// ============================================================================
// Legacy compatibility - Clickable maps to Pressable
// ============================================================================

/// Clickable - alias for Pressable (legacy compatibility)
///
/// Prefer using `Pressable` for new code. This exists for
/// semantic clarity when the "click" terminology is preferred.
pub type Clickable = Pressable;

// ============================================================================
// InteractionState - computed state enum
// ============================================================================

/// Interaction state - current state of an interactive element
///
/// This is typically computed by systems based on Bevy's components,
/// not set directly. Useful for styling logic.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum InteractionState {
    #[default]
    None,
    Hovered,
    Pressed,
    Focused,
    Disabled,
}

impl InteractionState {
    pub const fn is_none(&self) -> bool {
        matches!(self, Self::None)
    }

    pub const fn is_hovered(&self) -> bool {
        matches!(self, Self::Hovered)
    }

    pub const fn is_pressed(&self) -> bool {
        matches!(self, Self::Pressed)
    }

    pub const fn is_focused(&self) -> bool {
        matches!(self, Self::Focused)
    }

    pub const fn is_disabled(&self) -> bool {
        matches!(self, Self::Disabled)
    }

    pub const fn is_active(&self) -> bool {
        matches!(self, Self::Hovered | Self::Pressed | Self::Focused)
    }

    /// Compute interaction state from cursor position and press state
    pub fn compute(in_bounds: bool, is_pressed: bool) -> Self {
        if in_bounds {
            if is_pressed {
                Self::Pressed
            } else {
                Self::Hovered
            }
        } else {
            Self::None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pressable_default_enabled() {
        let p = Pressable::new();
        assert!(p.is_enabled());
    }

    #[test]
    fn pressable_with_color() {
        let p = Pressable::new().with_color(Color::ACCENT);
        assert!(p.pressed_color.is_some());
    }

    #[test]
    fn clickable_is_alias_for_pressable() {
        let c: Clickable = Pressable::new();
        assert!(c.is_enabled());
    }

    #[test]
    fn hoverable_with_color() {
        let h = Hoverable::new().with_color(Color::ACCENT);
        assert!(h.hover_color.is_some());
    }

    #[test]
    fn checkable_toggle() {
        let unchecked = Checkable::new();
        assert!(!unchecked.is_checked());

        let checked = Checkable::checked();
        assert!(checked.is_checked());
    }

    #[test]
    fn focusable_tab_order() {
        let f = Focusable::new().with_tab_index(5);
        assert_eq!(f.tab_index, 5);
    }

    #[test]
    fn draggable_constraints() {
        let h = Draggable::horizontal();
        assert!(h.horizontal_only);
        assert!(!h.vertical_only);

        let v = Draggable::vertical();
        assert!(!v.horizontal_only);
        assert!(v.vertical_only);
    }

    #[test]
    fn selectable_state() {
        let s = Selectable::new().selected();
        assert!(s.is_selected());
    }

    #[test]
    fn interaction_state_predicates() {
        assert!(InteractionState::None.is_none());
        assert!(InteractionState::Hovered.is_hovered());
        assert!(InteractionState::Pressed.is_active());
        assert!(!InteractionState::Disabled.is_active());
    }
}
