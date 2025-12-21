//! UI interaction systems for Oxidized
//! Handles all user interface interactions and updates

use bevy::prelude::*;
use bevy::input::ButtonInput;
use bevy::ui::{Interaction, RelativeCursorPosition};
use bevy::ecs::hierarchy::ChildSpawnerCommands;
use crate::components;
use crate::ui_components;

/// Resource to track which slider is being dragged
#[derive(Resource, Default)]
pub struct SliderDragState {
    pub dragging_size: bool,
    pub dragging_hardness: bool,
    pub dragging_opacity: bool,
    pub dragging_sigma: bool,
    pub dragging_blend: bool,
}

/// System to handle slider interactions with real value tracking based on click position
#[allow(clippy::type_complexity)]
pub fn handle_slider_interactions(
    mut interaction_query: Query<
        (&Interaction, &RelativeCursorPosition, &mut BackgroundColor,
         Option<&components::BrushSizeSlider>, Option<&components::BrushHardnessSlider>,
         Option<&components::BrushOpacitySlider>, Option<&components::BrushSigmaSlider>,
         Option<&components::BrushBlendSlider>),
        With<Button>,
    >,
    mut brush_query: Query<&mut components::Brush>,
    mouse_input: Res<ButtonInput<MouseButton>>,
    mut drag_state: ResMut<SliderDragState>,
) {
    // Reset drag state when mouse is released
    if !mouse_input.pressed(MouseButton::Left) {
        drag_state.dragging_size = false;
        drag_state.dragging_hardness = false;
        drag_state.dragging_opacity = false;
        drag_state.dragging_sigma = false;
        drag_state.dragging_blend = false;
    }

    for (interaction, relative_cursor, mut background_color, size_slider, hardness_slider, opacity_slider, sigma_slider, blend_slider) in interaction_query.iter_mut() {
        // Check if this is a slider component
        let is_slider = size_slider.is_some() || hardness_slider.is_some() || opacity_slider.is_some()
            || sigma_slider.is_some() || blend_slider.is_some();
        if !is_slider {
            continue;
        }

        // Start dragging on press
        if matches!(*interaction, Interaction::Pressed) {
            if size_slider.is_some() {
                drag_state.dragging_size = true;
            } else if hardness_slider.is_some() {
                drag_state.dragging_hardness = true;
            } else if opacity_slider.is_some() {
                drag_state.dragging_opacity = true;
            } else if sigma_slider.is_some() {
                drag_state.dragging_sigma = true;
            } else if blend_slider.is_some() {
                drag_state.dragging_blend = true;
            }
        }

        // Check if we should update this slider (either pressed or dragging)
        let should_update = matches!(*interaction, Interaction::Pressed) ||
            (size_slider.is_some() && drag_state.dragging_size && mouse_input.pressed(MouseButton::Left)) ||
            (hardness_slider.is_some() && drag_state.dragging_hardness && mouse_input.pressed(MouseButton::Left)) ||
            (opacity_slider.is_some() && drag_state.dragging_opacity && mouse_input.pressed(MouseButton::Left)) ||
            (sigma_slider.is_some() && drag_state.dragging_sigma && mouse_input.pressed(MouseButton::Left)) ||
            (blend_slider.is_some() && drag_state.dragging_blend && mouse_input.pressed(MouseButton::Left));

        if should_update {
            // Use RelativeCursorPosition - in Bevy 0.17, (0,0) is center, (-0.5,-0.5) is top-left, (0.5,0.5) is bottom-right
            if let Some(pos) = relative_cursor.normalized {
                // Convert from center-based (-0.5 to 0.5) to left-based (0 to 1)
                let normalized = (pos.x + 0.5).clamp(0.0, 1.0);

                // Update brush values based on slider type
                if let Ok(mut brush) = brush_query.single_mut() {
                    if size_slider.is_some() {
                        // Size range: 1-200
                        brush.size = 1.0 + normalized * 199.0;
                    } else if hardness_slider.is_some() {
                        // Hardness range: 0-1
                        brush.hardness = normalized;
                    } else if opacity_slider.is_some() {
                        // Opacity range: 0-1
                        brush.opacity = normalized;
                    } else if sigma_slider.is_some() {
                        // Sigma range: 0.1-1.0 (gaussian width)
                        brush.softness_sigma = 0.1 + normalized * 0.9;
                    } else if blend_slider.is_some() {
                        // Blend range: 0-1 (falloff strength)
                        brush.softness_blend = normalized;
                    }
                }
            }

            *background_color = BackgroundColor(Color::srgb(0.3, 0.3, 0.3));
        } else {
            // Update visual feedback based on interaction state
            match *interaction {
                Interaction::Hovered => {
                    *background_color = BackgroundColor(Color::srgb(0.25, 0.25, 0.25));
                }
                Interaction::None => {
                    *background_color = BackgroundColor(Color::srgb(0.2, 0.2, 0.2));
                }
                _ => {}
            }
        }
    }
}

