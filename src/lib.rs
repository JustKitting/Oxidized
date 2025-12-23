//! Oxidized Image Editing Framework
//!
//! A hybrid functional/ECS image editing framework leveraging Bevy for rendering
//! and Burn for machine learning.

use bevy::prelude::*;
use bevy::ecs::message::{MessageReader, MessageWriter};
use bevy::picking::prelude::Pickable;
use serde::{Deserialize, Serialize};
use imbl::Vector;
use rfd::FileDialog;

pub mod menu;
pub mod file_selector;

/// File format for save/load functionality
#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SavedProject {
    pub version: String,
    pub canvas: SavedCanvasData,
    pub layers: Vec<SavedLayerData>,
    pub brush: SavedBrushData,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SavedCanvasData {
    pub width: u32,
    pub height: u32,
    pub zoom: f32,
    pub rotation: f32,
    pub offset: Vec2,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SavedLayerData {
    pub name: String,
    pub opacity: f32,
    pub blend_mode: String,
    pub visible: bool,
    pub image_data: Vec<u8>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SavedBrushData {
    pub size: f32,
    pub hardness: f32,
    pub opacity: f32,
    pub spacing: f32,
    pub color: [u8; 4],
}

impl Default for SavedBrushData {
    fn default() -> Self {
        SavedBrushData {
            size: 10.0,
            hardness: 0.8,
            opacity: 1.0,
            spacing: 0.1,
            color: [0, 0, 0, 255],
        }
    }
}

// Core modules
pub mod systems;
pub mod components;
pub mod rendering;
pub mod file_operations;
pub mod ui_components;

/// Resource for managing layer stack
#[derive(Resource, Default)]
pub struct LayerStack {
    pub layers: Vector<Entity>,
}

// Re-export Canvas and CanvasSize from components for backwards compatibility
pub use components::{Canvas, CanvasBackground, CanvasSize, ImageState, SelectionState};

/// System for initializing the image editor
pub fn setup_image_editor(
    mut commands: Commands,
    mut images: ResMut<Assets<Image>>,
    mut toast_queue: ResMut<ui_components::ToastQueue>,
    canvas_size: Res<CanvasSize>,
) {
    // Show welcome toast
    toast_queue.info("Oxidized loaded successfully");
    // Create a large gray background sprite (renders behind canvas at z=-1)
    // This ensures we always have a gray backdrop when canvas is zoomed out
    let bg_size = 8000u32; // Large enough to cover any zoom level
    let gray_value = 128u8; // 50% gray
    let gray_data: Vec<u8> = (0..(bg_size * bg_size))
        .flat_map(|_| [gray_value, gray_value, gray_value, 255u8])
        .collect();

    let bg_image = Image::new(
        bevy::render::render_resource::Extent3d {
            width: bg_size,
            height: bg_size,
            depth_or_array_layers: 1,
        },
        bevy::render::render_resource::TextureDimension::D2,
        gray_data,
        bevy::render::render_resource::TextureFormat::Rgba8UnormSrgb,
        bevy::asset::RenderAssetUsages::all(),
    );
    let bg_handle = images.add(bg_image);

    commands.spawn((
        CanvasBackground,
        Sprite {
            image: bg_handle,
            ..default()
        },
        Transform::from_xyz(0.0, 0.0, -1.0), // Behind canvas
        GlobalTransform::default(),
    ));

    // Create initial white canvas texture using global CanvasSize
    let canvas_width = canvas_size.width;
    let canvas_height = canvas_size.height;
    let white_data = vec![255u8; (canvas_width * canvas_height * 4) as usize];

    let canvas_image = Image::new(
        bevy::render::render_resource::Extent3d {
            width: canvas_width,
            height: canvas_height,
            depth_or_array_layers: 1,
        },
        bevy::render::render_resource::TextureDimension::D2,
        white_data,
        bevy::render::render_resource::TextureFormat::Rgba8UnormSrgb,
        bevy::asset::RenderAssetUsages::all(),
    );
    let texture_handle = images.add(canvas_image);

    // Create canvas entity as a WORLD-SPACE SPRITE for collision detection
    // Renders on default layer 0, visible through transparent UI canvas area
    // Pickable allows the sprite to receive pointer events for painting
    // Observers handle Down/Drag/Up for painting
    let _canvas_entity = commands
        .spawn((
            Canvas::default(),
            Sprite {
                image: texture_handle,
                ..default()
            },
            Transform::from_xyz(0.0, 0.0, 0.0),
            GlobalTransform::default(),
            Pickable::default(),
        ))
        .id();
    
    // Create initial layer with image buffer (both on same entity for painting system)
    let initial_layer = commands.spawn((
        components::ImageBuffer::new(canvas_width, canvas_height),
        components::ImageLayerECS::default(),
    )).id();

    // Initialize layer stack with initial layer
    commands.insert_resource(LayerStack { layers: vec![initial_layer].into() });

    // Initialize selected layer to the first layer
    commands.insert_resource(ui_components::SelectedLayer { entity: Some(initial_layer) });

    // Initialize image state
    commands.insert_resource(ImageState::default());


    // Initialize selection state
    commands.insert_resource(SelectionState::default());

    // Initialize current file path tracking
    commands.insert_resource(crate::file_operations::CurrentFilePath::new());
    
    // Initialize default brush
    commands.spawn(components::Brush {
        size: 30.0,
        hardness: 0.8,
        opacity: 1.0,
        spacing: 0.1,
        dynamics: components::BrushDynamics {
            pressure_sensitivity: 0.7,
            velocity_sensitivity: 0.5,
            tilt_sensitivity: 0.3,
        },
        color: [0, 0, 0, 255], // Default black color
        tip_shape: components::BrushTip::Round,
        stroke_mode: components::StrokeMode::Sampled,
        wet_on_wet: false,
        softness_sigma: 0.35,  // Gaussian width for soft brushes
        softness_blend: 0.5,   // Blend factor for softness falloff
    });
    
    // Set initial tool
    commands.spawn(crate::components::ActiveTool {
        tool_type: crate::components::ToolType::Brush,
    });
}

/// Main plugin for the Oxidized image editing framework
pub struct OxidizedPlugin;

impl Plugin for OxidizedPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(bevy::ui_widgets::UiWidgetsPlugins)
              .add_plugins(menu::MenuPlugin)
              .add_plugins(file_selector::FileSelectorPlugin)
              .add_message::<menu::MenuActionEvent>()
              // Toast notification system
              .add_message::<ui_components::ToastEvent>()
              .init_resource::<ui_components::ToastQueue>()
              .add_systems(Startup, crate::systems::spawn_toast_container)
              .add_systems(Update, (
                  crate::systems::receive_toast_events,
                  crate::systems::spawn_toasts,
                  crate::systems::update_toasts,
              ).chain())
              .add_systems(Update, crate::systems::handle_menu_actions)
              .add_systems(Update, handle_file_selector_hotkey)
              .add_systems(Update, handle_file_selected)
              .init_resource::<CanvasSize>()
              .add_systems(Startup, setup_image_editor)
              .add_systems(Update, crate::systems::handle_undo_button)
              .add_systems(Update, crate::systems::handle_redo_button)
              .add_systems(Update, crate::systems::handle_image_undo_redo)
              .add_systems(Update, crate::systems::handle_zoom_in_button)
              .add_systems(Update, crate::systems::handle_zoom_out_button)
              .add_systems(Update, crate::systems::handle_reflect_horizontal_button)
              .add_systems(Update, crate::systems::handle_reflect_vertical_button)
              .add_systems(Update, crate::systems::handle_save_button)
              .add_systems(Update, crate::systems::handle_export_button)
              .add_systems(Update, crate::systems::handle_load_button)
              .add_systems(Update, crate::systems::handle_open_image_button)
             .add_systems(Update, crate::systems::handle_duplicate_button)
             .add_systems(Update, crate::systems::handle_add_layer_button)
             .add_systems(Update, crate::systems::update_layer_list)
            .add_systems(Update, crate::systems::handle_delete_layer_button)
            .add_systems(Update, crate::systems::handle_move_layer_up_button)
            .add_systems(Update, crate::systems::handle_move_layer_down_button)
              .add_systems(Update, crate::systems::handle_layer_opacity_slider)
              .add_systems(Update, crate::systems::handle_layer_blend_mode_dropdown)
               .add_systems(Update, crate::systems::handle_layer_visibility_toggle)
               .add_systems(Update, crate::systems::handle_merge_button)
               .add_systems(Update, crate::systems::handle_layer_panel_button_hover)
             .add_systems(Update, crate::systems::handle_brush_size_slider)
            .add_systems(Update, crate::systems::handle_brush_opacity_slider)
                .add_systems(Update, crate::systems::handle_color_picker_button)
                .add_systems(Update, crate::systems::handle_color_picker_tool)
               .add_systems(Update, crate::systems::handle_brush_shape_button)
               .add_systems(Update, crate::systems::handle_stroke_mode_button)
               .add_systems(Update, crate::systems::handle_wet_on_wet_checkbox)
            .add_systems(Update, crate::systems::update_brush_settings_ui)
            .add_systems(Update, crate::systems::handle_tool_buttons)
            .add_systems(Update, crate::systems::update_tool_button_appearance)
            // spawn_brush_cursor is now done in main.rs setup
            .add_systems(Update, crate::systems::update_brush_cursor)
            .add_systems(Update, crate::systems::update_brush_slider_ui)
            .add_systems(Update, crate::systems::handle_slider_interactions)
            .add_systems(Update, crate::systems::handle_color_picker)
            .add_systems(Update, crate::systems::spawn_color_picker_popup)
            .add_systems(Update, crate::systems::handle_color_wheel_interaction)
            .add_systems(Update, crate::systems::handle_color_value_interaction)
            .add_systems(Update, crate::systems::handle_color_picker_apply)
            .add_systems(Update, crate::systems::handle_color_picker_cancel)
            .add_systems(Update, crate::systems::handle_keyboard_shortcuts)
            .add_systems(Update, crate::systems::update_cursor)
            .add_systems(Update, crate::systems::handle_layer_item_interactions)
            .add_systems(Update, crate::systems::handle_grid_toggle)
            .add_systems(Update, crate::systems::handle_canvas_rotation_slider)
                .add_systems(Update, crate::systems::update_color_history_ui)
                .add_systems(Update, crate::systems::handle_color_history_click)
                .add_systems(Update, crate::systems::handle_color_swatch_chevron)
                .add_systems(Update, crate::systems::handle_color_swatch_selection)
                .add_systems(Update, crate::systems::close_color_swatch_on_click_outside)
                .add_systems(Update, crate::systems::sync_color_swatch_with_brush)
                .add_systems(Update, crate::systems::handle_brush_shape_chevron)
                .add_systems(Update, crate::systems::handle_brush_shape_selection)
                .add_systems(Update, crate::systems::close_brush_shape_on_click_outside)
               .add_systems(Update, crate::rendering::render_grid_overlay)
               .add_systems(Update, crate::systems::update_canvas_transform)
               .add_systems(Update, crate::systems::handle_canvas_keyboard)
               .add_systems(Update, crate::systems::handle_canvas_zoom)
               .add_systems(Update, crate::systems::handle_canvas_pan)
               .add_systems(Update, crate::systems::handle_canvas_rotate)
               .add_systems(Update, crate::systems::handle_canvas_reflect)
               .add_systems(Update, crate::systems::handle_selection_tools)
               .add_systems(Update, crate::systems::handle_new_layer_from_selection)
               .add_systems(Update, crate::systems::render_selection_overlay)
               .init_resource::<LayerStack>()
              .init_resource::<ui_components::SelectedLayer>()
              .insert_resource(ui_components::ImageUndoStack::new())
              .insert_resource(ui_components::ColorHistory::default())
              .insert_resource(ui_components::GridAndGuides::default())
              .insert_resource(ui_components::ColorPickerState::default())
              .init_resource::<crate::systems::PaintingState>()
              .init_resource::<crate::systems::PathPaintingState>()
              .init_resource::<crate::rendering::SpriteBatchRenderer>()
              .init_resource::<crate::systems::CanvasTransformResource>()
              .init_resource::<crate::components::UiInteractionBlocker>()
              .init_resource::<crate::systems::SliderDragState>()
              .add_systems(Update, crate::systems::update_canvas_transform_resource)
              // UI blocker must run before painting to set the flag
              .add_systems(Update, crate::systems::update_ui_interaction_blocker.before(crate::systems::painting_system::painting_system))
              .add_systems(Update, crate::systems::painting_system::painting_system)
              .add_systems(Update, crate::systems::painting_system::path_painting_system)
              .add_systems(Update, crate::rendering::mark_dirty_layers)
              .add_systems(Update, crate::rendering::render_image_layers);
    }
}

