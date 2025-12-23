use bevy::prelude::*;
use bevy::sprite::Anchor;
use crate::components::{Brush, BrushCursor, ImageBuffer, ImageLayerECS, ToolType, ActiveTool, Canvas, StrokeMode, BrushTip};
use crate::ui_components::{ImageUndoStack, ImageSnapshot, ToastQueue};
use crate::systems::CanvasTransformResource;

/// Performance metrics for painting operations
#[derive(Resource, Default)]
pub struct PaintingMetrics {
    /// Time taken for last paint operation in milliseconds
    pub last_paint_time_ms: f64,
    /// Number of pixels painted in last operation
    pub last_pixels_painted: u32,
    /// Bounding box width of last paint area
    pub last_bbox_width: u32,
    /// Bounding box height of last paint area
    pub last_bbox_height: u32,
    /// Total pixels iterated (includes skipped pixels)
    pub last_pixels_iterated: u32,
}

/// Stroke mask - tracks the maximum intensity each pixel has received in the current stroke
/// This prevents opacity from accumulating when painting over the same area
pub struct StrokeMask {
    pub width: u32,
    pub height: u32,
    /// Stores the maximum intensity (0.0-1.0) applied to each pixel in the current stroke
    pub max_intensity: Vec<f32>,
}

impl StrokeMask {
    pub fn new(width: u32, height: u32) -> Self {
        Self {
            width,
            height,
            max_intensity: vec![0.0; (width * height) as usize],
        }
    }

    /// Get the maximum intensity already applied to this pixel
    pub fn get_intensity(&self, x: u32, y: u32) -> f32 {
        let idx = (y * self.width + x) as usize;
        if idx < self.max_intensity.len() {
            self.max_intensity[idx]
        } else {
            0.0
        }
    }

    /// Update the maximum intensity for this pixel if the new value is higher
    /// Returns the delta intensity that should actually be applied
    pub fn update_intensity(&mut self, x: u32, y: u32, new_intensity: f32) -> f32 {
        let idx = (y * self.width + x) as usize;
        if idx < self.max_intensity.len() {
            let current = self.max_intensity[idx];
            if new_intensity > current {
                self.max_intensity[idx] = new_intensity;
                new_intensity - current // Return the delta to apply
            } else {
                0.0 // Already at higher intensity, don't apply more
            }
        } else {
            0.0
        }
    }

    pub fn clear(&mut self) {
        self.max_intensity.fill(0.0);
    }
}

#[derive(Default, Resource)]
pub struct PaintingState {
    pub is_painting: bool,
    pub pre_stroke_snapshot: Option<ImageSnapshot>,
    /// Previous brush collision center for path interpolation between frames
    pub last_brush_center: Option<Vec2>,
    /// Stroke mask - tracks painted pixels within current stroke
    stroke_mask: Option<StrokeMask>,
}

impl PaintingState {
    /// Get or create stroke mask for given dimensions
    pub fn get_or_create_mask(&mut self, width: u32, height: u32) -> &mut StrokeMask {
        if self.stroke_mask.is_none()
            || self.stroke_mask.as_ref().map(|m| m.width != width || m.height != height).unwrap_or(false)
        {
            self.stroke_mask = Some(StrokeMask::new(width, height));
        }
        self.stroke_mask.as_mut().unwrap()
    }

    pub fn clear_mask(&mut self) {
        if let Some(mask) = &mut self.stroke_mask {
            mask.clear();
        }
    }
}

