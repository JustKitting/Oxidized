//! Keyboard shortcut bindings - re-exports from oxidized-settings.
//!
//! Keybind types are defined in oxidized-settings for reuse across the ecosystem.
//! This module re-exports them for backward compatibility.

pub use oxidized_settings::{
    Keybinds as KeybindsState,
    KeybindConflict,
    Action,
};
