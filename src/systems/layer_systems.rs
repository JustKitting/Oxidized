// Layer management systems

use bevy::prelude::*;
use bevy::asset::RenderAssetUsages;
use crate::components::*;
use crate::ui_components;
use crate::LayerStack;

/// System to handle add layer button
#[allow(clippy::type_complexity)]
pub fn handle_add_layer_button(
    interaction_query: Query<
        &Interaction,
        (Changed<Interaction>, With<AddLayerButton>, With<Button>),
    >,
    mut commands: Commands,
    layer_query: Query<&ImageLayerECS>,
    mut layer_stack: ResMut<LayerStack>,
    mut selected_layer: ResMut<ui_components::SelectedLayer>,
    canvas_size: Res<CanvasSize>,
) {
    for interaction in interaction_query.iter() {
        if *interaction == Interaction::Pressed {
            let layer_count = layer_query.iter().count();
            let new_layer = commands.spawn((
                ImageLayerECS {
                    name: format!("Layer {}", layer_count + 1),
                    ..default()
                },
                ImageBuffer::new_transparent(canvas_size.width, canvas_size.height),
                Transform::default(),
                GlobalTransform::default(),
            )).id();

            layer_stack.layers.push_front(new_layer);
            selected_layer.entity = Some(new_layer);
            println!("Added new layer: {}", layer_count + 1);
        }
    }
}

/// System to handle delete layer button
#[allow(clippy::type_complexity)]
pub fn handle_delete_layer_button(
    interaction_query: Query<
        (&Interaction, &DeleteLayerButton),
        (Changed<Interaction>, With<Button>),
    >,
    mut commands: Commands,
    layer_query: Query<&ImageLayerECS>,
) {
    for (interaction, delete_button) in interaction_query.iter() {
        if let Interaction::Pressed = *interaction {
            if let Ok(layer) = layer_query.get(delete_button.layer_entity) {
                println!("Deleting layer: {}", layer.name);
                commands.entity(delete_button.layer_entity).despawn();
            }
        }
    }
}

/// System to handle move layer up button
#[allow(clippy::type_complexity)]
pub fn handle_move_layer_up_button(
    interaction_query: Query<
        (&Interaction, &MoveLayerUpButton),
        (Changed<Interaction>, With<Button>),
    >,
    layer_stack: Option<ResMut<LayerStack>>,
) {
    let Some(mut layer_stack) = layer_stack else { return; };
    for (interaction, move_button) in interaction_query.iter() {
        if let Interaction::Pressed = *interaction {
            if let Some(index) = layer_stack.layers.iter().position(|&entity| entity == move_button.layer_entity) {
                if index > 0 {
                    layer_stack.layers.swap(index, index - 1);
                    println!("Moved layer up");
                }
            }
        }
    }
}

/// System to handle move layer down button
#[allow(clippy::type_complexity)]
pub fn handle_move_layer_down_button(
    interaction_query: Query<
        (&Interaction, &MoveLayerDownButton),
        (Changed<Interaction>, With<Button>),
    >,
    layer_stack: Option<ResMut<LayerStack>>,
) {
    let Some(mut layer_stack) = layer_stack else { return; };
    for (interaction, move_button) in interaction_query.iter() {
        if let Interaction::Pressed = *interaction {
            if let Some(index) = layer_stack.layers.iter().position(|&entity| entity == move_button.layer_entity) {
                if index < layer_stack.layers.len() - 1 {
                    layer_stack.layers.swap(index, index + 1);
                    println!("Moved layer down");
                }
            }
        }
    }
}

/// System to handle layer visibility toggle
#[allow(clippy::type_complexity)]
pub fn handle_layer_visibility_toggle(
    mut interaction_query: Query<
        (&Interaction, &LayerVisibilityButton, &mut BackgroundColor),
        (Changed<Interaction>, With<Button>),
    >,
    mut layer_query: Query<&mut ImageLayerECS>,
) {
    for (interaction, visibility_button, mut background_color) in interaction_query.iter_mut() {
        if let Interaction::Pressed = *interaction {
            if let Ok(mut layer) = layer_query.get_mut(visibility_button.layer_entity) {
                layer.visible = !layer.visible;
                *background_color = BackgroundColor(if layer.visible {
                    Color::srgb(0.5, 0.5, 0.5)
                } else {
                    Color::srgb(0.2, 0.2, 0.2)
                });
            }
        }
    }
}

