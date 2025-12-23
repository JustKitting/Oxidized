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
                if let Ok((entity, mut buffer)) = buffer_query.get_mut(snapshot.layer_entity) {
                    let current_snapshot = ImageSnapshot {
                        data: buffer.data.clone(),
                        width: buffer.width,
                        height: buffer.height,
                        layer_entity: entity,
                    };
                    undo_stack.push_redo(current_snapshot);
                    buffer.data = snapshot.data.clone();
                    println!("Undid brush stroke ({} undo states remaining)", undo_stack.undo_stack.len());
                } else {
                    println!("Layer no longer exists, skipping undo");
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
                if let Ok((entity, mut buffer)) = buffer_query.get_mut(snapshot.layer_entity) {
                    let current_snapshot = ImageSnapshot {
                        data: buffer.data.clone(),
                        width: buffer.width,
                        height: buffer.height,
                        layer_entity: entity,
                    };
                    undo_stack.undo_stack.push(current_snapshot);
                    buffer.data = snapshot.data.clone();
                    println!("Redid brush stroke ({} redo states remaining)", undo_stack.redo_stack.len());
                } else {
                    println!("Layer no longer exists, skipping redo");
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
        // Ctrl+Z: Undo - only apply to the exact layer entity
        if let Some(snapshot) = undo_stack.undo() {
            if let Ok((entity, mut buffer)) = buffer_query.get_mut(snapshot.layer_entity) {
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
            } else {
                // Layer was deleted, skip this undo entry
                println!("Layer no longer exists, skipping undo");
            }
        } else {
            println!("Nothing to undo");
        }
    }

    if ctrl && shift && keyboard.just_pressed(KeyCode::KeyZ) {
        // Ctrl+Shift+Z: Redo - only apply to the exact layer entity
        if let Some(snapshot) = undo_stack.redo() {
            if let Ok((entity, mut buffer)) = buffer_query.get_mut(snapshot.layer_entity) {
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
            } else {
                // Layer was deleted, skip this redo entry
                println!("Layer no longer exists, skipping redo");
            }
        } else {
            println!("Nothing to redo");
        }
    }
}