/// Paint using collision-based intersection with the brush sprite.
/// Samples the brush sprite's texture alpha to determine which pixels are inside the brush shape.
/// Returns number of pixels actually painted (new pixels only if mask enabled)
fn paint_brush_area_with_mask(
    brush_center: Vec2,
    brush: &Brush,
    paint_color: [u8; 4],
    canvas_tf: &GlobalTransform,
    canvas_sprite: &Sprite,
    brush_sprite: &Sprite,
    brush_tf: &GlobalTransform,
    images: &Assets<Image>,
    atlas_layouts: &Assets<TextureAtlasLayout>,
    buffer: &mut ImageBuffer,
    data: &mut Vec<u8>,
    mut stroke_mask: Option<&mut StrokeMask>,
) -> u32 {
    // Get the brush texture to sample alpha values
    let Some(brush_image) = images.get(&brush_sprite.image) else {
        return 0;
    };
    let Some(brush_data) = &brush_image.data else {
        return 0;
    };
    let brush_tex_width = brush_image.width();
    let brush_tex_height = brush_image.height();
    let half_size = brush.size / 2.0;
    let intensity = brush.opacity.clamp(0.0, 1.0);

    // Get the brush bounding box corners in world space
    let corners_world = [
        brush_center + Vec2::new(-half_size, -half_size),
        brush_center + Vec2::new(half_size, -half_size),
        brush_center + Vec2::new(-half_size, half_size),
        brush_center + Vec2::new(half_size, half_size),
    ];

    // Convert corners to pixel space on the canvas to get bounding box
    let mut pixel_corners: Vec<Vec2> = Vec::new();
    for corner in corners_world {
        let local_pos = canvas_tf.affine()
            .inverse()
            .transform_point3(corner.extend(0.0))
            .truncate();

        if let Ok(pixel_pos) = canvas_sprite.compute_pixel_space_point(
            local_pos,
            Anchor::default(),
            images,
            atlas_layouts,
        ) {
            pixel_corners.push(pixel_pos);
        }
    }

    if pixel_corners.is_empty() {
        return 0;
    }

    let min_x = pixel_corners.iter().map(|p| p.x).fold(f32::INFINITY, f32::min);
    let max_x = pixel_corners.iter().map(|p| p.x).fold(f32::NEG_INFINITY, f32::max);
    let min_y = pixel_corners.iter().map(|p| p.y).fold(f32::INFINITY, f32::min);
    let max_y = pixel_corners.iter().map(|p| p.y).fold(f32::NEG_INFINITY, f32::max);

    let start_x = (min_x.floor() as i32).max(0) as u32;
    let end_x = (max_x.ceil() as i32).min(buffer.width as i32) as u32;
    let start_y = (min_y.floor() as i32).max(0) as u32;
    let end_y = (max_y.ceil() as i32).min(buffer.height as i32) as u32;

    if start_x >= end_x || start_y >= end_y {
        return 0;
    }

    // Get brush transform inverse for world->local conversion
    let brush_to_local = brush_tf.to_matrix().inverse();

    let mut pixels_painted = 0;

    let canvas_size = canvas_sprite.custom_size.unwrap_or(Vec2::new(buffer.width as f32, buffer.height as f32));

    for y in start_y..end_y {
        for x in start_x..end_x {
            // Convert canvas pixel (x, y) back to world space
            let canvas_local = Vec2::new(
                (x as f32 / buffer.width as f32 - 0.5) * canvas_size.x,
                (0.5 - y as f32 / buffer.height as f32) * canvas_size.y,  // Y flipped
            );

            // Canvas local -> world
            let world_pos = canvas_tf.transform_point(canvas_local.extend(0.0)).truncate();

            // World -> brush local
            let brush_local = brush_to_local.transform_point3(world_pos.extend(0.0)).truncate();

            // Use Bevy's compute_pixel_space_point to get pixel coordinates in the brush texture
            if let Ok(brush_pixel) = brush_sprite.compute_pixel_space_point(
                brush_local,
                Anchor::default(),
                images,
                atlas_layouts,
            ) {
                // Sample the actual brush texture alpha at this pixel
                let bx = (brush_pixel.x as u32).min(brush_tex_width - 1);
                let by = (brush_pixel.y as u32).min(brush_tex_height - 1);
                let brush_idx = ((by * brush_tex_width + bx) * 4) as usize;

                // Check alpha channel of brush texture - only paint if brush pixel is opaque
                if brush_idx + 3 < brush_data.len() && brush_data[brush_idx + 3] > 10 {
                    // No falloff - always sharp edges
                    let desired_intensity = intensity;

                    if desired_intensity > 0.001 {
                        // Use stroke mask to prevent overlapping - only apply delta intensity
                        let apply_intensity = if let Some(ref mut mask) = stroke_mask {
                            mask.update_intensity(x, y, desired_intensity)
                        } else {
                            desired_intensity
                        };

                        if apply_intensity > 0.001 {
                            // Point is inside the brush sprite shape - paint it!
                            let idx = ((y * buffer.width + x) * 4) as usize;
                            if idx + 3 < data.len() {
                                data[idx] = blend(data[idx], paint_color[0], apply_intensity);
                                data[idx + 1] = blend(data[idx + 1], paint_color[1], apply_intensity);
                                data[idx + 2] = blend(data[idx + 2], paint_color[2], apply_intensity);
                                data[idx + 3] = blend(data[idx + 3], paint_color[3], apply_intensity);
                                pixels_painted += 1;
                            }
                        }
                    }
                }
            }
        }
    }

    pixels_painted
}