/// System to handle layer opacity slider
#[allow(clippy::type_complexity)]
pub fn handle_layer_opacity_slider(
    mut interaction_query: Query<
        (&Interaction, &mut LayerOpacitySlider, &Node, &GlobalTransform, &mut BackgroundColor),
        With<Button>,
    >,
    mut layer_query: Query<&mut ImageLayerECS>,
    mouse_input: Res<ButtonInput<MouseButton>>,
    windows: Query<&Window>,
) {
    let Ok(window) = windows.single() else { return; };
    let mouse_pos = window.cursor_position().unwrap_or(Vec2::ZERO);

    for (interaction, mut opacity_slider, node, transform, mut background_color) in interaction_query.iter_mut() {
        match *interaction {
            Interaction::Pressed => {
                if !opacity_slider.is_dragging {
                    opacity_slider.is_dragging = true;
                    opacity_slider.drag_start_x = mouse_pos.x;
                    *background_color = BackgroundColor(Color::srgb(0.5, 0.5, 0.5));
                }
            }
            Interaction::Hovered => {
                if !opacity_slider.is_dragging {
                    *background_color = BackgroundColor(Color::srgb(0.4, 0.4, 0.4));
                }
            }
            Interaction::None => {
                if !opacity_slider.is_dragging {
                    *background_color = BackgroundColor(Color::srgb(0.3, 0.3, 0.3));
                }
            }
        }

        if opacity_slider.is_dragging {
            if mouse_input.pressed(MouseButton::Left) {
                let slider_width = match node.width {
                    Val::Px(width) => width,
                    _ => 50.0,
                };
                let slider_left = transform.translation().x - slider_width / 2.0;
                let relative_x = mouse_pos.x - slider_left;
                let normalized_value = (relative_x / slider_width).clamp(0.0, 1.0);

                opacity_slider.current_value = normalized_value;

                if let Ok(mut layer) = layer_query.get_mut(opacity_slider.layer_entity) {
                    layer.opacity = normalized_value;
                }

                let intensity = normalized_value;
                *background_color = BackgroundColor(Color::srgb(
                    0.5 + intensity * 0.3,
                    0.5 + intensity * 0.3,
                    0.5 + intensity * 0.3
                ));
            } else {
                opacity_slider.is_dragging = false;
                *background_color = BackgroundColor(Color::srgb(0.3, 0.3, 0.3));
                println!("Set layer opacity to: {:.2}", opacity_slider.current_value);
            }
        }
    }
}

/// System to handle layer blend mode dropdown
#[allow(clippy::type_complexity)]
pub fn handle_layer_blend_mode_dropdown(
    mut interaction_query: Query<
        (&Interaction, &mut LayerBlendModeDropdown, &Children),
        (Changed<Interaction>, With<Button>),
    >,
    mut layer_query: Query<&mut ImageLayerECS>,
    mut text_query: Query<&mut Text>,
) {
    for (interaction, dropdown, children) in interaction_query.iter_mut() {
        if let Interaction::Pressed = *interaction {
            if let Ok(mut layer) = layer_query.get_mut(dropdown.layer_entity) {
                layer.blend_mode = match layer.blend_mode {
                    BlendMode::Normal => BlendMode::Multiply,
                    BlendMode::Multiply => BlendMode::Screen,
                    BlendMode::Screen => BlendMode::Overlay,
                    BlendMode::Overlay => BlendMode::Normal,
                };

                for child in children.iter() {
                    if let Ok(mut text) = text_query.get_mut(child) {
                        text.0 = format!("{:?}", layer.blend_mode);
                    }
                }
                println!("Set layer blend mode to: {:?}", layer.blend_mode);
            }
        }
    }
}