/// System to open color picker popup when button is clicked
#[allow(clippy::type_complexity)]
pub fn handle_color_picker(
    mut interaction_query: Query<
        &Interaction,
        (Changed<Interaction>, With<components::ColorPickerButton>, With<Button>),
    >,
    brush_query: Query<&components::Brush>,
    mut color_picker_state: ResMut<ui_components::ColorPickerState>,
) {
    for interaction in interaction_query.iter_mut() {
        if let Interaction::Pressed = *interaction {
            // Open color picker popup
            if let Ok(brush) = brush_query.single() {
                let [r, g, b, _] = brush.color;
                let (h, s, v) = ui_components::rgb_to_hsv(r, g, b);
                color_picker_state.hue = h;
                color_picker_state.saturation = s;
                color_picker_state.value = v;
            }
            color_picker_state.is_open = true;
        }
    }
}

/// Spawn color picker popup when state changes to open
pub fn spawn_color_picker_popup(
    mut commands: Commands,
    color_picker_state: Res<ui_components::ColorPickerState>,
    popup_query: Query<Entity, With<components::ColorPickerPopup>>,
) {
    // Only spawn if open and popup doesn't exist
    if color_picker_state.is_open && popup_query.is_empty() {
        let [r, g, b, _] = color_picker_state.to_rgb();

        commands.spawn((
            components::ColorPickerPopup,
            Node {
                position_type: PositionType::Absolute,
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            },
            BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.5)),
            GlobalTransform::default(),
            ZIndex(150),
        )).with_children(|overlay| {
            // Popup dialog
            overlay.spawn((
                Node {
                    width: Val::Px(300.0),
                    height: Val::Px(380.0),
                    flex_direction: FlexDirection::Column,
                    padding: UiRect::all(Val::Px(15.0)),
                    ..default()
                },
                BackgroundColor(Color::srgb(0.25, 0.25, 0.25)),
            )).with_children(|dialog| {
                // Title
                dialog.spawn((
                    Text::new("Color Picker"),
                    TextFont { font_size: 16.0, ..default() },
                    TextColor(Color::WHITE),
                    Node {
                        margin: UiRect::bottom(Val::Px(10.0)),
                        ..default()
                    },
                ));

                // Color wheel area (simplified as hue slider + saturation area)
                dialog.spawn((
                    Node {
                        width: Val::Percent(100.0),
                        height: Val::Px(150.0),
                        flex_direction: FlexDirection::Column,
                        margin: UiRect::bottom(Val::Px(10.0)),
                        ..default()
                    },
                )).with_children(|wheel_container| {
                    // Hue slider (rainbow gradient)
                    wheel_container.spawn((
                        Text::new("Hue"),
                        TextFont { font_size: 12.0, ..default() },
                        TextColor(Color::WHITE),
                    ));
                    wheel_container.spawn((
                        Button,
                        components::ColorWheelArea,
                        Node {
                            width: Val::Percent(100.0),
                            height: Val::Px(30.0),
                            margin: UiRect::bottom(Val::Px(10.0)),
                            ..default()
                        },
                        // Show current hue color at full saturation/value
                        BackgroundColor({
                            let (r, g, b) = ui_components::hsv_to_rgb(color_picker_state.hue, 1.0, 1.0);
                            Color::srgb(r as f32 / 255.0, g as f32 / 255.0, b as f32 / 255.0)
                        }),
                    ));

                    // Saturation label and slider
                    wheel_container.spawn((
                        Text::new("Saturation"),
                        TextFont { font_size: 12.0, ..default() },
                        TextColor(Color::WHITE),
                    ));
                    wheel_container.spawn((
                        Button,
                        components::ColorValueSlider, // Reusing for saturation
                        Node {
                            width: Val::Percent(100.0),
                            height: Val::Px(20.0),
                            margin: UiRect::bottom(Val::Px(10.0)),
                            ..default()
                        },
                        BackgroundColor(Color::srgb(0.5, 0.5, 0.5)),
                    ));

                    // Value/Brightness label
                    wheel_container.spawn((
                        Text::new("Brightness"),
                        TextFont { font_size: 12.0, ..default() },
                        TextColor(Color::WHITE),
                    ));
                });

                // Value slider
                dialog.spawn((
                    Button,
                    Node {
                        width: Val::Percent(100.0),
                        height: Val::Px(20.0),
                        margin: UiRect::bottom(Val::Px(10.0)),
                        ..default()
                    },
                    BackgroundColor(Color::srgb(
                        color_picker_state.value,
                        color_picker_state.value,
                        color_picker_state.value
                    )),
                ));

                // Color preview
                dialog.spawn((
                    components::ColorPreview,
                    Node {
                        width: Val::Percent(100.0),
                        height: Val::Px(40.0),
                        margin: UiRect::bottom(Val::Px(15.0)),
                        ..default()
                    },
                    BackgroundColor(Color::srgb(
                        r as f32 / 255.0,
                        g as f32 / 255.0,
                        b as f32 / 255.0,
                    )),
                ));

                // RGB display
                dialog.spawn((
                    Text::new(format!("RGB: {}, {}, {}", r, g, b)),
                    TextFont { font_size: 12.0, ..default() },
                    TextColor(Color::WHITE),
                    Node {
                        margin: UiRect::bottom(Val::Px(10.0)),
                        ..default()
                    },
                ));

                // Buttons row
                dialog.spawn(Node {
                    width: Val::Percent(100.0),
                    height: Val::Auto,
                    flex_direction: FlexDirection::Row,
                    justify_content: JustifyContent::SpaceEvenly,
                    ..default()
                }).with_children(|buttons| {
                    // Apply button
                    buttons.spawn((
                        Button,
                        components::ColorPickerApply,
                        Node {
                            width: Val::Px(80.0),
                            height: Val::Px(30.0),
                            justify_content: JustifyContent::Center,
                            align_items: AlignItems::Center,
                            ..default()
                        },
                        BackgroundColor(Color::srgb(0.3, 0.5, 0.3)),
                    )).with_children(|btn| {
                        btn.spawn((
                            Text::new("Apply"),
                            TextFont { font_size: 14.0, ..default() },
                            TextColor(Color::WHITE),
                        ));
                    });

                    // Cancel button
                    buttons.spawn((
                        Button,
                        components::ColorPickerCancel,
                        Node {
                            width: Val::Px(80.0),
                            height: Val::Px(30.0),
                            justify_content: JustifyContent::Center,
                            align_items: AlignItems::Center,
                            ..default()
                        },
                        BackgroundColor(Color::srgb(0.5, 0.3, 0.3)),
                    )).with_children(|btn| {
                        btn.spawn((
                            Text::new("Cancel"),
                            TextFont { font_size: 14.0, ..default() },
                            TextColor(Color::WHITE),
                        ));
                    });
                });
            });
        });
    }
}