/// Paint a swept parallelogram region between two brush positions
fn paint_swept_region(
    prev_center: Vec2,
    curr_center: Vec2,
    brush: &Brush,
    paint_color: [u8; 4],
    canvas_tf: &GlobalTransform,
    canvas_sprite: &Sprite,
    brush_sprite: &Sprite,
    brush_tf: &GlobalTransform,
    images: &Assets<Image>,
    atlas_layouts: &Assets<TextureAtlasLayout>,
    buffer: &mut ImageBuffer,
    data: &mut Vec<u8>,
    mut stroke_mask: Option<&mut StrokeMask>,
) -> u32 {
    // Get the brush texture to sample alpha values
    let Some(brush_image) = images.get(&brush_sprite.image) else {
        return 0;
    };
    let Some(brush_data) = &brush_image.data else {
        return 0;
    };
    let brush_tex_width = brush_image.width();
    let brush_tex_height = brush_image.height();

    let half_size = brush.size / 2.0;
    let intensity = brush.opacity.clamp(0.0, 1.0);

    // Compute all corners from both brush positions for full coverage
    let all_corners_world = [
        prev_center + Vec2::new(-half_size, -half_size),
        prev_center + Vec2::new(half_size, -half_size),
        prev_center + Vec2::new(-half_size, half_size),
        prev_center + Vec2::new(half_size, half_size),
        curr_center + Vec2::new(-half_size, -half_size),
        curr_center + Vec2::new(half_size, -half_size),
        curr_center + Vec2::new(-half_size, half_size),
        curr_center + Vec2::new(half_size, half_size),
    ];

    // Convert all corners to pixel space to find bounding box
    let mut pixel_corners: Vec<Vec2> = Vec::new();
    for corner in all_corners_world {
        let local_pos = canvas_tf.affine()
            .inverse()
            .transform_point3(corner.extend(0.0))
            .truncate();

        if let Ok(pixel_pos) = canvas_sprite.compute_pixel_space_point(
            local_pos,
            bevy::sprite::Anchor::default(),
            images,
            atlas_layouts,
        ) {
            pixel_corners.push(pixel_pos);
        }
    }

    if pixel_corners.is_empty() {
        return 0;
    }

    let min_x = pixel_corners.iter().map(|p| p.x).fold(f32::INFINITY, f32::min);
    let max_x = pixel_corners.iter().map(|p| p.x).fold(f32::NEG_INFINITY, f32::max);
    let min_y = pixel_corners.iter().map(|p| p.y).fold(f32::INFINITY, f32::min);
    let max_y = pixel_corners.iter().map(|p| p.y).fold(f32::NEG_INFINITY, f32::max);

    let start_x = (min_x.floor() as i32).max(0) as u32;
    let end_x = (max_x.ceil() as i32).min(buffer.width as i32) as u32;
    let start_y = (min_y.floor() as i32).max(0) as u32;
    let end_y = (max_y.ceil() as i32).min(buffer.height as i32) as u32;

    if start_x >= end_x || start_y >= end_y {
        return 0;
    }

    // Get brush transform inverse for world->local conversion
    let brush_to_local = brush_tf.to_matrix().inverse();

    // For each pixel in bounding box, check if it's inside the swept region
    // using the brush sprite collision for shape
    let mut pixels_painted = 0;

    let canvas_size = canvas_sprite.custom_size.unwrap_or(Vec2::new(buffer.width as f32, buffer.height as f32));

    for y in start_y..end_y {
        for x in start_x..end_x {
            // Convert canvas pixel (x, y) to world space
            let canvas_local = Vec2::new(
                (x as f32 / buffer.width as f32 - 0.5) * canvas_size.x,
                (0.5 - y as f32 / buffer.height as f32) * canvas_size.y,  // Y flipped
            );
            let world_pos = canvas_tf.transform_point(canvas_local.extend(0.0)).truncate();

            // World -> brush local
            let brush_local = brush_to_local.transform_point3(world_pos.extend(0.0)).truncate();

            // Use Bevy's compute_pixel_space_point to get pixel coordinates in the brush texture
            if let Ok(brush_pixel) = brush_sprite.compute_pixel_space_point(
                brush_local,
                Anchor::default(),
                images,
                atlas_layouts,
            ) {
                // Sample the actual brush texture alpha at this pixel
                let bx = (brush_pixel.x as u32).min(brush_tex_width - 1);
                let by = (brush_pixel.y as u32).min(brush_tex_height - 1);
                let brush_idx = ((by * brush_tex_width + bx) * 4) as usize;

                // Check alpha channel of brush texture - only paint if brush pixel is opaque
                if brush_idx + 3 < brush_data.len() && brush_data[brush_idx + 3] > 10 {
                    // No falloff - always sharp edges
                    let desired_intensity = intensity;

                    if desired_intensity > 0.001 {
                        // Use stroke mask to prevent overlapping - only apply delta intensity
                        let apply_intensity = if let Some(ref mut mask) = stroke_mask {
                            mask.update_intensity(x, y, desired_intensity)
                        } else {
                            desired_intensity
                        };

                        if apply_intensity > 0.001 {
                            let idx = ((y * buffer.width + x) * 4) as usize;
                            if idx + 3 < data.len() {
                                data[idx] = blend(data[idx], paint_color[0], apply_intensity);
                                data[idx + 1] = blend(data[idx + 1], paint_color[1], apply_intensity);
                                data[idx + 2] = blend(data[idx + 2], paint_color[2], apply_intensity);
                                data[idx + 3] = blend(data[idx + 3], paint_color[3], apply_intensity);
                                pixels_painted += 1;
                            }
                        }
                    }
                }
            }
        }
    }

    pixels_painted
}