/// System to handle merge button clicks
#[allow(clippy::type_complexity)]
pub fn handle_merge_button(
    interaction_query: Query<
        &Interaction,
        (Changed<Interaction>, With<MergeButton>, With<Button>),
    >,
    mut commands: Commands,
    selected_layer: Res<ui_components::SelectedLayer>,
    layer_stack: Option<ResMut<LayerStack>>,
    layer_query: Query<&ImageLayerECS>,
    buffer_query: Query<&ImageBuffer>,
) {
    let Some(mut layer_stack) = layer_stack else { return; };
    for interaction in interaction_query.iter() {
        if *interaction == Interaction::Pressed {
            if let Some(selected_entity) = selected_layer.entity {
                if let Some(index) = layer_stack.layers.iter().position(|&entity| entity == selected_entity) {
                    // Layer below is at index + 1 (since top layer is at index 0)
                    if index < layer_stack.layers.len() - 1 {
                        let below_entity = layer_stack.layers[index + 1];

                        if let (Ok(selected_layer_data), Ok(selected_buffer)) =
                            (layer_query.get(selected_entity), buffer_query.get(selected_entity)) {
                            if let (Ok(_below_layer_data), Ok(below_buffer)) =
                                (layer_query.get(below_entity), buffer_query.get(below_entity)) {

                                // Merge selected layer (top) onto below layer (bottom)
                                let merged_buffer = blend_buffers(
                                    below_buffer,
                                    selected_buffer,
                                    selected_layer_data.opacity,
                                );

                                commands.entity(below_entity).insert(ImageBuffer {
                                    width: merged_buffer.width,
                                    height: merged_buffer.height,
                                    channels: 4,
                                    data: merged_buffer.data,
                                });

                                commands.entity(selected_entity).despawn();
                                layer_stack.layers.remove(index);

                                println!("Merged layer '{}' into layer below", selected_layer_data.name);
                            }
                        }
                    } else {
                        println!("Cannot merge: selected layer is already at the bottom");
                    }
                }
            } else {
                println!("No layer selected for merging");
            }
        }
    }
}

/// System to handle duplicate button clicks
#[allow(clippy::type_complexity)]
pub fn handle_duplicate_button(
    interaction_query: Query<
        &Interaction,
        (Changed<Interaction>, With<DuplicateButton>, With<Button>),
    >,
    mut commands: Commands,
    selected_layer: Res<ui_components::SelectedLayer>,
    layer_stack: Option<ResMut<LayerStack>>,
    layer_query: Query<&ImageLayerECS>,
    buffer_query: Query<&ImageBuffer>,
) {
    let Some(mut layer_stack) = layer_stack else { return; };
    for interaction in interaction_query.iter() {
        if *interaction == Interaction::Pressed {
            if let Some(selected_entity) = selected_layer.entity {
                if let (Ok(layer), Ok(buffer)) = (layer_query.get(selected_entity), buffer_query.get(selected_entity)) {
                    let new_layer = ImageLayerECS {
                        name: format!("{} Copy", layer.name),
                        opacity: layer.opacity,
                        blend_mode: layer.blend_mode,
                        visible: layer.visible,
                        parent: layer.parent,
                        mask: layer.mask,
                    };
                    let new_buffer = ImageBuffer {
                        width: buffer.width,
                        height: buffer.height,
                        channels: buffer.channels,
                        data: buffer.data.clone(),
                    };

                    let new_entity = commands.spawn((new_layer, new_buffer)).id();

                    if let Some(index) = layer_stack.layers.iter().position(|&entity| entity == selected_entity) {
                        layer_stack.layers.insert(index + 1, new_entity);
                    } else {
                        layer_stack.layers.push_back(new_entity);
                    }

                    println!("Duplicated layer: {}", layer.name);
                }
            } else {
                println!("No layer selected for duplication");
            }
        }
    }
}

