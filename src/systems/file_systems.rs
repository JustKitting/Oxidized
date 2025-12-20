// File operation systems (save, load, export, import)

use bevy::prelude::*;
use std::path::PathBuf;
use crate::components::*;
use crate::file_operations::{FileOperations, CurrentFilePath};
use crate::{Canvas, LayerStack, SavedProject, SavedCanvasData, SavedLayerData, SavedBrushData};

/// System to handle save button clicks
#[allow(clippy::type_complexity)]
pub fn handle_save_button(
    mut interaction_query: Query<
        &Interaction,
        (Changed<Interaction>, With<SaveButton>, With<Button>),
    >,
    canvas_query: Query<&Canvas>,
    layer_query: Query<(Entity, &ImageLayerECS, &ImageBuffer)>,
    brush_query: Query<&Brush>,
    mut current_file: ResMut<CurrentFilePath>,
) {
    for interaction in interaction_query.iter_mut() {
        if let Interaction::Pressed = *interaction {
            println!("Save button pressed");

            let canvas = if let Ok(canvas) = canvas_query.single() {
                SavedCanvasData {
                    width: canvas.width,
                    height: canvas.height,
                    zoom: canvas.zoom,
                    rotation: canvas.rotation,
                    offset: canvas.offset,
                }
            } else {
                println!("No canvas found");
                continue;
            };

            let mut layers = Vec::new();
            for (_layer_entity, layer, buffer) in layer_query.iter() {
                let image_data = buffer.data.iter().cloned().collect::<Vec<u8>>();
                layers.push(SavedLayerData {
                    name: layer.name.clone(),
                    opacity: layer.opacity,
                    blend_mode: format!("{:?}", layer.blend_mode),
                    visible: layer.visible,
                    image_data,
                });
            }

            let brush = if let Ok(brush) = brush_query.single() {
                SavedBrushData {
                    size: brush.size,
                    hardness: brush.hardness,
                    opacity: brush.opacity,
                    spacing: brush.spacing,
                    color: brush.color,
                }
            } else {
                SavedBrushData::default()
            };

            let project = SavedProject {
                version: "1.0".to_string(),
                canvas,
                layers,
                brush,
            };

            if let Some(save_path) = rfd::FileDialog::new()
                .add_filter("Oxidized Project", &["json"])
                .set_directory(std::env::current_dir().unwrap_or_else(|_| PathBuf::from(".")))
                .save_file()
            {
                let file_ops = FileOperations::new();
                match file_ops.save_project(&project, &save_path) {
                    Ok(_) => {
                        println!("Project saved successfully to: {:?}", save_path);
                        current_file.set_path(&save_path);
                        current_file.mark_saved();
                    }
                    Err(e) => {
                        println!("Failed to save project: {}", e);
                    }
                }
            }
        }
    }
}

/// System to handle export button clicks
#[allow(clippy::type_complexity)]
pub fn handle_export_button(
    mut interaction_query: Query<
        &Interaction,
        (Changed<Interaction>, With<ExportButton>, With<Button>),
    >,
    layer_query: Query<(&ImageLayerECS, &ImageBuffer)>,
    canvas_query: Query<&Canvas>,
) {
    for interaction in interaction_query.iter_mut() {
        if let Interaction::Pressed = *interaction {
            if let Ok(canvas) = canvas_query.single() {
                let mut visible_layers = Vec::new();
                for (layer, buffer) in layer_query.iter() {
                    if layer.visible {
                        visible_layers.push((layer, buffer));
                    }
                }

                let mut composite = ImageBuffer::new(canvas.width, canvas.height);
                for (layer, buffer) in visible_layers {
                    composite = blend_buffers(&composite, buffer, layer.opacity);
                }

                if let Some(export_path) = rfd::FileDialog::new()
                    .add_filter("PNG Image", &["png"])
                    .add_filter("JPEG Image", &["jpg", "jpeg"])
                    .add_filter("BMP Image", &["bmp"])
                    .set_directory(FileOperations::new().suggest_save_location())
                    .save_file() {

                    let file_ops = FileOperations::new();
                    match file_ops.export_image(&composite, &export_path) {
                        Ok(_) => {
                            println!("Image exported successfully to: {:?}", export_path);
                        }
                        Err(e) => {
                            println!("Failed to export image: {}", e);
                        }
                    }
                }
            }
        }
    }
}

