// Selection tool systems

use bevy::prelude::*;
use crate::components::*;
use crate::SelectionState;
use crate::Canvas;
use crate::LayerStack;

/// Component for selection overlay visualization
#[derive(Component)]
pub struct SelectionOverlay;

/// System to handle selection tools
pub fn handle_selection_tools(
    mouse_input: Res<ButtonInput<MouseButton>>,
    mut selection_state: ResMut<SelectionState>,
    active_tool_query: Query<&ActiveTool>,
    canvas_query: Query<&Canvas>,
    windows: Query<&Window>,
    camera: Query<(&Camera, &GlobalTransform)>,
) {
    if let Ok(active_tool) = active_tool_query.single() {
        let is_selection_tool = matches!(active_tool.tool_type, ToolType::LassoSelection);

        if !is_selection_tool {
            return;
        }

        if let (Ok(window), Ok(_canvas), Ok((_camera, _camera_transform))) =
            (windows.single(), canvas_query.single(), camera.single()) {

            if mouse_input.just_pressed(MouseButton::Left) {
                if let Some(cursor_pos) = window.cursor_position() {
                    selection_state.is_selecting = true;
                    selection_state.selection_start = Some(cursor_pos);
                }
            } else if mouse_input.pressed(MouseButton::Left) && !selection_state.is_selecting {
                // Fallback for synthetic events
                if let Some(cursor_pos) = window.cursor_position() {
                    selection_state.is_selecting = true;
                    selection_state.selection_start = Some(cursor_pos);
                }
            } else if mouse_input.just_released(MouseButton::Left) && selection_state.is_selecting {
                if let (Some(start_pos), Some(end_pos)) = (selection_state.selection_start, window.cursor_position()) {
                    let min_x = start_pos.x.min(end_pos.x);
                    let min_y = start_pos.y.min(end_pos.y);
                    let max_x = start_pos.x.max(end_pos.x);
                    let max_y = start_pos.y.max(end_pos.y);

                    let width = (max_x - min_x) as u32;
                    let height = (max_y - min_y) as u32;

                    if width > 0 && height > 0 {
                        let selection = Selection::with_bounds(
                            Rect::new(min_x, min_y, max_x - min_x, max_y - min_y)
                        );
                        selection_state.active_selection = Some(selection);
                        println!("Created selection: {}x{} at ({:.1}, {:.1})", width, height, min_x, min_y);
                    }
                }
                selection_state.is_selecting = false;
                selection_state.selection_start = None;
            }
        }
    }
}

/// System to render selection overlay
pub fn render_selection_overlay(
    mut commands: Commands,
    selection_state: Res<SelectionState>,
    canvas_query: Query<&Canvas>,
    time: Res<Time>,
    selection_overlay_query: Query<Entity, With<SelectionOverlay>>,
) {
    // Remove existing overlay
    for entity in selection_overlay_query.iter() {
        commands.entity(entity).despawn();
    }

    if let Some(selection) = &selection_state.active_selection {
        if let Ok(_canvas) = canvas_query.single() {
            let selection_bounds = &selection.bounds;
            let width = selection_bounds.width();
            let height = selection_bounds.height();

            let _dash_phase = (time.elapsed_secs() * 2.0) % 1.0;

            commands.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Px(selection_bounds.min.x),
                    top: Val::Px(selection_bounds.min.y),
                    width: Val::Px(width),
                    height: Val::Px(height),
                    border: UiRect::all(Val::Px(2.0)),
                    ..default()
                },
                BackgroundColor(Color::srgba(0.2, 0.5, 1.0, 0.2)),
                BorderColor::all(Color::srgba(0.0, 0.0, 0.0, 0.8)),
                BorderRadius::all(Val::Px(1.0)),
                SelectionOverlay,
            ));
        }
    }
}

/// System to handle Ctrl+J keyboard shortcut for creating a new layer from selection
pub fn handle_new_layer_from_selection(
    keyboard: Res<ButtonInput<KeyCode>>,
    selection_state: Res<SelectionState>,
    mut commands: Commands,
    layer_query: Query<(&ImageLayerECS, &ImageBuffer)>,
    mut layer_stack: ResMut<LayerStack>,
) {
    let ctrl = keyboard.pressed(KeyCode::ControlLeft) || keyboard.pressed(KeyCode::ControlRight);

    if ctrl && keyboard.just_pressed(KeyCode::KeyJ) {
        let Some(selection) = &selection_state.active_selection else {
            println!("No active selection to create layer from");
            return;
        };

        let bounds = &selection.bounds;
        let bounds_width = bounds.width() as u32;
        let bounds_height = bounds.height() as u32;
        let bounds_x = bounds.min.x as u32;
        let bounds_y = bounds.min.y as u32;

        if bounds_width == 0 || bounds_height == 0 {
            println!("Selection has zero size");
            return;
        }

        let Some(source_entity) = layer_stack.layers.front().copied() else {
            println!("No layers to copy from");
            return;
        };

        let Ok((_source_layer, source_buffer)) = layer_query.get(source_entity) else {
            println!("Could not get source layer buffer");
            return;
        };

        println!("Creating new layer from selection: {}x{} at ({}, {})",
                 bounds_width, bounds_height, bounds_x, bounds_y);

        let mut new_data = vec![0u8; (source_buffer.width * source_buffer.height * 4) as usize];

        for y in 0..bounds_height {
            for x in 0..bounds_width {
                let src_x = bounds_x + x;
                let src_y = bounds_y + y;

                if src_x >= source_buffer.width || src_y >= source_buffer.height {
                    continue;
                }

                let src_idx = ((src_y * source_buffer.width + src_x) * 4) as usize;
                let dst_idx = ((src_y * source_buffer.width + src_x) * 4) as usize;

                if src_idx + 3 < source_buffer.data.len() && dst_idx + 3 < new_data.len() {
                    new_data[dst_idx] = source_buffer.data[src_idx];
                    new_data[dst_idx + 1] = source_buffer.data[src_idx + 1];
                    new_data[dst_idx + 2] = source_buffer.data[src_idx + 2];
                    new_data[dst_idx + 3] = source_buffer.data[src_idx + 3];
                }
            }
        }

        let layer_count = layer_query.iter().count();
        let new_layer = commands.spawn((
            ImageLayerECS {
                name: format!("Layer {} (from selection)", layer_count + 1),
                ..default()
            },
            ImageBuffer::from_raw(source_buffer.width, source_buffer.height, new_data),
            Transform::default(),
            GlobalTransform::default(),
        )).id();

        layer_stack.layers.push_back(new_layer);

        println!("Created new layer from selection: Layer {}", layer_count + 1);
    }
}