fn blend(existing: u8, new: u8, intensity: f32) -> u8 {
    (existing as f32 * (1.0 - intensity) + new as f32 * intensity) as u8
}


/// System to handle painting with path interpolation
/// Supports both Sampled (dense stamps) and Swept (parallelogram) modes
pub fn painting_system(
    mouse_buttons: Res<ButtonInput<MouseButton>>,
    mut painting_state: ResMut<PaintingState>,
    windows: Query<&Window>,
    camera_query: Query<(&Camera, &GlobalTransform)>,
    canvas_query: Query<(&Canvas, &Sprite, &GlobalTransform)>,
    brush_cursor_query: Query<(&Sprite, &GlobalTransform), With<BrushCursor>>,
    brushes: Query<&Brush>,
    active_tool_query: Query<&ActiveTool>,
    mut ecs_layers: Query<(Entity, &ImageLayerECS, &mut ImageBuffer)>,
    mut toast_queue: ResMut<ToastQueue>,
    mut undo_stack: ResMut<ImageUndoStack>,
    images: Res<Assets<Image>>,
    atlas_layouts: Res<Assets<TextureAtlasLayout>>,
    // Query UI nodes with Interaction to check if any are hovered/pressed
    ui_interactions: Query<&Interaction, (With<Node>, Without<crate::components::TransparentViewportArea>)>,
    selected_layer: Res<crate::ui_components::SelectedLayer>,
) {
    // Check if paint tool is active
    let current_tool = active_tool_query.iter().next().map(|t| t.tool_type).unwrap_or(ToolType::Brush);
    if !matches!(current_tool, ToolType::Brush | ToolType::Eraser) {
        return;
    }

    // Handle mouse button release - end painting
    if mouse_buttons.just_released(MouseButton::Left) {
        if painting_state.is_painting {
            painting_state.is_painting = false;
            painting_state.last_brush_center = None;
            // Clear stroke mask if not wet-on-wet
            let brush = brushes.iter().next().cloned().unwrap_or_default();
            if !brush.wet_on_wet {
                painting_state.clear_mask();
            }
            if let Some(snapshot) = painting_state.pre_stroke_snapshot.take() {
                undo_stack.push_undo(snapshot);
            }
        }
    }

    // Get cursor screen position and convert to world coordinates
    let Ok(window) = windows.single() else { return };
    let Some(cursor_screen_pos) = window.cursor_position() else { return };

    // Block painting if cursor is over any interactive UI element (unless mid-stroke)
    // Uses Bevy's built-in Interaction component which handles all the coordinate math
    if !painting_state.is_painting {
        let cursor_over_ui = ui_interactions.iter().any(|interaction| {
            matches!(interaction, Interaction::Hovered | Interaction::Pressed)
        });

        if cursor_over_ui {
            return;
        }
    }

    let Ok((camera, camera_transform)) = camera_query.single() else { return };
    let Ok(brush_center) = camera.viewport_to_world_2d(camera_transform, cursor_screen_pos) else { return };

    // Get canvas
    let Some((_canvas, sprite, canvas_tf)) = canvas_query.iter().next() else {
        return;
    };

    // Get brush cursor sprite and transform for collision detection
    let Some((brush_sprite, brush_tf)) = brush_cursor_query.iter().next() else {
        return;
    };

    // Need left mouse button pressed to paint
    if !mouse_buttons.pressed(MouseButton::Left) && !mouse_buttons.just_pressed(MouseButton::Left) {
        return;
    }

    let brush = brushes.iter().next().cloned().unwrap_or_default();
    let paint_color = if current_tool == ToolType::Eraser {
        [255, 255, 255, 255]
    } else {
        brush.color
    };

    // Get previous collision center for path interpolation
    let prev_center = painting_state.last_brush_center.unwrap_or(brush_center);

    // Paint only on the selected layer (not all layers)
    let target_entity = selected_layer.entity;
    let Some(target) = target_entity else {
        if mouse_buttons.just_pressed(MouseButton::Left) {
            toast_queue.warning("No layer selected!");
        }
        return;
    };

    let Ok((entity, _layer_ecs, mut buffer)) = ecs_layers.get_mut(target) else {
        if mouse_buttons.just_pressed(MouseButton::Left) {
            toast_queue.warning("Selected layer not found!");
        }
        return;
    };

    // Capture undo snapshot at start of stroke
    if mouse_buttons.just_pressed(MouseButton::Left) {
        painting_state.is_painting = true;
        painting_state.pre_stroke_snapshot = Some(ImageSnapshot {
            data: buffer.data.clone(),
            width: buffer.width,
            height: buffer.height,
            layer_entity: entity,
        });
    }

    // Get mutable data once for the entire interpolation
    let mut data: Vec<u8> = buffer.data.iter().cloned().collect();

    // Get or create stroke mask
    let mask = painting_state.get_or_create_mask(buffer.width, buffer.height);

    match brush.stroke_mode {
        StrokeMode::Sampled => {
            // Calculate number of samples based on distance and spacing
            let distance = (brush_center - prev_center).length();
            let step_size = (brush.size * brush.spacing).max(1.0); // At least 1 pixel step
            let num_samples = if distance < 0.001 {
                0 // Single stamp if not moving - loop 0..=0 gives one iteration
            } else {
                ((distance / step_size).ceil() as u32).max(1)
            };

            for i in 0..=num_samples {
                let t = if num_samples == 0 { 0.0 } else { i as f32 / num_samples as f32 };
                let sample_pos = prev_center.lerp(brush_center, t);

                // Create a transform at the interpolated sample position
                let sample_tf = GlobalTransform::from(
                    Transform::from_translation(sample_pos.extend(brush_tf.translation().z))
                        .with_scale(brush_tf.to_scale_rotation_translation().0)
                );

                paint_brush_area_with_mask(
                    sample_pos,
                    &brush,
                    paint_color,
                    canvas_tf,
                    sprite,
                    brush_sprite,
                    &sample_tf,
                    &images,
                    &atlas_layouts,
                    &mut buffer,
                    &mut data,
                    Some(mask),
                );
            }
        }
        StrokeMode::Swept => {
            // Paint the swept region between collision centers
            paint_swept_region(
                prev_center,
                brush_center,
                &brush,
                paint_color,
                canvas_tf,
                sprite,
                brush_sprite,
                brush_tf,
                &images,
                &atlas_layouts,
                &mut buffer,
                &mut data,
                Some(mask),
            );
        }
    }

    // Write back once - triggers Changed detection
    buffer.data = imbl::Vector::from(data);

    // Update last collision center for next frame's interpolation
    painting_state.last_brush_center = Some(brush_center);
}