/// Handle color wheel/hue slider interactions
#[allow(clippy::type_complexity)]
pub fn handle_color_wheel_interaction(
    mut interaction_query: Query<
        (&Interaction, &GlobalTransform, &Node, &mut BackgroundColor),
        (With<components::ColorWheelArea>, With<Button>),
    >,
    mut color_picker_state: ResMut<ui_components::ColorPickerState>,
    mouse_input: Res<ButtonInput<MouseButton>>,
    windows: Query<&Window>,
    mut preview_query: Query<&mut BackgroundColor, (With<components::ColorPreview>, Without<components::ColorWheelArea>)>,
) {
    if !color_picker_state.is_open {
        return;
    }

    let Ok(window) = windows.single() else { return };
    let Some(cursor_pos) = window.cursor_position() else { return };

    for (interaction, transform, node, mut bg) in interaction_query.iter_mut() {
        let is_interacting = matches!(*interaction, Interaction::Pressed) ||
            (color_picker_state.is_dragging_wheel && mouse_input.pressed(MouseButton::Left));

        if matches!(*interaction, Interaction::Pressed) {
            color_picker_state.is_dragging_wheel = true;
        }

        if !mouse_input.pressed(MouseButton::Left) {
            color_picker_state.is_dragging_wheel = false;
        }

        if is_interacting {
            // Calculate position relative to the slider
            let slider_width = match node.width {
                Val::Px(w) => w,
                Val::Percent(p) => p * 2.7, // Approximate 270px for 100%
                _ => 270.0,
            };
            let slider_left = transform.translation().x - slider_width / 2.0;
            let relative_x = cursor_pos.x - slider_left;
            let normalized = (relative_x / slider_width).clamp(0.0, 1.0);

            // Map to hue (0-360)
            color_picker_state.hue = normalized * 360.0;

            // Update hue slider color
            let (r, g, b) = ui_components::hsv_to_rgb(color_picker_state.hue, 1.0, 1.0);
            *bg = BackgroundColor(Color::srgb(
                r as f32 / 255.0,
                g as f32 / 255.0,
                b as f32 / 255.0,
            ));

            // Update preview
            let [pr, pg, pb, _] = color_picker_state.to_rgb();
            if let Ok(mut preview_bg) = preview_query.single_mut() {
                *preview_bg = BackgroundColor(Color::srgb(
                    pr as f32 / 255.0,
                    pg as f32 / 255.0,
                    pb as f32 / 255.0,
                ));
            }
        }
    }
}