/// Handle Ctrl+O hotkey to open native file dialog
fn handle_file_selector_hotkey(
    keyboard: Res<ButtonInput<KeyCode>>,
    mut file_events: MessageWriter<file_selector::FileSelectedEvent>,
) {
    // Ctrl+O to open file selector
    let ctrl = keyboard.pressed(KeyCode::ControlLeft) || keyboard.pressed(KeyCode::ControlRight);

    if ctrl && keyboard.just_pressed(KeyCode::KeyO) {
        println!("Opening native file dialog via Ctrl+O...");
        // Use native file dialog
        if let Some(path) = FileDialog::new()
            .add_filter("Images", &["png", "jpg", "jpeg", "bmp", "gif", "webp", "tiff", "tif"])
            .set_title("Open Image")
            .pick_file()
        {
            println!("Selected file: {:?}", path);
            file_events.write(file_selector::FileSelectedEvent {
                path,
                mode: file_selector::FileSelectorMode::Open,
            });
        } else {
            println!("File dialog cancelled");
        }
    }
}

/// Handle file selection events - load image into canvas
fn handle_file_selected(
    mut events: MessageReader<file_selector::FileSelectedEvent>,
    mut commands: Commands,
    mut images: ResMut<Assets<Image>>,
    _layer_query: Query<Entity, With<components::ImageLayerECS>>,
    mut layer_stack: ResMut<LayerStack>,
    mut canvas_size: ResMut<CanvasSize>,
    mut canvas_query: Query<(&mut Canvas, &mut Sprite)>,
) {
    for event in events.read() {
        println!("Loading file: {:?}", event.path);

        // Try to load the image
        match image::open(&event.path) {
            Ok(img) => {
                let rgba = img.to_rgba8();
                let (width, height) = rgba.dimensions();
                println!("Loaded image: {}x{}", width, height);

                // Update canvas size to match the loaded image
                canvas_size.width = width;
                canvas_size.height = height;

                // Update the canvas sprite texture to match new dimensions
                if let Ok((mut canvas, mut sprite)) = canvas_query.single_mut() {
                    canvas.width = width;
                    canvas.height = height;

                    // Create new texture at the image's dimensions
                    let new_texture = Image::new(
                        bevy::render::render_resource::Extent3d {
                            width,
                            height,
                            depth_or_array_layers: 1,
                        },
                        bevy::render::render_resource::TextureDimension::D2,
                        vec![255u8; (width * height * 4) as usize],
                        bevy::render::render_resource::TextureFormat::Rgba8UnormSrgb,
                        bevy::asset::RenderAssetUsages::all(),
                    );
                    sprite.image = images.add(new_texture);
                    println!("Resized canvas to {}x{}", width, height);
                }

                // Create ImageBuffer from the loaded image
                let mut buffer = components::ImageBuffer::new(width, height);
                buffer.data = rgba.into_raw().into();

                // Update or create layer with the loaded image
                if let Some(layer_entity) = layer_stack.layers.front().cloned() {
                    // Update existing layer
                    commands.entity(layer_entity).insert(buffer);
                    println!("Updated existing layer with image");
                } else {
                    // Create new layer
                    let new_layer = commands.spawn((
                        buffer,
                        components::ImageLayerECS::default(),
                    )).id();
                    layer_stack.layers.push_front(new_layer);
                    println!("Created new layer with image");
                }
            }
            Err(e) => {
                eprintln!("Failed to load image: {}", e);
            }
        }
    }
}