/// System to handle open image button clicks
#[allow(clippy::type_complexity)]
pub fn handle_open_image_button(
    mut interaction_query: Query<
        &Interaction,
        (Changed<Interaction>, With<OpenImageButton>, With<Button>),
    >,
    mut commands: Commands,
    mut layer_stack: ResMut<LayerStack>,
) {
    for interaction in interaction_query.iter_mut() {
        if let Interaction::Pressed = *interaction {
            if let Some(image_path) = rfd::FileDialog::new()
                .add_filter("Image Files", &["png", "jpg", "jpeg", "bmp", "tiff"])
                .pick_file()
            {
                match image::open(&image_path) {
                    Ok(img) => {
                        let rgba_img = img.to_rgba8();
                        let width = rgba_img.width();
                        let height = rgba_img.height();

                        let buffer = ImageBuffer::from_raw(width, height, rgba_img.into_raw());

                        let layer_entity = commands.spawn((
                            ImageLayerECS::default(),
                            buffer,
                        )).id();

                        layer_stack.layers.push_back(layer_entity);

                        println!("Loaded image: {}x{} from {:?}", width, height, image_path);
                    }
                    Err(e) => {
                        println!("Failed to load image: {}", e);
                    }
                }
            }
        }
    }
}

/// System to handle load button clicks
#[allow(clippy::type_complexity)]
pub fn handle_load_button(
    mut interaction_query: Query<
        &Interaction,
        (Changed<Interaction>, With<LoadButton>, With<Button>),
    >,
    mut commands: Commands,
    canvas_query: Query<Entity, With<Canvas>>,
    layer_query: Query<Entity, With<ImageLayerECS>>,
    mut brush_query: Query<&mut Brush>,
    mut current_file: ResMut<CurrentFilePath>,
) {
    for interaction in interaction_query.iter_mut() {
        if let Interaction::Pressed = *interaction {
            if let Some(load_path) = rfd::FileDialog::new()
                .add_filter("Oxidized Project", &["json"])
                .set_directory(FileOperations::new().suggest_save_location())
                .pick_file() {

                let file_ops = FileOperations::new();

                match file_ops.load_project(&load_path) {
                    Ok(project) => {
                        current_file.set_path(load_path.to_string_lossy().as_ref());

                        for entity in layer_query.iter() {
                            commands.entity(entity).despawn();
                        }
                        if let Ok(canvas_entity) = canvas_query.single() {
                            commands.entity(canvas_entity).despawn();
                        }

                        commands.spawn((
                            Canvas {
                                width: project.canvas.width,
                                height: project.canvas.height,
                                zoom: project.canvas.zoom,
                                rotation: project.canvas.rotation,
                                offset: project.canvas.offset,
                                flip_x: false,
                                flip_y: false,
                            },
                            Transform::default(),
                        ));

                        for layer in &project.layers {
                            let buffer = ImageBuffer {
                                width: project.canvas.width,
                                height: project.canvas.height,
                                channels: 4,
                                data: imbl::Vector::from(layer.image_data.clone()),
                            };
                            let blend_mode = match layer.blend_mode.as_str() {
                                "Normal" => BlendMode::Normal,
                                "Multiply" => BlendMode::Multiply,
                                "Screen" => BlendMode::Screen,
                                "Overlay" => BlendMode::Overlay,
                                _ => BlendMode::Normal,
                            };
                            commands.spawn((
                                ImageLayerECS {
                                    opacity: layer.opacity,
                                    blend_mode,
                                    visible: layer.visible,
                                    name: layer.name.clone(),
                                    parent: None,
                                    mask: None,
                                },
                                buffer,
                            ));
                        }

                        if let Ok(mut brush) = brush_query.single_mut() {
                            brush.size = project.brush.size;
                            brush.hardness = project.brush.hardness;
                            brush.opacity = project.brush.opacity;
                            brush.spacing = project.brush.spacing;
                            brush.color = project.brush.color;
                        }

                        println!("Project loaded successfully from: {:?}", load_path);
                    }
                    Err(e) => {
                        println!("Failed to load project: {}", e);
                    }
                }
            }
        }
    }
}

// Use shared blend_buffers from layer_systems
use super::layer_systems::blend_buffers;