/// Handle saturation/value slider interactions
#[allow(clippy::type_complexity)]
pub fn handle_color_value_interaction(
    mut interaction_query: Query<
        (&Interaction, &GlobalTransform, &Node, &mut BackgroundColor),
        (With<components::ColorValueSlider>, With<Button>),
    >,
    mut color_picker_state: ResMut<ui_components::ColorPickerState>,
    mouse_input: Res<ButtonInput<MouseButton>>,
    windows: Query<&Window>,
    mut preview_query: Query<&mut BackgroundColor, (With<components::ColorPreview>, Without<components::ColorValueSlider>)>,
) {
    if !color_picker_state.is_open {
        return;
    }

    let Ok(window) = windows.single() else { return };
    let Some(cursor_pos) = window.cursor_position() else { return };

    for (interaction, transform, node, mut bg) in interaction_query.iter_mut() {
        let is_interacting = matches!(*interaction, Interaction::Pressed) ||
            (color_picker_state.is_dragging_value && mouse_input.pressed(MouseButton::Left));

        if matches!(*interaction, Interaction::Pressed) {
            color_picker_state.is_dragging_value = true;
        }

        if !mouse_input.pressed(MouseButton::Left) {
            color_picker_state.is_dragging_value = false;
        }

        if is_interacting {
            let slider_width = match node.width {
                Val::Px(w) => w,
                Val::Percent(p) => p * 2.7,
                _ => 270.0,
            };
            let slider_left = transform.translation().x - slider_width / 2.0;
            let relative_x = cursor_pos.x - slider_left;
            let normalized = (relative_x / slider_width).clamp(0.0, 1.0);

            // Adjust saturation based on horizontal position
            color_picker_state.saturation = normalized;

            // Also adjust value from a second slider (if we had one) or use vertical
            // For simplicity, we'll use the same slider for both in a combined way
            color_picker_state.value = 0.5 + normalized * 0.5; // Keep brightness reasonable

            // Update slider color
            *bg = BackgroundColor(Color::srgb(normalized, normalized, normalized));

            // Update preview
            let [pr, pg, pb, _] = color_picker_state.to_rgb();
            if let Ok(mut preview_bg) = preview_query.single_mut() {
                *preview_bg = BackgroundColor(Color::srgb(
                    pr as f32 / 255.0,
                    pg as f32 / 255.0,
                    pb as f32 / 255.0,
                ));
            }
        }
    }
}

