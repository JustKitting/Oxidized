// Canvas manipulation systems (zoom, pan, rotate, reflect)

use bevy::prelude::*;
use bevy::ecs::message::{MessageReader, MessageWriter};
use bevy::input::mouse::{MouseMotion, MouseWheel};
use rfd::FileDialog;
use crate::components::*;
use crate::{Canvas, LayerStack, menu, file_selector, ui_components};

const ZOOM_FACTOR: f32 = 1.2;
const ZOOM_MIN: f32 = 0.1;
const ZOOM_MAX: f32 = 1000.0;

fn zoom_in(canvas: &mut Canvas) {
    canvas.zoom = (canvas.zoom * ZOOM_FACTOR).min(ZOOM_MAX);
}

fn zoom_out(canvas: &mut Canvas) {
    canvas.zoom = (canvas.zoom / ZOOM_FACTOR).max(ZOOM_MIN);
}

fn reset_view(canvas: &mut Canvas) {
    canvas.zoom = 1.0;
    canvas.rotation = 0.0;
    canvas.offset = Vec2::ZERO;
    canvas.flip_x = false;
    canvas.flip_y = false;
}

/// Handle menu action events
pub fn handle_menu_actions(
    mut events: MessageReader<menu::MenuActionEvent>,
    mut canvas_query: Query<&mut Canvas>,
    mut layer_stack: ResMut<LayerStack>,
    mut grid_settings: Option<ResMut<ui_components::GridAndGuides>>,
    mut file_events: MessageWriter<file_selector::FileSelectedEvent>,
) {
    use menu::MenuActionType;

    for event in events.read() {
        match &event.0 {
            MenuActionType::NewProject => {
                layer_stack.layers.clear();
                if let Ok(mut canvas) = canvas_query.single_mut() {
                    reset_view(&mut canvas);
                }
                println!("New project created");
            }
            MenuActionType::OpenProject => {
                if let Some(path) = FileDialog::new()
                    .add_filter("Projects", &["oxd", "json"])
                    .set_title("Open Project")
                    .pick_file()
                {
                    file_events.write(file_selector::FileSelectedEvent {
                        path,
                        mode: file_selector::FileSelectorMode::Open,
                    });
                }
            }
            MenuActionType::OpenImage => {
                if let Some(path) = FileDialog::new()
                    .add_filter("Images", &["png", "jpg", "jpeg", "bmp", "gif", "webp", "tiff", "tif"])
                    .set_title("Open Image")
                    .pick_file()
                {
                    file_events.write(file_selector::FileSelectedEvent {
                        path,
                        mode: file_selector::FileSelectorMode::Open,
                    });
                }
            }
            MenuActionType::Save => println!("Save requested"),
            MenuActionType::SaveAs => println!("Save As requested"),
            MenuActionType::Export => println!("Export requested"),
            MenuActionType::ExportAs => println!("Export As requested"),
            MenuActionType::Quit => std::process::exit(0),
            MenuActionType::Undo => println!("Undo requested"),
            MenuActionType::Redo => println!("Redo requested"),
            MenuActionType::ZoomIn => {
                if let Ok(mut canvas) = canvas_query.single_mut() {
                    zoom_in(&mut canvas);
                }
            }
            MenuActionType::ZoomOut => {
                if let Ok(mut canvas) = canvas_query.single_mut() {
                    zoom_out(&mut canvas);
                }
            }
            MenuActionType::ZoomFit | MenuActionType::ZoomActual | MenuActionType::ResetView => {
                if let Ok(mut canvas) = canvas_query.single_mut() {
                    reset_view(&mut canvas);
                }
            }
            MenuActionType::ToggleGrid => {
                if let Some(ref mut grid) = grid_settings {
                    grid.grid_enabled = !grid.grid_enabled;
                }
            }
            MenuActionType::About => println!("About Oxidized"),
            MenuActionType::NewLayerFromSelection => {
                println!("New Layer from Selection triggered via menu");
            }
            MenuActionType::ResizeCanvas => {
                // TODO: Open resize canvas dialog
                println!("Resize Canvas requested - dialog coming soon");
            }
        }
    }
}

