//! UI Module - compositional type system for UI elements
//!
//! # Architecture
//!
//! The UI system is built on a compositional hierarchy:
//!
//! - **Layer 0: Primitives** - fundamental building blocks (in crate::primitives)
//!   - Color, Opacity, Hardness, Quantity, Size, Depth, Shape
//!
//! - **Layer 1: Tokens** - predefined constants (in primitives via impl blocks)
//!   - Color::SURFACE_0, Size::BUTTON_MD, etc.
//!
//! - **Layer 2: Elements** - first compositions from primitives
//!   - Spacer, Text, Box, Icon
//!
//! - **Layer 3: Components** - higher compositions from elements
//!   - Button, MenuItem, Panel, Toolbar, Brush
//!
//! # Design Principle
//!
//! Everything composes from primitives. Systems (click, hover, drag) are
//! separate concerns that attach to entities - they're not part of the
//! compositional structure.

pub mod tokens;
pub mod elements;
pub mod components;
pub mod spawner;
pub mod adjustments;
pub mod handlers;
pub mod routers;

// Re-export primitives from crate root
pub use crate::primitives::{Color, Depth, Hardness, Opacity, Quantity, Shape, Size};

// Re-export elements
pub use elements::{Box, Icon, Spacer, Text};

// Re-export components
pub use components::{Brush, Button, MenuItem, MenuSeparator, Panel, Toolbar};

// Re-export spawner types
pub use spawner::{
    AdjunctBundle, ButtonDescriptor, MenuItemDescriptor, MenuSeparatorDescriptor,
    PanelDescriptor, ToolbarDescriptor, ToolbarOrientation, UiDescriptor,
};

// Re-export adjustment types
pub use adjustments::{ImageAdjustments, AdjustmentType, adjust_image_adjustments, reset_adjustments};

// Re-export handler types (data types only, no thunk Input/Output)
pub use handlers::{SliderType, ToolSwitch, KeyCode};

// Re-export router functions (pure utility functions)
pub use routers::{
    tool_allows_panning,
    route_push_history, route_reset_adjustments,
    route_cycle_blend_mode,
    route_move_layer_up, route_move_layer_down,
    route_new_layer_name, route_duplicate_layer_name,
};