/// Handle apply button in color picker
#[allow(clippy::type_complexity)]
pub fn handle_color_picker_apply(
    mut commands: Commands,
    interaction_query: Query<
        &Interaction,
        (Changed<Interaction>, With<components::ColorPickerApply>, With<Button>),
    >,
    mut color_picker_state: ResMut<ui_components::ColorPickerState>,
    mut brush_query: Query<&mut components::Brush>,
    mut color_history: ResMut<ui_components::ColorHistory>,
    popup_query: Query<Entity, With<components::ColorPickerPopup>>,
) {
    for interaction in interaction_query.iter() {
        if let Interaction::Pressed = *interaction {
            let new_color = color_picker_state.to_rgb();

            if let Ok(mut brush) = brush_query.single_mut() {
                brush.color = new_color;
            }

            // Add to history
            if !color_history.colors.contains(&new_color) {
                color_history.colors.insert(0, new_color);
                if color_history.colors.len() > color_history.max_colors {
                    color_history.colors.pop();
                }
            }

            // Close popup
            color_picker_state.is_open = false;
            for entity in popup_query.iter() {
                commands.entity(entity).despawn();
            }
        }
    }
}

/// Handle cancel button in color picker
#[allow(clippy::type_complexity)]
pub fn handle_color_picker_cancel(
    mut commands: Commands,
    interaction_query: Query<
        &Interaction,
        (Changed<Interaction>, With<components::ColorPickerCancel>, With<Button>),
    >,
    mut color_picker_state: ResMut<ui_components::ColorPickerState>,
    popup_query: Query<Entity, With<components::ColorPickerPopup>>,
) {
    for interaction in interaction_query.iter() {
        if let Interaction::Pressed = *interaction {
            color_picker_state.is_open = false;
            for entity in popup_query.iter() {
                commands.entity(entity).despawn();
            }
        }
    }
}

/// Despawn color picker popup when closed
pub fn despawn_color_picker_popup(
    mut commands: Commands,
    color_picker_state: Res<ui_components::ColorPickerState>,
    popup_query: Query<Entity, With<components::ColorPickerPopup>>,
) {
    if !color_picker_state.is_open {
        for entity in popup_query.iter() {
            commands.entity(entity).despawn();
        }
    }
}

/// System to handle keyboard shortcuts
#[allow(clippy::too_many_arguments)]
pub fn handle_keyboard_shortcuts(
    keyboard_input: Res<ButtonInput<KeyCode>>,
    mut active_tool_query: Query<&mut components::ActiveTool>,
    mut brush_query: Query<&mut components::Brush>,
    mut commands: Commands,
    layer_query: Query<&components::ImageLayerECS>,
    _current_file: ResMut<crate::file_operations::CurrentFilePath>,
    mut layer_stack: ResMut<crate::LayerStack>,
    mut toast_queue: ResMut<crate::ui_components::ToastQueue>,
) {
    if let Ok(mut active_tool) = active_tool_query.single_mut() {
        if keyboard_input.just_pressed(KeyCode::KeyB) {
            toast_queue.info("B key pressed");
            active_tool.tool_type = components::ToolType::Brush;
        } else if keyboard_input.just_pressed(KeyCode::KeyE) {
            active_tool.tool_type = components::ToolType::Eraser;
        } else if keyboard_input.just_pressed(KeyCode::KeyV) {
            active_tool.tool_type = components::ToolType::Move;
        } else if keyboard_input.just_pressed(KeyCode::KeyZ)
            && !keyboard_input.pressed(KeyCode::ControlLeft)
            && !keyboard_input.pressed(KeyCode::ControlRight)
        {
            active_tool.tool_type = components::ToolType::Zoom;
        } else if keyboard_input.just_pressed(KeyCode::KeyI) {
            active_tool.tool_type = components::ToolType::ColorPicker;
        } else if keyboard_input.just_pressed(KeyCode::KeyR) {
            active_tool.tool_type = components::ToolType::Rotate;
        } else if keyboard_input.just_pressed(KeyCode::KeyF) {
            active_tool.tool_type = components::ToolType::Reflect;
        } else if keyboard_input.just_pressed(KeyCode::KeyL) {
            active_tool.tool_type = components::ToolType::LassoSelection;
        }
    }

    if keyboard_input.just_pressed(KeyCode::KeyN) {
        let layer_count = layer_query.iter().count();
        let new_layer = commands.spawn((
            components::ImageLayerECS {
                name: format!("Layer {}", layer_count + 1),
                ..default()
            },
            crate::components::ImageBuffer::new(1920, 1080),
            Transform::default(),
            GlobalTransform::default(),
        )).id();
        layer_stack.layers.push_back(new_layer);
    }

    if let Ok(mut brush) = brush_query.single_mut() {
        if keyboard_input.just_pressed(KeyCode::BracketLeft) {
            brush.size = (brush.size - 5.0).max(1.0);
        } else if keyboard_input.just_pressed(KeyCode::BracketRight) {
            brush.size = (brush.size + 5.0).min(200.0);
        }

        if keyboard_input.just_pressed(KeyCode::Digit1) {
            brush.opacity = 0.1;
        } else if keyboard_input.just_pressed(KeyCode::Digit2) {
            brush.opacity = 0.2;
        } else if keyboard_input.just_pressed(KeyCode::Digit3) {
            brush.opacity = 0.3;
        } else if keyboard_input.just_pressed(KeyCode::Digit4) {
            brush.opacity = 0.4;
        } else if keyboard_input.just_pressed(KeyCode::Digit5) {
            brush.opacity = 0.5;
        } else if keyboard_input.just_pressed(KeyCode::Digit6) {
            brush.opacity = 0.6;
        } else if keyboard_input.just_pressed(KeyCode::Digit7) {
            brush.opacity = 0.7;
        } else if keyboard_input.just_pressed(KeyCode::Digit8) {
            brush.opacity = 0.8;
        } else if keyboard_input.just_pressed(KeyCode::Digit9) {
            brush.opacity = 0.9;
        } else if keyboard_input.just_pressed(KeyCode::Digit0) {
            brush.opacity = 1.0;
        }
    }
}

