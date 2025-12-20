// Undo/redo history systems

use bevy::prelude::*;
use crate::components::*;
use crate::ui_components::{ImageUndoStack, ImageSnapshot};

/// System to handle undo button clicks (for painting)
#[allow(clippy::type_complexity)]
pub fn handle_undo_button(
    mut interaction_query: Query<
        &Interaction,
        (Changed<Interaction>, With<UndoButton>, With<Button>),
    >,
    mut undo_stack: ResMut<ImageUndoStack>,
    mut buffer_query: Query<(Entity, &mut ImageBuffer)>,
) {
    for interaction in interaction_query.iter_mut() {
        if let Interaction::Pressed = *interaction {
            if let Some(snapshot) = undo_stack.undo() {
                for (entity, mut buffer) in buffer_query.iter_mut() {
                    if entity == snapshot.layer_entity || (buffer.width == snapshot.width && buffer.height == snapshot.height) {
                        let current_snapshot = ImageSnapshot {
                            data: buffer.data.clone(),
                            width: buffer.width,
                            height: buffer.height,
                            layer_entity: entity,
                        };
                        undo_stack.push_redo(current_snapshot);
                        buffer.data = snapshot.data.clone();
                        println!("Undid brush stroke ({} undo states remaining)", undo_stack.undo_stack.len());
                        break;
                    }
                }
            } else {
                println!("Nothing to undo");
            }
        }
    }
}

/// System to handle redo button clicks (for painting)
#[allow(clippy::type_complexity)]
pub fn handle_redo_button(
    mut interaction_query: Query<
        &Interaction,
        (Changed<Interaction>, With<RedoButton>, With<Button>),
    >,
    mut undo_stack: ResMut<ImageUndoStack>,
    mut buffer_query: Query<(Entity, &mut ImageBuffer)>,
) {
    for interaction in interaction_query.iter_mut() {
        if let Interaction::Pressed = *interaction {
            if let Some(snapshot) = undo_stack.redo() {
                for (entity, mut buffer) in buffer_query.iter_mut() {
                    if entity == snapshot.layer_entity || (buffer.width == snapshot.width && buffer.height == snapshot.height) {
                        let current_snapshot = ImageSnapshot {
                            data: buffer.data.clone(),
                            width: buffer.width,
                            height: buffer.height,
                            layer_entity: entity,
                        };
                        undo_stack.undo_stack.push(current_snapshot);
                        buffer.data = snapshot.data.clone();
                        println!("Redid brush stroke ({} redo states remaining)", undo_stack.redo_stack.len());
                        break;
                    }
                }
            } else {
                println!("Nothing to redo");
            }
        }
    }
}

/// System to handle Ctrl+Z / Ctrl+Shift+Z for image undo/redo
pub fn handle_image_undo_redo(
    keyboard: Res<ButtonInput<KeyCode>>,
    mut undo_stack: ResMut<ImageUndoStack>,
    mut buffer_query: Query<(Entity, &mut ImageBuffer)>,
) {
    let ctrl = keyboard.pressed(KeyCode::ControlLeft) || keyboard.pressed(KeyCode::ControlRight);
    let shift = keyboard.pressed(KeyCode::ShiftLeft) || keyboard.pressed(KeyCode::ShiftRight);

    if ctrl && keyboard.just_pressed(KeyCode::KeyZ) && !shift {
        // Ctrl+Z: Undo
        if let Some(snapshot) = undo_stack.undo() {
            let mut found = false;
            for (entity, mut buffer) in buffer_query.iter_mut() {
                if entity == snapshot.layer_entity {
                    let current_snapshot = ImageSnapshot {
                        data: buffer.data.clone(),
                        width: buffer.width,
                        height: buffer.height,
                        layer_entity: entity,
                    };
                    undo_stack.push_redo(current_snapshot);

                    buffer.data = snapshot.data.clone();
                    buffer.width = snapshot.width;
                    buffer.height = snapshot.height;
                    println!("Undid brush stroke ({} undo states remaining)", undo_stack.undo_stack.len());
                    found = true;
                    break;
                }
            }
            if !found {
                for (entity, mut buffer) in buffer_query.iter_mut() {
                    if buffer.width == snapshot.width && buffer.height == snapshot.height {
                        let current_snapshot = ImageSnapshot {
                            data: buffer.data.clone(),
                            width: buffer.width,
                            height: buffer.height,
                            layer_entity: entity,
                        };
                        undo_stack.push_redo(current_snapshot);

                        buffer.data = snapshot.data.clone();
                        println!("Undid brush stroke (fallback) ({} undo states remaining)", undo_stack.undo_stack.len());
                        break;
                    }
                }
            }
        } else {
            println!("Nothing to undo");
        }
    }

    if ctrl && shift && keyboard.just_pressed(KeyCode::KeyZ) {
        // Ctrl+Shift+Z: Redo
        if let Some(snapshot) = undo_stack.redo() {
            for (entity, mut buffer) in buffer_query.iter_mut() {
                if entity == snapshot.layer_entity || (buffer.width == snapshot.width && buffer.height == snapshot.height) {
                    let current_snapshot = ImageSnapshot {
                        data: buffer.data.clone(),
                        width: buffer.width,
                        height: buffer.height,
                        layer_entity: entity,
                    };
                    undo_stack.undo_stack.push(current_snapshot);

                    buffer.data = snapshot.data.clone();
                    buffer.width = snapshot.width;
                    buffer.height = snapshot.height;
                    println!("Redid brush stroke ({} redo states remaining)", undo_stack.redo_stack.len());
                    break;
                }
            }
        } else {
            println!("Nothing to redo");
        }
    }
}