/// System to update layer list UI
pub fn update_layer_list(
    mut commands: Commands,
    layer_query: Query<(&ImageLayerECS, &ImageBuffer)>,
    container_query: Query<Entity, With<LayerListContainer>>,
    layer_ui_query: Query<(Entity, &LayerUIItem)>,
    mut images: ResMut<Assets<Image>>,
    selected_layer: Res<ui_components::SelectedLayer>,
    layer_stack: Res<LayerStack>,
) {
    if let Ok(container_entity) = container_query.single() {
        // Remove existing layer UI items
        for (entity, _) in layer_ui_query.iter() {
            commands.entity(entity).despawn();
        }

        // Create new layer UI items in layer stack order (top layers first)
        for layer_entity in layer_stack.layers.iter() {
            let Ok((layer, buffer)) = layer_query.get(*layer_entity) else { continue };
            // Determine if this layer is selected
            let is_selected = selected_layer.entity == Some(*layer_entity);
            let bg_color = if is_selected {
                Color::srgb(0.35, 0.45, 0.55)  // Highlighted blue-gray for selected
            } else {
                Color::srgb(0.25, 0.25, 0.25)  // Default dark gray
            };

            commands.entity(container_entity).with_children(|parent| {
                parent.spawn((
                    Button,  // Make it clickable
                    Node {
                        width: Val::Percent(100.0),
                        height: Val::Px(40.0),
                        margin: UiRect::bottom(Val::Px(5.0)),
                        flex_direction: FlexDirection::Row,
                        align_items: AlignItems::Center,
                        padding: UiRect::horizontal(Val::Px(10.0)),
                        ..default()
                    },
                    BackgroundColor(bg_color),
                    LayerUIItem { layer_entity: *layer_entity },
                ))
                .with_children(|parent| {
                    // Thumbnail
                    let thumbnail_size = 32;
                    let thumbnail_image = generate_layer_thumbnail(buffer, thumbnail_size, thumbnail_size);
                    let texture_handle = images.add(thumbnail_image);

                    parent.spawn((
                        ImageNode::new(texture_handle.clone()),
                        Node {
                            width: Val::Px(thumbnail_size as f32),
                            height: Val::Px(thumbnail_size as f32),
                            margin: UiRect::right(Val::Px(10.0)),
                            ..default()
                        },
                        LayerThumbnail {
                            layer_entity: *layer_entity,
                            texture_handle,
                        }
                    ));

                    // Visibility toggle
                    parent.spawn((
                        Button,
                        Node {
                            width: Val::Px(20.0),
                            height: Val::Px(20.0),
                            margin: UiRect::right(Val::Px(5.0)),
                            justify_content: JustifyContent::Center,
                            align_items: AlignItems::Center,
                            ..default()
                        },
                        BackgroundColor(if layer.visible { Color::srgb(0.5, 0.5, 0.5) } else { Color::srgb(0.2, 0.2, 0.2) }),
                        LayerVisibilityButton { layer_entity: *layer_entity }
                    )).with_children(|parent| {
                        parent.spawn((
                            Text::new(if layer.visible { "V" } else { "-" }),
                            TextFont { font_size: 12.0, ..default() },
                            TextColor(Color::WHITE),
                        ));
                    });

                    // Layer name
                    parent.spawn((
                        Text::new(&layer.name),
                        TextFont { font_size: 14.0, ..default() },
                        TextColor(Color::WHITE),
                    ));

                    // Layer controls
                    parent.spawn(Node {
                        width: Val::Auto,
                        height: Val::Px(20.0),
                        margin: UiRect::left(Val::Px(5.0)),
                        flex_direction: FlexDirection::Row,
                        ..default()
                    })
                    .with_children(|parent| {
                        // Move up button
                        parent.spawn((
                            Button,
                            MoveLayerUpButton { layer_entity: *layer_entity },
                            Node {
                                width: Val::Px(20.0),
                                height: Val::Px(20.0),
                                margin: UiRect::right(Val::Px(2.0)),
                                justify_content: JustifyContent::Center,
                                align_items: AlignItems::Center,
                                ..default()
                            },
                            BackgroundColor(Color::srgb(0.4, 0.4, 0.3)),
                        ))
                        .with_children(|parent| {
                            // Up arrow using stacked rectangles
                            parent.spawn(Node {
                                width: Val::Px(10.0),
                                height: Val::Px(10.0),
                                flex_direction: FlexDirection::Column,
                                align_items: AlignItems::Center,
                                ..default()
                            })
                            .with_children(|arrow| {
                                // Top row (1px)
                                arrow.spawn((
                                    Node { width: Val::Px(2.0), height: Val::Px(2.0), ..default() },
                                    BackgroundColor(Color::WHITE),
                                ));
                                // Second row (3px)
                                arrow.spawn((
                                    Node { width: Val::Px(4.0), height: Val::Px(2.0), ..default() },
                                    BackgroundColor(Color::WHITE),
                                ));
                                // Third row (5px)
                                arrow.spawn((
                                    Node { width: Val::Px(6.0), height: Val::Px(2.0), ..default() },
                                    BackgroundColor(Color::WHITE),
                                ));
                                // Stem
                                arrow.spawn((
                                    Node { width: Val::Px(2.0), height: Val::Px(4.0), ..default() },
                                    BackgroundColor(Color::WHITE),
                                ));
                            });
                        });

                        // Move down button
                        parent.spawn((
                            Button,
                            MoveLayerDownButton { layer_entity: *layer_entity },
                            Node {
                                width: Val::Px(20.0),
                                height: Val::Px(20.0),
                                margin: UiRect::right(Val::Px(2.0)),
                                justify_content: JustifyContent::Center,
                                align_items: AlignItems::Center,
                                ..default()
                            },
                            BackgroundColor(Color::srgb(0.4, 0.4, 0.3)),
                        ))
                        .with_children(|parent| {
                            // Down arrow using stacked rectangles
                            parent.spawn(Node {
                                width: Val::Px(10.0),
                                height: Val::Px(10.0),
                                flex_direction: FlexDirection::Column,
                                align_items: AlignItems::Center,
                                ..default()
                            })
                            .with_children(|arrow| {
                                // Stem first (top)
                                arrow.spawn((
                                    Node { width: Val::Px(2.0), height: Val::Px(4.0), ..default() },
                                    BackgroundColor(Color::WHITE),
                                ));
                                // Wide row
                                arrow.spawn((
                                    Node { width: Val::Px(6.0), height: Val::Px(2.0), ..default() },
                                    BackgroundColor(Color::WHITE),
                                ));
                                // Medium row
                                arrow.spawn((
                                    Node { width: Val::Px(4.0), height: Val::Px(2.0), ..default() },
                                    BackgroundColor(Color::WHITE),
                                ));
                                // Bottom point
                                arrow.spawn((
                                    Node { width: Val::Px(2.0), height: Val::Px(2.0), ..default() },
                                    BackgroundColor(Color::WHITE),
                                ));
                            });
                        });

                        // Delete button
                        parent.spawn((
                            Button,
                            DeleteLayerButton { layer_entity: *layer_entity },
                            Node {
                                width: Val::Px(20.0),
                                height: Val::Px(20.0),
                                justify_content: JustifyContent::Center,
                                align_items: AlignItems::Center,
                                ..default()
                            },
                            BackgroundColor(Color::srgb(0.5, 0.3, 0.3)),
                        ))
                        .with_children(|parent| {
                            // X shape using positioned rectangles
                            parent.spawn(Node {
                                width: Val::Px(10.0),
                                height: Val::Px(10.0),
                                position_type: PositionType::Relative,
                                ..default()
                            })
                            .with_children(|x_parent| {
                                // Build X with 5 small squares on each diagonal
                                let positions = [
                                    (0.0, 0.0), (2.0, 2.0), (4.0, 4.0), (6.0, 6.0), (8.0, 8.0), // top-left to bottom-right
                                    (8.0, 0.0), (6.0, 2.0), (2.0, 6.0), (0.0, 8.0), // top-right to bottom-left (skip center)
                                ];
                                for (x, y) in positions {
                                    x_parent.spawn((
                                        Node {
                                            position_type: PositionType::Absolute,
                                            left: Val::Px(x),
                                            top: Val::Px(y),
                                            width: Val::Px(2.0),
                                            height: Val::Px(2.0),
                                            ..default()
                                        },
                                        BackgroundColor(Color::WHITE),
                                    ));
                                }
                            });
                        });
                    });
                });
            });
        }
    }
}