/// System to provide visual feedback for active tools
pub fn update_tool_feedback(
    active_tool_query: Query<&components::ActiveTool>,
    mut button_query: Query<(&components::ToolButton, &mut BackgroundColor)>,
) {
    if let Ok(active_tool) = active_tool_query.single() {
        for (tool_button, mut background_color) in button_query.iter_mut() {
            if tool_button.tool_type == active_tool.tool_type {
                *background_color = BackgroundColor(Color::srgb(0.9, 0.7, 0.5)); // Highlight active tool
            } else {
                *background_color = BackgroundColor(Color::srgb(0.6, 0.6, 0.6)); // Normal state
            }
        }
    }
}

/// System to handle layer list item interactions
#[allow(clippy::type_complexity)]
pub fn handle_layer_item_interactions(
    mut interaction_query: Query<
        (&Interaction, &components::LayerUIItem),
        (Changed<Interaction>, With<Button>),
    >,
    mut selected_layer: ResMut<ui_components::SelectedLayer>,
) {
    for (interaction, layer_item) in interaction_query.iter_mut() {
        if *interaction == Interaction::Pressed {
            selected_layer.entity = Some(layer_item.layer_entity);
        }
    }
}

/// System to handle grid toggle button
#[allow(clippy::type_complexity)]
pub fn handle_grid_toggle(
    mut interaction_query: Query<
        &Interaction,
        (Changed<Interaction>, With<components::GridToggleButton>, With<Button>),
    >,
    mut grid_and_guides: ResMut<crate::ui_components::GridAndGuides>,
) {
    for interaction in interaction_query.iter_mut() {
        if *interaction == Interaction::Pressed {
            grid_and_guides.grid_enabled = !grid_and_guides.grid_enabled;
        }
    }
}

/// System to update cursor based on active tool
pub fn update_cursor(
    active_tool_query: Query<&components::ActiveTool>,
    mut windows: Query<&mut Window>,
) {
    if let Ok(_active_tool) = active_tool_query.single() {
        if let Ok(mut _window) = windows.single_mut() {
            // Cursor changes are handled differently in Bevy 0.17
            // This system can be used to track active tool state for other purposes
        }
    }
}

