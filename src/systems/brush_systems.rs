// Brush and tool systems

use bevy::prelude::*;
use crate::components::{
    Brush, BrushCursor, BrushTip, ColorHistoryButton, ColorHistoryContainer,
    ColorPickerButton, BrushShapeButton, StrokeModeButton, StrokeModeButtonText,
    WetOnWetCheckbox, WetOnWetCheckboxMark, StrokeMode, ToolType, ActiveTool, ToolButton,
    BrushSizeSliderFill, BrushSizeSliderText, BrushHardnessSliderFill, BrushHardnessSliderText,
    BrushOpacitySliderFill, BrushOpacitySliderText, BrushSigmaSliderFill, BrushSigmaSliderText,
    BrushBlendSliderFill, BrushBlendSliderText, BrushShapeTextures, ImageBuffer, ImageLayerECS,
};
use crate::ui_components;

/// System to handle tool button interactions
#[allow(clippy::type_complexity)]
pub fn handle_tool_buttons(
    mut interaction_query: Query<
        (&Interaction, &ToolButton, &mut BackgroundColor),
        (Changed<Interaction>, With<Button>),
    >,
    mut active_tool_query: Query<&mut ActiveTool>,
) {
    for (interaction, tool_button, mut background_color) in interaction_query.iter_mut() {
        match *interaction {
            Interaction::Pressed => {
                if let Ok(mut active_tool) = active_tool_query.single_mut() {
                    active_tool.tool_type = tool_button.tool_type;
                }
                *background_color = BackgroundColor(Color::srgb(0.5, 0.5, 0.5));
            }
            Interaction::Hovered => {
                *background_color = BackgroundColor(Color::srgb(0.4, 0.4, 0.4));
            }
            Interaction::None => {
                *background_color = BackgroundColor(Color::srgb(0.3, 0.3, 0.3));
            }
        }
    }
}

/// System to update tool button appearance based on active tool
pub fn update_tool_button_appearance(
    active_tool_query: Query<&ActiveTool>,
    mut button_query: Query<(&ToolButton, &mut BackgroundColor)>,
) {
    if let Ok(active_tool) = active_tool_query.single() {
        for (tool_button, mut background_color) in button_query.iter_mut() {
            if tool_button.tool_type == active_tool.tool_type {
                *background_color = BackgroundColor(Color::srgb(0.6, 0.6, 0.6));
            } else {
                *background_color = BackgroundColor(Color::srgb(0.3, 0.3, 0.3));
            }
        }
    }
}

/// System to update brush settings UI based on current brush
pub fn update_brush_settings_ui(
    brush_query: Query<&Brush>,
    mut color_button_query: Query<&mut BackgroundColor, With<ColorPickerButton>>,
) {
    if let Ok(brush) = brush_query.single() {
        if let Ok(mut background_color) = color_button_query.single_mut() {
            let [r, g, b, _] = brush.color;
            *background_color = BackgroundColor(Color::srgb(
                r as f32 / 255.0,
                g as f32 / 255.0,
                b as f32 / 255.0,
            ));
        }
    }
}

/// System to handle brush size slider - interactions handled by ui_systems
pub fn handle_brush_size_slider() {
    // Brush size slider interactions are handled by handle_slider_interactions in ui_systems
}

/// System to handle brush hardness slider - interactions handled by ui_systems
pub fn handle_brush_hardness_slider() {
    // Brush hardness slider interactions are handled by handle_slider_interactions in ui_systems
}

/// System to handle brush opacity slider - interactions handled by ui_systems
pub fn handle_brush_opacity_slider() {
    // Brush opacity slider interactions are handled by handle_slider_interactions in ui_systems
}

/// System to handle color picker button
#[allow(clippy::type_complexity)]
pub fn handle_color_picker_button(
    interaction_query: Query<
        &Interaction,
        (Changed<Interaction>, With<ColorPickerButton>, With<Button>),
    >,
    mut brush_query: Query<&mut Brush>,
) {
    for interaction in interaction_query.iter() {
        if let Interaction::Pressed = *interaction {
            if let Ok(mut brush) = brush_query.single_mut() {
                let current_color = brush.color;
                brush.color = match current_color {
                    [0, 0, 0, 255] => [255, 255, 255, 255],
                    [255, 255, 255, 255] => [255, 0, 0, 255],
                    [255, 0, 0, 255] => [0, 255, 0, 255],
                    [0, 255, 0, 255] => [0, 0, 255, 255],
                    [0, 0, 255, 255] => [255, 255, 0, 255],
                    _ => [0, 0, 0, 255],
                };
                println!("Brush color set to: {:?}", brush.color);
            }
        }
    }
}