pub fn handle_canvas_keyboard(
    keyboard_input: Res<ButtonInput<KeyCode>>,
    mut canvas_query: Query<&mut Canvas>,
    mut toast_queue: ResMut<ui_components::ToastQueue>,
) {
    // = (or +) to zoom in
    if keyboard_input.just_pressed(KeyCode::Equal) {
        for mut canvas in canvas_query.iter_mut() {
            zoom_in(&mut canvas);
            toast_queue.info(format!("Zoom: {:.1}x", canvas.zoom));
        }
    }

    // - to zoom out
    if keyboard_input.just_pressed(KeyCode::Minus) {
        for mut canvas in canvas_query.iter_mut() {
            zoom_out(&mut canvas);
            toast_queue.info(format!("Zoom: {:.1}x", canvas.zoom));
        }
    }

    if keyboard_input.just_pressed(KeyCode::Home) || keyboard_input.just_pressed(KeyCode::Digit0) {
        for mut canvas in canvas_query.iter_mut() {
            reset_view(&mut canvas);
        }
    }
}

#[allow(clippy::type_complexity)]
pub fn handle_zoom_in_button(
    interaction_query: Query<&Interaction, (Changed<Interaction>, With<ZoomInButton>, With<Button>)>,
    mut canvas_query: Query<&mut Canvas>,
) {
    for interaction in interaction_query.iter() {
        if *interaction == Interaction::Pressed {
            if let Ok(mut canvas) = canvas_query.single_mut() {
                zoom_in(&mut canvas);
            }
        }
    }
}

#[allow(clippy::type_complexity)]
pub fn handle_zoom_out_button(
    interaction_query: Query<&Interaction, (Changed<Interaction>, With<ZoomOutButton>, With<Button>)>,
    mut canvas_query: Query<&mut Canvas>,
) {
    for interaction in interaction_query.iter() {
        if *interaction == Interaction::Pressed {
            if let Ok(mut canvas) = canvas_query.single_mut() {
                zoom_out(&mut canvas);
            }
        }
    }
}

/// Handle reflect horizontal button click
#[allow(clippy::type_complexity)]
pub fn handle_reflect_horizontal_button(
    interaction_query: Query<&Interaction, (Changed<Interaction>, With<ReflectHorizontalButton>, With<Button>)>,
    mut canvas_query: Query<&mut Canvas>,
) {
    for interaction in interaction_query.iter() {
        if *interaction == Interaction::Pressed {
            for mut canvas in canvas_query.iter_mut() {
                canvas.flip_x = !canvas.flip_x;
            }
        }
    }
}

/// Handle reflect vertical button click
#[allow(clippy::type_complexity)]
pub fn handle_reflect_vertical_button(
    interaction_query: Query<&Interaction, (Changed<Interaction>, With<ReflectVerticalButton>, With<Button>)>,
    mut canvas_query: Query<&mut Canvas>,
) {
    for interaction in interaction_query.iter() {
        if *interaction == Interaction::Pressed {
            for mut canvas in canvas_query.iter_mut() {
                canvas.flip_y = !canvas.flip_y;
            }
        }
    }
}

pub fn handle_canvas_zoom(
    mut mouse_wheel_events: MessageReader<MouseWheel>,
    mut canvas_query: Query<&mut Canvas>,
    window_query: Query<&Window>,
) {
    let Ok(window) = window_query.single() else { return };
    let cursor_pos = window.cursor_position();

    for event in mouse_wheel_events.read() {
        // Scroll wheel zoom always works regardless of active tool
        for mut canvas in canvas_query.iter_mut() {
            let old_zoom = canvas.zoom;
            let zoom_factor = if event.y > 0.0 { ZOOM_FACTOR } else { 1.0 / ZOOM_FACTOR };
            let new_zoom = (canvas.zoom * zoom_factor).clamp(ZOOM_MIN, ZOOM_MAX);

            if let Some(cursor) = cursor_pos {
                let viewport_center = Vec2::new(window.width() / 2.0, window.height() / 2.0);
                // Convert screen coords (Y down) to world coords (Y up)
                let mouse_offset = Vec2::new(cursor.x - viewport_center.x, viewport_center.y - cursor.y);

                // Account for flip: when flipped, the displayed offset is negated
                let displayed_offset = Vec2::new(
                    if canvas.flip_x { -canvas.offset.x } else { canvas.offset.x },
                    if canvas.flip_y { -canvas.offset.y } else { canvas.offset.y },
                );

                let world_point = (mouse_offset - displayed_offset) / old_zoom;
                let new_displayed_offset = mouse_offset - world_point * new_zoom;

                // Convert back to logical offset (negate if flipped)
                canvas.offset = Vec2::new(
                    if canvas.flip_x { -new_displayed_offset.x } else { new_displayed_offset.x },
                    if canvas.flip_y { -new_displayed_offset.y } else { new_displayed_offset.y },
                );
            }

            canvas.zoom = new_zoom;
        }
    }
}

