// Rendering systems for the Oxidized image editing framework

use bevy::prelude::*;
use crate::components::*;
use crate::LayerStack;
use imbl::Vector;

/// Resource for managing sprite batch rendering
#[derive(Resource)]
pub struct SpriteBatchRenderer {
    pub dirty_layers: Vector<Entity>,
    pub batch_size: usize,
}

impl Default for SpriteBatchRenderer {
    fn default() -> Self {
        Self {
            dirty_layers: Vector::new(),
            batch_size: 100,
        }
    }
}

/// System to render image layers to the world-space Canvas Sprite
/// Composites all visible layers from bottom to top using alpha blending
pub fn render_image_layers(
    layer_stack: Res<LayerStack>,
    mut _batch_renderer: ResMut<SpriteBatchRenderer>,
    _selected_layer: Res<crate::ui_components::SelectedLayer>,
    // Query for image buffers that changed
    changed_query: Query<Entity, Changed<ImageBuffer>>,
    // Query for all image buffers
    layer_query: Query<(&ImageLayerECS, &ImageBuffer)>,
    // Query for Canvas entity with Sprite
    canvas_query: Query<&Sprite, With<crate::Canvas>>,
    mut images: ResMut<Assets<Image>>,
    canvas_size: Res<crate::CanvasSize>,
    mut initialized: Local<bool>,
) {
    // Get the canvas sprite's texture handle
    let Ok(sprite) = canvas_query.single() else {
        return;
    };

    // Check if any layer changed
    let any_changed = !changed_query.is_empty();

    // Only re-composite if something changed or on first frame
    if !any_changed && *initialized {
        return;
    }
    *initialized = true;

    // Get canvas dimensions
    let width = canvas_size.width as usize;
    let height = canvas_size.height as usize;
    let pixel_count = width * height;

    // Start with white background
    let mut composited: Vec<u8> = vec![255u8; pixel_count * 4];

    // Iterate layers from bottom to top (reverse order since front is top)
    // layer_stack.layers has top layer first, so we iterate in reverse
    for layer_entity in layer_stack.layers.iter().rev() {
        let Ok((layer, buffer)) = layer_query.get(*layer_entity) else {
            continue;
        };

        // Skip invisible layers
        if !layer.visible {
            continue;
        }

        // Composite this layer onto the result using alpha blending
        let layer_opacity = layer.opacity;
        for i in 0..pixel_count {
            let idx = i * 4;
            if idx + 3 >= buffer.data.len() || idx + 3 >= composited.len() {
                continue;
            }

            // Source pixel (layer being composited)
            let src_r = buffer.data[idx] as f32 / 255.0;
            let src_g = buffer.data[idx + 1] as f32 / 255.0;
            let src_b = buffer.data[idx + 2] as f32 / 255.0;
            let src_a = (buffer.data[idx + 3] as f32 / 255.0) * layer_opacity;

            // Skip fully transparent pixels
            if src_a < 0.001 {
                continue;
            }

            // Destination pixel (current composited result)
            let dst_r = composited[idx] as f32 / 255.0;
            let dst_g = composited[idx + 1] as f32 / 255.0;
            let dst_b = composited[idx + 2] as f32 / 255.0;
            let dst_a = composited[idx + 3] as f32 / 255.0;

            // Porter-Duff "over" operator
            let out_a = src_a + dst_a * (1.0 - src_a);
            if out_a > 0.001 {
                let out_r = (src_r * src_a + dst_r * dst_a * (1.0 - src_a)) / out_a;
                let out_g = (src_g * src_a + dst_g * dst_a * (1.0 - src_a)) / out_a;
                let out_b = (src_b * src_a + dst_b * dst_a * (1.0 - src_a)) / out_a;

                composited[idx] = (out_r * 255.0).clamp(0.0, 255.0) as u8;
                composited[idx + 1] = (out_g * 255.0).clamp(0.0, 255.0) as u8;
                composited[idx + 2] = (out_b * 255.0).clamp(0.0, 255.0) as u8;
                composited[idx + 3] = (out_a * 255.0).clamp(0.0, 255.0) as u8;
            }
        }
    }

    // Update the canvas texture with the composited result
    if let Some(image) = images.get_mut(&sprite.image) {
        image.data = Some(composited);
    }
}

/// System to mark layers as dirty when they change
pub fn mark_dirty_layers(
    mut batch_renderer: ResMut<SpriteBatchRenderer>,
    image_layer_query: Query<(Entity, &ImageLayerECS), Changed<ImageLayerECS>>,
    image_buffer_query: Query<(Entity, &ImageBuffer), Changed<ImageBuffer>>,
) {
    // Mark changed layers as dirty
    for (layer_entity, _) in image_layer_query.iter() {
        batch_renderer.dirty_layers.push_back(layer_entity);
    }
    
    for (buffer_entity, _) in image_buffer_query.iter() {
        batch_renderer.dirty_layers.push_back(buffer_entity);
    }
}

/// System to render grid overlay
pub fn render_grid_overlay(
    mut commands: Commands,
    grid_and_guides: Res<crate::ui_components::GridAndGuides>,
    window_query: Query<&Window>,
    mut grid_entities: Local<Vec<Entity>>,
) {
    let Ok(window) = window_query.single() else { return; };

    // Despawn existing grid lines if grid is disabled or needs update
    if !grid_and_guides.grid_enabled {
        for entity in grid_entities.drain(..) {
            commands.entity(entity).despawn();
        }
        return;
    }

    // If grid is enabled, spawn grid lines as UI elements
    if grid_entities.is_empty() {
        let grid_size = grid_and_guides.grid_size;
        let window_width = window.width();
        let window_height = window.height();

        // Create a root node for the grid overlay
        let grid_root = commands.spawn(Node {
            width: Val::Percent(100.0),
            height: Val::Percent(100.0),
            position_type: PositionType::Absolute,
            ..default()
        }).id();

        // Vertical lines
        let num_vertical = (window_width / grid_size) as i32 + 1;
        for i in 0..=num_vertical {
            let x = i as f32 * grid_size;
            commands.entity(grid_root).with_children(|parent| {
                parent.spawn(Node {
                    width: Val::Px(1.0),
                    height: Val::Percent(100.0),
                    position_type: PositionType::Absolute,
                    left: Val::Px(x),
                    top: Val::Px(0.0),
                    ..default()
                })
                .insert(BackgroundColor(Color::srgba(
                    grid_and_guides.grid_color[0] as f32 / 255.0,
                    grid_and_guides.grid_color[1] as f32 / 255.0,
                    grid_and_guides.grid_color[2] as f32 / 255.0,
                    grid_and_guides.grid_color[3] as f32 / 255.0,
                )));
            });
        }

        // Horizontal lines
        let num_horizontal = (window_height / grid_size) as i32 + 1;
        for i in 0..=num_horizontal {
            let y = i as f32 * grid_size;
            commands.entity(grid_root).with_children(|parent| {
                parent.spawn(Node {
                    width: Val::Percent(100.0),
                    height: Val::Px(1.0),
                    position_type: PositionType::Absolute,
                    left: Val::Px(0.0),
                    top: Val::Px(y),
                    ..default()
                })
                .insert(BackgroundColor(Color::srgba(
                    grid_and_guides.grid_color[0] as f32 / 255.0,
                    grid_and_guides.grid_color[1] as f32 / 255.0,
                    grid_and_guides.grid_color[2] as f32 / 255.0,
                    grid_and_guides.grid_color[3] as f32 / 255.0,
                )));
            });
        }

        grid_entities.push(grid_root);
    }
}
