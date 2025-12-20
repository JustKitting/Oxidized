//! Pointer tracking driver - updates Pointer entity from window cursor
//!
//! This system reads cursor position from Bevy's Window and writes it
//! to the Pointer entity via Accessors.

use bevy::prelude::*;
use oxidized_core::accessor::Accessor;
use oxidized_core::{OffsetXProp, OffsetYProp, PressedProp};

use crate::components::{Pointer, PrimaryPointer};
use crate::lenses::molecules::{PointerLens, PointerLensItem};

/// Update the primary pointer position from window cursor.
///
/// Converts screen coordinates to world coordinates via camera projection.
#[allow(dead_code)]
pub fn track_pointer(
    windows: Query<&Window>,
    camera_query: Query<(&Camera, &GlobalTransform)>,
    mut pointer_query: Query<PointerLens, With<PrimaryPointer>>,
    mouse_button: Res<ButtonInput<MouseButton>>,
) {
    let Ok(mut pointer) = pointer_query.single_mut() else {
        return;
    };

    // Get cursor position in world coordinates
    let cursor_world_pos = windows.iter().next()
        .and_then(|w| w.cursor_position())
        .and_then(|cursor| {
            camera_query.iter().next().and_then(|(camera, camera_transform)| {
                camera.viewport_to_world_2d(camera_transform, cursor).ok()
            })
        });

    if let Some(pos) = cursor_world_pos {
        <PointerLensItem as Accessor<OffsetXProp, PointerLensItem, f64>>::set(&mut pointer, pos.x as f64);
        <PointerLensItem as Accessor<OffsetYProp, PointerLensItem, f64>>::set(&mut pointer, pos.y as f64);
    }

    // Update pressed state
    let is_pressed = mouse_button.pressed(MouseButton::Left);
    <PointerLensItem as Accessor<PressedProp, PointerLensItem, bool>>::set(&mut pointer, is_pressed);
}

/// Spawn the primary pointer entity on startup.
#[allow(dead_code)]
pub fn spawn_pointer(mut commands: Commands) {
    commands.spawn((
        Pointer::new(),
        PrimaryPointer,
        Name::new("Pointer"),
    ));
}