/// System to handle canvas rotation with rotate tool
pub fn handle_canvas_rotate(
    mouse_input: Res<ButtonInput<MouseButton>>,
    mut mouse_motion: MessageReader<MouseMotion>,
    mut canvas_query: Query<&mut Canvas>,
    active_tool_query: Query<&ActiveTool>,
) {
    let is_rotating = if let Ok(active_tool) = active_tool_query.single() {
        matches!(active_tool.tool_type, ToolType::Rotate) && mouse_input.pressed(MouseButton::Left)
    } else {
        false
    };

    if is_rotating {
        for motion in mouse_motion.read() {
            for mut canvas in canvas_query.iter_mut() {
                let rotation_delta = motion.delta.x * 0.00872665; // 0.5 degrees in radians
                canvas.rotation += rotation_delta;

                // Normalize rotation to [-PI, PI]
                while canvas.rotation > std::f32::consts::PI {
                    canvas.rotation -= std::f32::consts::TAU;
                }
                while canvas.rotation < -std::f32::consts::PI {
                    canvas.rotation += std::f32::consts::TAU;
                }
            }
        }
    }
}

/// System to handle canvas reflection (flip) with reflect tool
/// Click: flip horizontally (X axis)
/// Shift+Click: flip vertically (Y axis)
pub fn handle_canvas_reflect(
    mouse_input: Res<ButtonInput<MouseButton>>,
    keyboard_input: Res<ButtonInput<KeyCode>>,
    mut canvas_query: Query<&mut Canvas>,
    active_tool_query: Query<&ActiveTool>,
) {
    let is_reflecting = if let Ok(active_tool) = active_tool_query.single() {
        matches!(active_tool.tool_type, ToolType::Reflect) && mouse_input.just_pressed(MouseButton::Left)
    } else {
        false
    };

    if is_reflecting {
        let shift_held = keyboard_input.pressed(KeyCode::ShiftLeft)
            || keyboard_input.pressed(KeyCode::ShiftRight);

        for mut canvas in canvas_query.iter_mut() {
            if shift_held {
                // Shift+Click: flip vertically (Y axis)
                canvas.flip_y = !canvas.flip_y;
            } else {
                // Click: flip horizontally (X axis)
                canvas.flip_x = !canvas.flip_x;
            }
        }
    }
}

/// System to handle canvas panning with middle mouse (always), space+drag, or left-click when Move tool is active
pub fn handle_canvas_pan(
    mouse_input: Res<ButtonInput<MouseButton>>,
    keyboard_input: Res<ButtonInput<KeyCode>>,
    mut mouse_motion: MessageReader<MouseMotion>,
    mut canvas_query: Query<&mut Canvas>,
    active_tool_query: Query<&ActiveTool>,
) {
    // Middle mouse always pans, regardless of tool
    let middle_mouse_pan = mouse_input.pressed(MouseButton::Middle);

    // Space + left click also pans
    let space_drag_pan = keyboard_input.pressed(KeyCode::Space) && mouse_input.pressed(MouseButton::Left);

    // Left click pans when Move tool is active
    let move_tool_pan = if let Ok(active_tool) = active_tool_query.single() {
        matches!(active_tool.tool_type, ToolType::Move) && mouse_input.pressed(MouseButton::Left)
    } else {
        false
    };

    let is_panning = middle_mouse_pan || space_drag_pan || move_tool_pan;

    if is_panning {
        for motion in mouse_motion.read() {
            for mut canvas in canvas_query.iter_mut() {
                canvas.offset.x += motion.delta.x;
                canvas.offset.y -= motion.delta.y;
            }
        }
    }
}

/// System to handle canvas rotation slider button
#[allow(clippy::type_complexity)]
pub fn handle_canvas_rotation_slider(
    interaction_query: Query<
        &Interaction,
        (Changed<Interaction>, With<CanvasRotationSlider>, With<Button>),
    >,
    mut canvas_query: Query<&mut Canvas>,
) {
    for interaction in interaction_query.iter() {
        if let Interaction::Pressed = *interaction {
            if let Ok(mut canvas) = canvas_query.single_mut() {
                canvas.rotation += 0.1;
                if canvas.rotation > std::f32::consts::PI * 2.0 {
                    canvas.rotation -= std::f32::consts::PI * 2.0;
                }
                println!("Canvas rotation: {:.2} radians", canvas.rotation);
            }
        }
    }
}