// ============================================================================
// PATH-BASED PAINTING SYSTEM (Non-collision based)
// ============================================================================

/// State for path-based painting (separate from collision-based PaintingState)
#[derive(Default, Resource)]
pub struct PathPaintingState {
    pub is_painting: bool,
    pub pre_stroke_snapshot: Option<ImageSnapshot>,
    /// Previous canvas position for path interpolation
    pub last_canvas_pos: Option<Vec2>,
    /// Stroke mask - tracks painted pixels within current stroke
    stroke_mask: Option<StrokeMask>,
}

impl PathPaintingState {
    pub fn get_or_create_mask(&mut self, width: u32, height: u32) -> &mut StrokeMask {
        if self.stroke_mask.is_none()
            || self.stroke_mask.as_ref().map(|m| m.width != width || m.height != height).unwrap_or(false)
        {
            self.stroke_mask = Some(StrokeMask::new(width, height));
        }
        self.stroke_mask.as_mut().unwrap()
    }

    pub fn clear_mask(&mut self) {
        if let Some(mask) = &mut self.stroke_mask {
            mask.clear();
        }
    }
}

/// Paint a brush stamp at the given canvas coordinates (path-based)
fn paint_stamp_at_canvas_pos(
    canvas_x: f32,
    canvas_y: f32,
    brush: &Brush,
    paint_color: [u8; 4],
    buffer: &mut ImageBuffer,
    data: &mut Vec<u8>,
    stroke_mask: Option<&mut StrokeMask>,
) -> u32 {
    let half_size = brush.size / 2.0;
    let intensity = brush.opacity.clamp(0.0, 1.0);

    // Calculate bounding box in canvas pixel space
    let start_x = ((canvas_x - half_size).floor() as i32).max(0) as u32;
    let end_x = ((canvas_x + half_size).ceil() as i32).min(buffer.width as i32) as u32;
    let start_y = ((canvas_y - half_size).floor() as i32).max(0) as u32;
    let end_y = ((canvas_y + half_size).ceil() as i32).min(buffer.height as i32) as u32;

    if start_x >= end_x || start_y >= end_y {
        return 0;
    }

    let mut pixels_painted = 0;

    for y in start_y..end_y {
        for x in start_x..end_x {
            let px = x as f32 + 0.5;
            let py = y as f32 + 0.5;
            let dx = px - canvas_x;
            let dy = py - canvas_y;
            let dist = (dx * dx + dy * dy).sqrt();

            // Check if inside brush shape
            let inside = match brush.tip_shape {
                BrushTip::Round => dist <= half_size,
                BrushTip::Square => dx.abs() <= half_size && dy.abs() <= half_size,
                BrushTip::Triangle => {
                    // Triangle pointing up: check if inside triangle
                    let rel_x = dx / half_size; // -1 to 1
                    let rel_y = -dy / half_size; // -1 to 1 (flip Y so positive is up)
                    // Triangle vertices at: (0, 1), (-1, -1), (1, -1)
                    // Point is inside if below the two upper edges and above base
                    rel_y <= 1.0 && rel_y >= -1.0 && rel_x.abs() <= (1.0 - rel_y) / 2.0 + 0.5
                }
            };

            if !inside {
                continue;
            }

            // No falloff - always sharp edges
            let desired_intensity = intensity;

            if desired_intensity > 0.001 {
                // Use stroke mask to prevent overlapping
                let apply_intensity = if let Some(ref mask) = stroke_mask {
                    let current = mask.get_intensity(x, y);
                    if desired_intensity > current {
                        desired_intensity - current
                    } else {
                        0.0
                    }
                } else {
                    desired_intensity
                };

                if apply_intensity > 0.001 {
                    let idx = ((y * buffer.width + x) * 4) as usize;
                    if idx + 3 < data.len() {
                        data[idx] = blend(data[idx], paint_color[0], apply_intensity);
                        data[idx + 1] = blend(data[idx + 1], paint_color[1], apply_intensity);
                        data[idx + 2] = blend(data[idx + 2], paint_color[2], apply_intensity);
                        data[idx + 3] = blend(data[idx + 3], paint_color[3], apply_intensity);
                        pixels_painted += 1;
                    }
                }
            }
        }
    }

    // Update stroke mask after painting
    if let Some(mask) = stroke_mask {
        for y in start_y..end_y {
            for x in start_x..end_x {
                let px = x as f32 + 0.5;
                let py = y as f32 + 0.5;
                let dx = px - canvas_x;
                let dy = py - canvas_y;
                let dist = (dx * dx + dy * dy).sqrt();

                let inside = match brush.tip_shape {
                    BrushTip::Round => dist <= half_size,
                    BrushTip::Square => dx.abs() <= half_size && dy.abs() <= half_size,
                    BrushTip::Triangle => {
                        let rel_x = dx / half_size;
                        let rel_y = -dy / half_size;
                        rel_y <= 1.0 && rel_y >= -1.0 && rel_x.abs() <= (1.0 - rel_y) / 2.0 + 0.5
                    }
                };

                if inside {
                    // No falloff - always sharp edges
                    mask.update_intensity(x, y, intensity);
                }
            }
        }
    }

    pixels_painted
}