/// Blend top layer onto base layer using Porter-Duff "over" operator
pub fn blend_buffers(base: &ImageBuffer, top: &ImageBuffer, opacity: f32) -> ImageBuffer {
    let mut result = base.clone();
    let len = base.data.len().min(top.data.len());
    let mut data: Vec<u8> = result.data.iter().cloned().collect();

    for i in (0..len).step_by(4) {
        // Source (top layer)
        let src_r = top.data[i] as f32 / 255.0;
        let src_g = top.data[i + 1] as f32 / 255.0;
        let src_b = top.data[i + 2] as f32 / 255.0;
        let src_a = (top.data[i + 3] as f32 / 255.0) * opacity;

        // Skip fully transparent top pixels
        if src_a < 0.001 {
            continue;
        }

        // Destination (base layer)
        let dst_r = data[i] as f32 / 255.0;
        let dst_g = data[i + 1] as f32 / 255.0;
        let dst_b = data[i + 2] as f32 / 255.0;
        let dst_a = data[i + 3] as f32 / 255.0;

        // Porter-Duff "over" operator
        let out_a = src_a + dst_a * (1.0 - src_a);
        if out_a > 0.001 {
            let out_r = (src_r * src_a + dst_r * dst_a * (1.0 - src_a)) / out_a;
            let out_g = (src_g * src_a + dst_g * dst_a * (1.0 - src_a)) / out_a;
            let out_b = (src_b * src_a + dst_b * dst_a * (1.0 - src_a)) / out_a;

            data[i] = (out_r * 255.0).clamp(0.0, 255.0) as u8;
            data[i + 1] = (out_g * 255.0).clamp(0.0, 255.0) as u8;
            data[i + 2] = (out_b * 255.0).clamp(0.0, 255.0) as u8;
            data[i + 3] = (out_a * 255.0).clamp(0.0, 255.0) as u8;
        }
    }
    result.data = imbl::Vector::from(data);
    result
}