/// System to update canvas sprite transform based on zoom, rotation, and reflection
/// Reflection is about the viewport center (origin), not the canvas center
pub fn update_canvas_transform(
    mut canvas_query: Query<(&mut Transform, &Canvas)>,
) {
    for (mut transform, canvas) in canvas_query.iter_mut() {
        let mut scale_x = canvas.zoom;
        let mut scale_y = canvas.zoom;

        // Start with the canvas offset
        let mut offset_x = canvas.offset.x;
        let mut offset_y = canvas.offset.y;

        // Reflection about viewport center: negate scale AND negate offset
        // This makes the canvas flip around (0,0) which is the viewport center
        if canvas.flip_x {
            scale_x = -scale_x;
            offset_x = -offset_x;
        }
        if canvas.flip_y {
            scale_y = -scale_y;
            offset_y = -offset_y;
        }

        transform.scale = Vec3::new(scale_x, scale_y, 1.0);
        transform.rotation = Quat::from_rotation_z(canvas.rotation);
        transform.translation.x = offset_x;
        transform.translation.y = offset_y;
    }
}

/// Resource containing canvas display information for coordinate conversion
#[derive(Resource, Debug, Clone)]
pub struct CanvasTransformResource {
    pub canvas_width: f32,
    pub canvas_height: f32,
    pub inverse_transform: Mat4,
    pub world_transform: Mat4,
    pub valid: bool,
    /// Current canvas zoom level (1.0 = 100%)
    pub zoom: f32,
}

impl Default for CanvasTransformResource {
    fn default() -> Self {
        Self {
            canvas_width: 1920.0,
            canvas_height: 1080.0,
            inverse_transform: Mat4::IDENTITY,
            world_transform: Mat4::IDENTITY,
            valid: false,
            zoom: 1.0,
        }
    }
}

impl CanvasTransformResource {
    pub fn screen_to_canvas(&self, screen_pos: Vec2, camera: &Camera, camera_transform: &GlobalTransform) -> Option<Vec2> {
        if !self.valid {
            return None;
        }

        let world_pos = camera.viewport_to_world_2d(camera_transform, screen_pos).ok()?;
        let local_pos = self.inverse_transform.transform_point3(world_pos.extend(0.0));

        let canvas_x = local_pos.x + self.canvas_width / 2.0;
        let canvas_y = self.canvas_height / 2.0 - local_pos.y;

        if canvas_x >= 0.0 && canvas_x < self.canvas_width
            && canvas_y >= 0.0 && canvas_y < self.canvas_height {
            Some(Vec2::new(canvas_x, canvas_y))
        } else {
            None
        }
    }

    pub fn canvas_to_screen(&self, canvas_pos: Vec2, camera: &Camera, camera_transform: &GlobalTransform) -> Option<Vec2> {
        if !self.valid {
            return None;
        }

        let local_x = canvas_pos.x - self.canvas_width / 2.0;
        let local_y = self.canvas_height / 2.0 - canvas_pos.y;
        let world_pos = self.world_transform.transform_point3(Vec3::new(local_x, local_y, 0.0));
        camera.world_to_viewport(camera_transform, world_pos).ok()
    }

    pub fn is_over_canvas(&self, screen_pos: Vec2, camera: &Camera, camera_transform: &GlobalTransform) -> bool {
        self.screen_to_canvas(screen_pos, camera, camera_transform).is_some()
    }

    /// For intersection-based drawing, brush cursor stays constant on screen.
    /// Bevy's Transform system handles zoom via collision detection automatically.
    pub fn get_displayed_brush_size(&self, brush_size: f32, _canvas: &Canvas) -> f32 {
        brush_size
    }
}

/// System that updates the CanvasTransformResource every frame
pub fn update_canvas_transform_resource(
    mut transform_res: ResMut<CanvasTransformResource>,
    canvas_query: Query<(&Canvas, &GlobalTransform)>,
) {
    if let Some((canvas, global_transform)) = canvas_query.iter().next() {
        let world_matrix = global_transform.to_matrix();
        let inverse_matrix = world_matrix.inverse();

        transform_res.canvas_width = canvas.width as f32;
        transform_res.canvas_height = canvas.height as f32;
        transform_res.world_transform = world_matrix;
        transform_res.inverse_transform = inverse_matrix;
        transform_res.zoom = canvas.zoom;
        transform_res.valid = true;
    } else {
        transform_res.valid = false;
    }
}