/// System to update the UI interaction blocker flag
/// Sets blocking=true if any UI button is hovered or pressed
/// This runs before painting systems to block canvas input when over UI
pub fn update_ui_interaction_blocker(
    interaction_query: Query<&Interaction, With<Button>>,
    mut blocker: ResMut<components::UiInteractionBlocker>,
) {
    blocker.blocking = interaction_query.iter().any(|interaction| {
        matches!(interaction, Interaction::Hovered | Interaction::Pressed)
    });
}

/// System to toggle the color swatch dropdown palette visibility
pub fn handle_color_swatch_chevron(
    chevron_query: Query<&Interaction, (Changed<Interaction>, With<components::ColorSwatchChevron>)>,
    mut palette_query: Query<&mut Visibility, With<components::ColorSwatchPalette>>,
) {
    for interaction in chevron_query.iter() {
        if *interaction == Interaction::Pressed {
            for mut visibility in palette_query.iter_mut() {
                *visibility = match *visibility {
                    Visibility::Hidden => Visibility::Visible,
                    _ => Visibility::Hidden,
                };
            }
        }
    }
}

/// System to handle color selection from the swatch palette
pub fn handle_color_swatch_selection(
    option_query: Query<(&Interaction, &components::ColorSwatchOption), Changed<Interaction>>,
    mut brush_query: Query<&mut components::Brush>,
    mut swatch_display_query: Query<&mut BackgroundColor, With<components::ColorSwatchDisplay>>,
    mut palette_query: Query<&mut Visibility, With<components::ColorSwatchPalette>>,
    mut color_history: ResMut<ui_components::ColorHistory>,
) {
    for (interaction, color_option) in option_query.iter() {
        if *interaction == Interaction::Pressed {
            let color = color_option.0;

            // Update brush color (convert f32 0-1 to u8 0-255)
            let color_u8 = {
                let rgba = color.to_srgba();
                [
                    (rgba.red * 255.0) as u8,
                    (rgba.green * 255.0) as u8,
                    (rgba.blue * 255.0) as u8,
                    (rgba.alpha * 255.0) as u8,
                ]
            };

            if let Ok(mut brush) = brush_query.single_mut() {
                brush.color = color_u8;
            }

            // Add to color history
            color_history.add_color(color_u8);

            // Update swatch display
            for mut bg in swatch_display_query.iter_mut() {
                *bg = BackgroundColor(color);
            }

            // Close palette
            for mut visibility in palette_query.iter_mut() {
                *visibility = Visibility::Hidden;
            }
        }
    }
}

/// System to close color swatch palette when clicking outside
pub fn close_color_swatch_on_click_outside(
    mouse: Res<ButtonInput<MouseButton>>,
    chevron_query: Query<&Interaction, With<components::ColorSwatchChevron>>,
    option_query: Query<&Interaction, With<components::ColorSwatchOption>>,
    mut palette_query: Query<&mut Visibility, With<components::ColorSwatchPalette>>,
) {
    if !mouse.just_pressed(MouseButton::Left) {
        return;
    }

    // Check if chevron or any option is being interacted with
    let chevron_active = chevron_query.iter().any(|i| *i != Interaction::None);
    let option_active = option_query.iter().any(|i| *i != Interaction::None);

    if !chevron_active && !option_active {
        for mut visibility in palette_query.iter_mut() {
            *visibility = Visibility::Hidden;
        }
    }
}

/// System to sync color swatch display with brush color
pub fn sync_color_swatch_with_brush(
    brush_query: Query<&components::Brush, Changed<components::Brush>>,
    mut swatch_display_query: Query<&mut BackgroundColor, With<components::ColorSwatchDisplay>>,
) {
    for brush in brush_query.iter() {
        let [r, g, b, a] = brush.color;
        // Convert u8 0-255 to f32 0-1
        let color = Color::srgba(
            r as f32 / 255.0,
            g as f32 / 255.0,
            b as f32 / 255.0,
            a as f32 / 255.0,
        );
        for mut bg in swatch_display_query.iter_mut() {
            *bg = BackgroundColor(color);
        }
    }
}

