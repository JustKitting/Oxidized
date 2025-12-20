//! Position resolution driver - resolves constrained positions to transforms

use bevy::prelude::*;

use crate::lenses::molecules::PositionLens;

/// Resource tracking last known window size for change detection
#[derive(Resource, Default)]
pub struct WindowSize {
    pub width: f32,
    pub height: f32,
}

/// Resolve positions for all entities with position constraints.
///
/// This driver uses the PositionLens to access HasConstrainedPosition trait
/// and applies resolved positions to transforms.
pub fn resolve_positions(
    windows: Query<&Window>,
    mut window_size: ResMut<WindowSize>,
    mut query: Query<PositionLens>,
) {
    let Some(window) = windows.iter().next() else { return };
    let (width, height) = (window.width(), window.height());

    // Check if we need to update (window size changed or first frame)
    let needs_update = (window_size.width - width).abs() > 0.1
        || (window_size.height - height).abs() > 0.1
        || window_size.width == 0.0;

    if !needs_update {
        return;
    }

    window_size.width = width;
    window_size.height = height;

    // Resolve all positions using the lens trait method
    for mut item in query.iter_mut() {
        item.apply_position(width, height);
    }
}

/// Resolve positions for newly spawned entities (runs every frame).
/// Uses Added filter to catch entities spawned after initial resolution.
pub fn resolve_new_positions(
    windows: Query<&Window>,
    mut query: Query<PositionLens, Added<crate::toml_ui::UiPositionConstraint>>,
) {
    let Some(window) = windows.iter().next() else { return };
    let (width, height) = (window.width(), window.height());

    for mut item in query.iter_mut() {
        item.apply_position(width, height);
    }
}