/// Path-based painting system - uses screen-to-canvas coordinate conversion
/// This is an alternative to the collision-based system for more predictable painting
pub fn path_painting_system(
    mouse_buttons: Res<ButtonInput<MouseButton>>,
    mut path_state: ResMut<PathPaintingState>,
    windows: Query<&Window>,
    camera_query: Query<(&Camera, &GlobalTransform)>,
    canvas_transform: Res<CanvasTransformResource>,
    brushes: Query<&Brush>,
    active_tool_query: Query<&ActiveTool>,
    mut ecs_layers: Query<(Entity, &ImageLayerECS, &mut ImageBuffer)>,
    mut toast_queue: ResMut<ToastQueue>,
    mut undo_stack: ResMut<ImageUndoStack>,
    ui_interactions: Query<&Interaction, (With<Node>, Without<crate::components::TransparentViewportArea>)>,
    selected_layer: Res<crate::ui_components::SelectedLayer>,
) {
    // Check if path-based paint tool is active
    let current_tool = active_tool_query.iter().next().map(|t| t.tool_type).unwrap_or(ToolType::Brush);
    if !matches!(current_tool, ToolType::PathBrush | ToolType::PathEraser) {
        return;
    }

    // Handle mouse button release - end painting
    if mouse_buttons.just_released(MouseButton::Left) {
        if path_state.is_painting {
            path_state.is_painting = false;
            path_state.last_canvas_pos = None;
            let brush = brushes.iter().next().cloned().unwrap_or_default();
            if !brush.wet_on_wet {
                path_state.clear_mask();
            }
            if let Some(snapshot) = path_state.pre_stroke_snapshot.take() {
                undo_stack.push_undo(snapshot);
            }
        }
    }

    // Get cursor screen position
    let Ok(window) = windows.single() else { return };
    let Some(cursor_screen_pos) = window.cursor_position() else { return };

    // Block painting if cursor is over any interactive UI element
    if !path_state.is_painting {
        let cursor_over_ui = ui_interactions.iter().any(|interaction| {
            matches!(interaction, Interaction::Hovered | Interaction::Pressed)
        });
        if cursor_over_ui {
            return;
        }
    }

    // Convert screen position to canvas coordinates
    let Ok((camera, camera_transform)) = camera_query.single() else { return };
    let Some(canvas_pos) = canvas_transform.screen_to_canvas(cursor_screen_pos, camera, camera_transform) else {
        return;
    };

    // Need left mouse button pressed to paint
    if !mouse_buttons.pressed(MouseButton::Left) && !mouse_buttons.just_pressed(MouseButton::Left) {
        return;
    }

    let mut brush = brushes.iter().next().cloned().unwrap_or_default();
    let paint_color = if current_tool == ToolType::PathEraser {
        [255, 255, 255, 255]
    } else {
        brush.color
    };

    // Adjust brush size based on zoom - when zoomed in, paint fewer canvas pixels
    // so the brush appears the same size on screen
    let zoom = canvas_transform.zoom.max(0.1);
    brush.size = brush.size / zoom;

    // Get previous position for path interpolation
    let prev_pos = path_state.last_canvas_pos.unwrap_or(canvas_pos);

    // Paint only on the selected layer (not all layers)
    let target_entity = selected_layer.entity;
    let Some(target) = target_entity else {
        if mouse_buttons.just_pressed(MouseButton::Left) {
            toast_queue.warning("No layer selected!");
        }
        return;
    };

    let Ok((entity, _layer_ecs, mut buffer)) = ecs_layers.get_mut(target) else {
        if mouse_buttons.just_pressed(MouseButton::Left) {
            toast_queue.warning("Selected layer not found!");
        }
        return;
    };

    // Capture undo snapshot at start of stroke
    if mouse_buttons.just_pressed(MouseButton::Left) {
        path_state.is_painting = true;
        path_state.pre_stroke_snapshot = Some(ImageSnapshot {
            data: buffer.data.clone(),
            width: buffer.width,
            height: buffer.height,
            layer_entity: entity,
        });
    }

    let mut data: Vec<u8> = buffer.data.iter().cloned().collect();
    let mask = path_state.get_or_create_mask(buffer.width, buffer.height);

    // Calculate number of samples based on distance and spacing
    let distance = (canvas_pos - prev_pos).length();
    let step_size = (brush.size * brush.spacing).max(1.0);
    let num_samples = if distance < 0.001 {
        0 // Single stamp if not moving
    } else {
        ((distance / step_size).ceil() as u32).max(1)
    };

    for i in 0..=num_samples {
        let t = if num_samples == 0 { 0.0 } else { i as f32 / num_samples as f32 };
        let sample_pos = prev_pos.lerp(canvas_pos, t);

        paint_stamp_at_canvas_pos(
            sample_pos.x,
            sample_pos.y,
            &brush,
            paint_color,
            &mut buffer,
            &mut data,
            Some(mask),
        );
    }

    buffer.data = imbl::Vector::from(data);

    // Update last position for next frame
    path_state.last_canvas_pos = Some(canvas_pos);
}
