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
/// This updates the Sprite texture when ImageBuffer changes
pub fn render_image_layers(
    _layer_stack: Res<LayerStack>,
    mut _batch_renderer: ResMut<SpriteBatchRenderer>,
    // Query for image buffers that changed
    image_query: Query<(Entity, &ImageLayerECS, &ImageBuffer), Changed<ImageBuffer>>,
    // Query for unchanged image buffers (for initial sync)
    image_query_all: Query<(Entity, &ImageLayerECS, &ImageBuffer)>,
    // Query for Canvas entity with Sprite
    canvas_query: Query<&Sprite, With<crate::Canvas>>,
    mut images: ResMut<Assets<Image>>,
    mut initialized: Local<bool>,
) {
    // Get the canvas sprite's texture handle
    let Ok(sprite) = canvas_query.single() else {
        return;
    };

    // Initial sync on first frame
    if !*initialized {
        if let Some((_entity, _layer, buffer)) = image_query_all.iter().find(|(_, l, _)| l.visible) {
            if let Some(image) = images.get_mut(&sprite.image) {
                let data: Vec<u8> = buffer.data.iter().cloned().collect();
                image.data = Some(data);
                println!("Initial canvas sync: {}x{}", buffer.width, buffer.height);
            }
        }
        *initialized = true;
        return;
    }

    // Handle updates - ImageBuffer changed, update the Canvas Sprite's texture
    if let Some((_entity, _layer, buffer)) = image_query.iter().find(|(_, l, _)| l.visible) {
        if let Some(image) = images.get_mut(&sprite.image) {
            let data: Vec<u8> = buffer.data.iter().cloned().collect();
            image.data = Some(data);
        }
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