/// Generate a thumbnail image for a layer
fn generate_layer_thumbnail(buffer: &ImageBuffer, width: u32, height: u32) -> Image {
    let mut thumbnail_data = Vec::with_capacity((width * height * 4) as usize);

    let scale_x = buffer.width as f32 / width as f32;
    let scale_y = buffer.height as f32 / height as f32;

    for y in 0..height {
        for x in 0..width {
            let src_x = (x as f32 * scale_x) as u32;
            let src_y = (y as f32 * scale_y) as u32;

            let pixel_index = ((src_y * buffer.width + src_x) * 4) as usize;
            if pixel_index + 3 < buffer.data.len() {
                let r = buffer.data[pixel_index];
                let g = buffer.data[pixel_index + 1];
                let b = buffer.data[pixel_index + 2];
                let a = buffer.data[pixel_index + 3];
                thumbnail_data.extend_from_slice(&[r, g, b, a]);
            } else {
                thumbnail_data.extend_from_slice(&[0, 0, 0, 0]);
            }
        }
    }

    Image::new(
        bevy::render::render_resource::Extent3d {
            width,
            height,
            depth_or_array_layers: 1,
        },
        bevy::render::render_resource::TextureDimension::D2,
        thumbnail_data,
        bevy::render::render_resource::TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::all(),
    )
}

/// System to handle hover effects for layer panel buttons (Merge, Duplicate, Add)
#[allow(clippy::type_complexity)]
pub fn handle_layer_panel_button_hover(
    mut button_query: Query<
        (&Interaction, &mut BackgroundColor),
        (
            Changed<Interaction>,
            Or<(With<MergeButton>, With<DuplicateButton>, With<AddLayerButton>)>,
            With<Button>,
        ),
    >,
    mut layer_query: Query<
        (&Interaction, &LayerUIItem, &mut BackgroundColor),
        (Changed<Interaction>, With<Button>, Without<MergeButton>, Without<DuplicateButton>, Without<AddLayerButton>),
    >,
    selected_layer: Res<ui_components::SelectedLayer>,
) {
    // Handle simple buttons
    for (interaction, mut bg) in button_query.iter_mut() {
        *bg = match *interaction {
            Interaction::Pressed => BackgroundColor(Color::srgb(0.15, 0.15, 0.15)),
            Interaction::Hovered => BackgroundColor(Color::srgb(0.22, 0.22, 0.22)),
            Interaction::None => BackgroundColor(Color::srgb(0.3, 0.3, 0.3)),
        };
    }

    // Handle layer items with selection awareness
    for (interaction, layer_item, mut bg) in layer_query.iter_mut() {
        let is_selected = selected_layer.entity == Some(layer_item.layer_entity);
        *bg = match (*interaction, is_selected) {
            (Interaction::Pressed, _) => BackgroundColor(Color::srgb(0.35, 0.45, 0.55)),
            (Interaction::Hovered, true) => BackgroundColor(Color::srgb(0.40, 0.50, 0.60)),
            (Interaction::Hovered, false) => BackgroundColor(Color::srgb(0.30, 0.30, 0.30)),
            (Interaction::None, true) => BackgroundColor(Color::srgb(0.35, 0.45, 0.55)),
            (Interaction::None, false) => BackgroundColor(Color::srgb(0.25, 0.25, 0.25)),
        };
    }
}