/// System to handle color picker tool (eyedropper)
pub fn handle_color_picker_tool(
    mouse_input: Res<ButtonInput<MouseButton>>,
    active_tool_query: Query<&ActiveTool>,
    windows: Query<&Window>,
    camera: Query<(&Camera, &GlobalTransform)>,
    mut brush_query: Query<&mut Brush>,
    layer_query: Query<(&ImageBuffer, &ImageLayerECS)>,
    selected_layer: Res<ui_components::SelectedLayer>,
) {
    if mouse_input.just_pressed(MouseButton::Left) {
        if let Ok(active_tool) = active_tool_query.single() {
            if active_tool.tool_type == ToolType::ColorPicker {
                if let Ok(window) = windows.single() {
                    if let Some(cursor_pos) = window.cursor_position() {
                        if let Ok((camera, camera_transform)) = camera.single() {
                            if let Ok(world_pos) = camera.viewport_to_world_2d(camera_transform, cursor_pos) {
                                let pixel_x = (world_pos.x + 960.0) as u32;
                                let pixel_y = (world_pos.y + 540.0) as u32;

                                if let Some(selected_entity) = selected_layer.entity {
                                    if let Ok((buffer, _)) = layer_query.get(selected_entity) {
                                        if pixel_x < buffer.width && pixel_y < buffer.height {
                                            let pixel_index = ((pixel_y * buffer.width + pixel_x) * 4) as usize;
                                            if pixel_index + 3 < buffer.data.len() {
                                                let r = buffer.data[pixel_index];
                                                let g = buffer.data[pixel_index + 1];
                                                let b = buffer.data[pixel_index + 2];
                                                let a = buffer.data[pixel_index + 3];

                                                if let Ok(mut brush) = brush_query.single_mut() {
                                                    brush.color = [r, g, b, a];
                                                    println!("Picked color: [{}, {}, {}, {}]", r, g, b, a);
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

/// System to handle brush shape button
#[allow(clippy::type_complexity)]
pub fn handle_brush_shape_button(
    mut interaction_query: Query<
        (&Interaction, &Children),
        (Changed<Interaction>, With<BrushShapeButton>, With<Button>),
    >,
    mut brush_query: Query<&mut Brush>,
    mut text_query: Query<&mut Text>,
) {
    for (interaction, children) in interaction_query.iter_mut() {
        if let Interaction::Pressed = *interaction {
            if let Ok(mut brush) = brush_query.single_mut() {
                brush.tip_shape = match brush.tip_shape {
                    BrushTip::Round => BrushTip::Square,
                    BrushTip::Square => BrushTip::Triangle,
                    BrushTip::Triangle => BrushTip::Round,
                };

                let shape_name = match brush.tip_shape {
                    BrushTip::Round => "Round",
                    BrushTip::Square => "Square",
                    BrushTip::Triangle => "Triangle",
                };

                for child in children.iter() {
                    if let Ok(mut text) = text_query.get_mut(child) {
                        text.0 = shape_name.to_string();
                    }
                }

                println!("Brush shape set to: {}", shape_name);
            }
        }
    }
}

/// System to update color history UI
pub fn update_color_history_ui(
    mut commands: Commands,
    color_history: Res<ui_components::ColorHistory>,
    container_query: Query<Entity, With<ColorHistoryContainer>>,
    color_button_query: Query<(Entity, &ColorHistoryButton)>,
) {
    if let Ok(container_entity) = container_query.single() {
        for (entity, _) in color_button_query.iter() {
            commands.entity(entity).despawn();
        }

        for (i, &color) in color_history.colors.iter().enumerate() {
            if i >= color_history.max_colors {
                break;
            }

            commands.entity(container_entity).with_children(|parent| {
                parent.spawn((
                    Button,
                    Node {
                        width: Val::Px(20.0),
                        height: Val::Px(20.0),
                        margin: UiRect::right(Val::Px(2.0)),
                        ..default()
                    },
                    BackgroundColor(Color::srgb(
                        color[0] as f32 / 255.0,
                        color[1] as f32 / 255.0,
                        color[2] as f32 / 255.0,
                    )),
                    ColorHistoryButton { color },
                ));
            });
        }
    }
}

/// System to handle color history button clicks
#[allow(clippy::type_complexity)]
pub fn handle_color_history_click(
    interaction_query: Query<
        (&Interaction, &ColorHistoryButton),
        (Changed<Interaction>, With<Button>),
    >,
    mut brush_query: Query<&mut Brush>,
) {
    for (interaction, color_button) in interaction_query.iter() {
        if let Interaction::Pressed = *interaction {
            if let Ok(mut brush) = brush_query.single_mut() {
                brush.color = color_button.color;
                println!("Selected color from history: RGB({},{},{})",
                    color_button.color[0], color_button.color[1], color_button.color[2]);
            }
        }
    }
}


/// System to update brush cursor position and size (world-space sprite)
pub fn update_brush_cursor(
    windows: Query<&Window>,
    brush_query: Query<&Brush>,
    active_tool_query: Query<&ActiveTool>,
    canvas_transform: Res<super::canvas_systems::CanvasTransformResource>,
    camera_query: Query<(&Camera, &GlobalTransform)>,
    shape_textures: Option<Res<BrushShapeTextures>>,
    mut cursor_query: Query<(&mut Transform, &mut Visibility, &mut Sprite), With<BrushCursor>>,
) {
    let Ok((mut transform, mut visibility, mut sprite)) = cursor_query.single_mut() else {
        return;
    };

    let brush = brush_query.iter().next().cloned().unwrap_or_default();
    let current_tool = active_tool_query.iter().next().map(|t| t.tool_type).unwrap_or(ToolType::Brush);

    // Only show cursor for brush/eraser tools
    let is_paint_tool = matches!(current_tool, ToolType::Brush | ToolType::Eraser);

    if !is_paint_tool {
        *visibility = Visibility::Hidden;
        return;
    }

    // Get camera for coordinate conversion
    let Ok((camera, camera_transform_global)) = camera_query.single() else {
        *visibility = Visibility::Hidden;
        return;
    };

    // Get cursor screen position
    let Ok(window) = windows.single() else { return };
    let Some(cursor_screen_pos) = window.cursor_position() else {
        *visibility = Visibility::Hidden;
        return;
    };

    // Hide cursor when not over canvas
    if !canvas_transform.is_over_canvas(cursor_screen_pos, camera, camera_transform_global) {
        *visibility = Visibility::Hidden;
        return;
    }

    // Convert screen position to world position for the brush sprite
    // The brush sprite lives in world space, same as the canvas
    let Ok(world_pos) = camera.viewport_to_world_2d(camera_transform_global, cursor_screen_pos) else {
        *visibility = Visibility::Hidden;
        return;
    };

    // Update brush sprite position in world space (keep Z for layering)
    transform.translation.x = world_pos.x;
    transform.translation.y = world_pos.y;

    // Brush size is in screen pixels - constant regardless of zoom
    // The sprite's custom_size controls its world size
    let brush_size = brush.size.max(8.0);
    sprite.custom_size = Some(Vec2::splat(brush_size));

    // Update texture based on brush tip shape
    if let Some(textures) = shape_textures {
        let new_texture = match brush.tip_shape {
            BrushTip::Round => textures.round.clone(),
            BrushTip::Square => textures.square.clone(),
            BrushTip::Triangle => textures.triangle.clone(),
        };
        sprite.image = new_texture;
    }

    // Set color based on tool type
    if current_tool == ToolType::Eraser {
        sprite.color = Color::srgba(1.0, 0.5, 0.5, 0.5);
    } else {
        sprite.color = Color::srgba(0.3, 0.6, 1.0, 0.5);
    }

    *visibility = Visibility::Visible;
}

/// System to update brush slider UI (fill bars and value text)
#[allow(clippy::type_complexity)]
pub fn update_brush_slider_ui(
    brush_query: Query<&Brush>,
    mut size_fill_query: Query<&mut Node, (With<BrushSizeSliderFill>, Without<BrushHardnessSliderFill>, Without<BrushOpacitySliderFill>, Without<BrushSigmaSliderFill>, Without<BrushBlendSliderFill>)>,
    mut size_text_query: Query<&mut Text, (With<BrushSizeSliderText>, Without<BrushHardnessSliderText>, Without<BrushOpacitySliderText>, Without<BrushSigmaSliderText>, Without<BrushBlendSliderText>)>,
    mut hardness_fill_query: Query<&mut Node, (With<BrushHardnessSliderFill>, Without<BrushSizeSliderFill>, Without<BrushOpacitySliderFill>, Without<BrushSigmaSliderFill>, Without<BrushBlendSliderFill>)>,
    mut hardness_text_query: Query<&mut Text, (With<BrushHardnessSliderText>, Without<BrushSizeSliderText>, Without<BrushOpacitySliderText>, Without<BrushSigmaSliderText>, Without<BrushBlendSliderText>)>,
    mut opacity_fill_query: Query<&mut Node, (With<BrushOpacitySliderFill>, Without<BrushSizeSliderFill>, Without<BrushHardnessSliderFill>, Without<BrushSigmaSliderFill>, Without<BrushBlendSliderFill>)>,
    mut opacity_text_query: Query<&mut Text, (With<BrushOpacitySliderText>, Without<BrushSizeSliderText>, Without<BrushHardnessSliderText>, Without<BrushSigmaSliderText>, Without<BrushBlendSliderText>)>,
    mut sigma_fill_query: Query<&mut Node, (With<BrushSigmaSliderFill>, Without<BrushSizeSliderFill>, Without<BrushHardnessSliderFill>, Without<BrushOpacitySliderFill>, Without<BrushBlendSliderFill>)>,
    mut sigma_text_query: Query<&mut Text, (With<BrushSigmaSliderText>, Without<BrushSizeSliderText>, Without<BrushHardnessSliderText>, Without<BrushOpacitySliderText>, Without<BrushBlendSliderText>)>,
    mut blend_fill_query: Query<&mut Node, (With<BrushBlendSliderFill>, Without<BrushSizeSliderFill>, Without<BrushHardnessSliderFill>, Without<BrushOpacitySliderFill>, Without<BrushSigmaSliderFill>)>,
    mut blend_text_query: Query<&mut Text, (With<BrushBlendSliderText>, Without<BrushSizeSliderText>, Without<BrushHardnessSliderText>, Without<BrushOpacitySliderText>, Without<BrushSigmaSliderText>)>,
) {
    let Ok(brush) = brush_query.single() else { return };

    // Update size slider (range: 1-200)
    let size_percent = (brush.size / 200.0 * 100.0).clamp(0.5, 100.0);
    if let Ok(mut node) = size_fill_query.single_mut() {
        node.width = Val::Percent(size_percent);
    }
    if let Ok(mut text) = size_text_query.single_mut() {
        text.0 = format!("{:.0}", brush.size);
    }

    // Update hardness slider (range: 0-1)
    let hardness_percent = brush.hardness * 100.0;
    if let Ok(mut node) = hardness_fill_query.single_mut() {
        node.width = Val::Percent(hardness_percent);
    }
    if let Ok(mut text) = hardness_text_query.single_mut() {
        text.0 = format!("{:.0}%", hardness_percent);
    }

    // Update opacity slider (range: 0-1)
    let opacity_percent = brush.opacity * 100.0;
    if let Ok(mut node) = opacity_fill_query.single_mut() {
        node.width = Val::Percent(opacity_percent);
    }
    if let Ok(mut text) = opacity_text_query.single_mut() {
        text.0 = format!("{:.0}%", opacity_percent);
    }

    // Update sigma slider (range: 0.1-1.0)
    let sigma_percent = ((brush.softness_sigma - 0.1) / 0.9 * 100.0).clamp(0.0, 100.0);
    if let Ok(mut node) = sigma_fill_query.single_mut() {
        node.width = Val::Percent(sigma_percent);
    }
    if let Ok(mut text) = sigma_text_query.single_mut() {
        text.0 = format!("{:.2}", brush.softness_sigma);
    }

    // Update blend slider (range: 0-1)
    let blend_percent = brush.softness_blend * 100.0;
    if let Ok(mut node) = blend_fill_query.single_mut() {
        node.width = Val::Percent(blend_percent);
    }
    if let Ok(mut text) = blend_text_query.single_mut() {
        text.0 = format!("{:.0}%", blend_percent);
    }
}

/// System to handle stroke mode button
#[allow(clippy::type_complexity)]
pub fn handle_stroke_mode_button(
    interaction_query: Query<
        &Interaction,
        (Changed<Interaction>, With<StrokeModeButton>, With<Button>),
    >,
    mut brush_query: Query<&mut Brush>,
    mut text_query: Query<&mut Text, With<StrokeModeButtonText>>,
) {
    for interaction in interaction_query.iter() {
        if let Interaction::Pressed = *interaction {
            if let Ok(mut brush) = brush_query.single_mut() {
                brush.stroke_mode = match brush.stroke_mode {
                    StrokeMode::Sampled => StrokeMode::Swept,
                    StrokeMode::Swept => StrokeMode::Sampled,
                };

                let mode_name = match brush.stroke_mode {
                    StrokeMode::Sampled => "Sampled",
                    StrokeMode::Swept => "Swept",
                };

                if let Ok(mut text) = text_query.single_mut() {
                    text.0 = mode_name.to_string();
                }
            }
        }
    }
}

/// System to handle wet-on-wet checkbox
#[allow(clippy::type_complexity)]
pub fn handle_wet_on_wet_checkbox(
    interaction_query: Query<
        &Interaction,
        (Changed<Interaction>, With<WetOnWetCheckbox>, With<Button>),
    >,
    mut brush_query: Query<&mut Brush>,
    mut checkmark_query: Query<&mut Text, With<WetOnWetCheckboxMark>>,
) {
    for interaction in interaction_query.iter() {
        if let Interaction::Pressed = *interaction {
            if let Ok(mut brush) = brush_query.single_mut() {
                brush.wet_on_wet = !brush.wet_on_wet;

                if let Ok(mut text) = checkmark_query.single_mut() {
                    text.0 = if brush.wet_on_wet { "X".to_string() } else { String::new() };
                }
            }
        }
    }
}