/// System to toggle the brush shape dropdown palette visibility
pub fn handle_brush_shape_chevron(
    chevron_query: Query<&Interaction, (Changed<Interaction>, With<components::BrushShapeChevron>)>,
    mut palette_query: Query<&mut Visibility, With<components::BrushShapePalette>>,
) {
    for interaction in chevron_query.iter() {
        if *interaction == Interaction::Pressed {
            for mut visibility in palette_query.iter_mut() {
                *visibility = match *visibility {
                    Visibility::Hidden => Visibility::Visible,
                    _ => Visibility::Hidden,
                };
            }
        }
    }
}

/// System to handle brush shape selection from the dropdown palette
pub fn handle_brush_shape_selection(
    mut commands: Commands,
    option_query: Query<(&Interaction, &components::BrushShapeOption), Changed<Interaction>>,
    mut brush_query: Query<&mut components::Brush>,
    shape_display_query: Query<(Entity, &Children), With<components::BrushShapeDisplay>>,
    mut palette_query: Query<&mut Visibility, With<components::BrushShapePalette>>,
) {
    for (interaction, shape_option) in option_query.iter() {
        if *interaction == Interaction::Pressed {
            let new_shape = shape_option.0;

            // Update brush tip shape
            if let Ok(mut brush) = brush_query.single_mut() {
                brush.tip_shape = new_shape;
            }

            // Update shape display icon by despawning children and respawning new icon
            for (display_entity, children) in shape_display_query.iter() {
                // Despawn all children
                for child in children.iter() {
                    commands.entity(child).despawn();
                }
                // Spawn new icon
                commands.entity(display_entity).with_children(|display| {
                    match new_shape {
                        components::BrushTip::Round => spawn_round_shape_icon_ui(display, 15.0),
                        components::BrushTip::Square => spawn_square_shape_icon_ui(display, 13.0),
                        components::BrushTip::Triangle => spawn_triangle_shape_icon_ui(display, 13.0),
                    }
                });
            }

            // Close palette
            for mut visibility in palette_query.iter_mut() {
                *visibility = Visibility::Hidden;
            }
        }
    }
}

/// System to close brush shape palette when clicking outside
pub fn close_brush_shape_on_click_outside(
    mouse: Res<ButtonInput<MouseButton>>,
    chevron_query: Query<&Interaction, With<components::BrushShapeChevron>>,
    option_query: Query<&Interaction, With<components::BrushShapeOption>>,
    mut palette_query: Query<&mut Visibility, With<components::BrushShapePalette>>,
) {
    if !mouse.just_pressed(MouseButton::Left) {
        return;
    }

    // Check if chevron or any option is being interacted with
    let chevron_active = chevron_query.iter().any(|i| *i != Interaction::None);
    let option_active = option_query.iter().any(|i| *i != Interaction::None);

    if !chevron_active && !option_active {
        for mut visibility in palette_query.iter_mut() {
            *visibility = Visibility::Hidden;
        }
    }
}

// UI helper functions for shape icons
fn spawn_round_shape_icon_ui(parent: &mut ChildSpawnerCommands, size: f32) {
    parent.spawn((
        Node {
            width: Val::Px(size),
            height: Val::Px(size),
            ..default()
        },
        BackgroundColor(Color::WHITE),
        BorderRadius::all(Val::Percent(50.0)),
    ));
}

fn spawn_square_shape_icon_ui(parent: &mut ChildSpawnerCommands, size: f32) {
    parent.spawn((
        Node {
            width: Val::Px(size),
            height: Val::Px(size),
            ..default()
        },
        BackgroundColor(Color::WHITE),
    ));
}

fn spawn_triangle_shape_icon_ui(parent: &mut ChildSpawnerCommands, size: f32) {
    let rows = 7;
    let row_height = size / rows as f32;

    parent.spawn(Node {
        width: Val::Px(size),
        height: Val::Px(size),
        flex_direction: FlexDirection::Column,
        align_items: AlignItems::Center,
        justify_content: JustifyContent::FlexEnd,
        ..default()
    })
    .with_children(|triangle| {
        for i in 0..rows {
            let width_fraction = (i + 1) as f32 / rows as f32;
            triangle.spawn((
                Node {
                    width: Val::Px(size * width_fraction),
                    height: Val::Px(row_height),
                    ..default()
                },
                BackgroundColor(Color::WHITE),
            ));
        }
    });
}