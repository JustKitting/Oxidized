//! Interaction driver - updates interaction state for interactive UI elements
//!
//! This driver uses the InteractiveLens to update hover/press state
//! based on cursor position. Any entity with bounds + interaction state
//! is automatically handled.

use bevy::prelude::*;

use crate::lenses::molecules::InteractiveLens;

/// Update interaction state for all interactive elements.
///
/// This driver queries all entities with the InteractiveLens (bounds + state)
/// and updates their interaction state based on cursor position.
pub fn update_interaction_state(
    windows: Query<&Window>,
    camera_query: Query<(&Camera, &GlobalTransform)>,
    mut interactive_query: Query<InteractiveLens>,
    mouse_button: Res<ButtonInput<MouseButton>>,
) {
    // Get cursor position in world coordinates
    let Some(cursor_pos) = windows.iter().next()
        .and_then(|w| w.cursor_position())
        .and_then(|cursor| {
            camera_query.iter().next().and_then(|(camera, camera_transform)| {
                camera.viewport_to_world_2d(camera_transform, cursor).ok()
            })
        })
    else {
        return;
    };

    let is_pressed = mouse_button.pressed(MouseButton::Left);

    for mut item in interactive_query.iter_mut() {
        item.update_interaction(cursor_pos.x, cursor_pos.y, is_pressed);
    }
}
