//! TOML UI Loader - Data-driven UI from configuration files
//!
//! This module allows defining UI layouts in TOML files that are loaded at runtime.
//! Uses our custom Path/ShapeLayer mesh rendering system - NO Bevy UI.

mod schema;
mod components;
mod style_cache;
mod actions;
mod spawn;
mod systems;

pub use components::*;
pub use style_cache::*;
pub use actions::*;
pub use spawn::*;
pub use systems::*;

use bevy::prelude::*;

// =============================================================================
// Plugin
// =============================================================================

pub struct TomlUiPlugin;

impl Plugin for TomlUiPlugin {
    fn build(&self, app: &mut App) {
        let mut registry = ActionRegistry::new();
        register_builtin_actions(&mut registry);

        use crate::lenses::drivers::{WindowSize, resolve_positions, resolve_new_positions, update_interaction_state};

        app.insert_resource(registry)
           .init_resource::<StyleCache>()
           .init_resource::<WindowSize>()
           .add_systems(Update, load_toml_ui_system)
           // Mesh spawning systems
           .add_systems(Update, spawn_shape_button_meshes)
           .add_systems(Update, spawn_gradient_meshes)
           // Position resolution via PositionLens driver
           .add_systems(Update, resolve_new_positions)
           .add_systems(Update, resolve_positions)
           // Interaction via InteractiveLens driver
           .add_systems(Update, update_interaction_state)
           .add_systems(Update, update_interactive_colors);
    }
}

// =============================================================================
// Convenience Functions
// =============================================================================

/// Spawn a TOML UI root entity. Children will be spawned when LoadTomlUi is processed.
pub fn spawn_toml_ui_from_file(commands: &mut Commands, path: &str) -> Entity {
    commands
        .spawn((
            // Pure mesh-based UI - no Bevy UI Node
            Transform::default(),
            Visibility::default(),
            LoadTomlUi {
                path: path.to_string(),
            },
        ))
        .id()
}
