//! Pure painting router functions.
//!
//! These are called by ECS thunks to handle painting logic without Bevy dependencies.

use super::{Brush, Stroke, StrokePoint};
use crate::image::ImageBuffer;
use crate::primitives::Color;

/// Coordinate conversion context for painting
#[derive(Debug, Clone, Copy)]
pub struct PaintingCoords {
    pub canvas_top_left_x: f32,
    pub canvas_top_left_y: f32,
    pub canvas_width: f32,
    pub canvas_height: f32,
    pub buffer_width: u32,
    pub buffer_height: u32,
}

/// Convert screen coordinates to world coordinates for painting.
/// Returns None if cursor is outside the canvas bounds.
///
/// World coordinates: (0,0) at center, +Y is up
/// Screen coordinates: (0,0) at top-left, +Y is down
pub fn screen_to_world(
    screen_x: f32,
    screen_y: f32,
    coords: &PaintingCoords,
) -> Option<(f32, f32)> {
    // Check if cursor is within canvas bounds
    let cursor_relative_x = screen_x - coords.canvas_top_left_x;
    let cursor_relative_y = screen_y - coords.canvas_top_left_y;

    if cursor_relative_x < 0.0 || cursor_relative_x >= coords.canvas_width
        || cursor_relative_y < 0.0 || cursor_relative_y >= coords.canvas_height
    {
        return None; // Cursor is outside canvas
    }

    // Convert canvas-relative coords to normalized (0.0 to 1.0)
    let norm_x = cursor_relative_x / coords.canvas_width;
    let norm_y = cursor_relative_y / coords.canvas_height;

    // Convert to buffer pixel coordinates
    let pixel_x = norm_x * coords.buffer_width as f32;
    let pixel_y = norm_y * coords.buffer_height as f32;

    // Convert to world coordinates (centered at 0,0)
    // World: (0,0) at center, +Y is up
    // Pixel: (0,0) at top-left, +Y is down
    let world_x = pixel_x - (coords.buffer_width as f32 / 2.0);
    let world_y = (coords.buffer_height as f32 / 2.0) - pixel_y;

    Some((world_x, world_y))
}

/// State for tracking an ongoing stroke
#[derive(Debug, Clone)]
pub struct StrokeState {
    pub current_stroke: Option<Stroke>,
    pub last_position: (f32, f32),
}

impl StrokeState {
    pub fn new() -> Self {
        Self {
            current_stroke: None,
            last_position: (0.0, 0.0),
        }
    }

    pub fn is_painting(&self) -> bool {
        self.current_stroke.is_some()
    }
}

impl Default for StrokeState {
    fn default() -> Self {
        Self::new()
    }
}

/// Output from stroke update operations
#[derive(Debug)]
pub struct StrokeUpdateOutput {
    pub state: StrokeState,
    pub completed_stroke: Option<Stroke>,
}

/// Start a new stroke
pub fn start_stroke(
    mut state: StrokeState,
    brush: Brush,
    world_x: f32,
    world_y: f32,
    layer_index: usize,
) -> StrokeState {
    let point = StrokePoint::new(world_x, world_y);
    state.current_stroke = Some(Stroke::new(brush, layer_index).with_point(point));
    state.last_position = (world_x, world_y);
    state
}

/// Continue a stroke by adding a new point
pub fn continue_stroke(
    mut state: StrokeState,
    world_x: f32,
    world_y: f32,
    brush_spacing: f32,
) -> StrokeState {
    if let Some(ref stroke) = state.current_stroke {
        let (last_x, last_y) = state.last_position;
        let dx = world_x - last_x;
        let dy = world_y - last_y;
        let distance = (dx * dx + dy * dy).sqrt();

        // Only add point if we've moved enough (brush spacing)
        if distance >= brush_spacing {
            let point = StrokePoint::new(world_x, world_y).with_velocity(distance);
            state.current_stroke = Some(stroke.clone().with_point(point));
            state.last_position = (world_x, world_y);
        }
    }
    state
}

/// Update cursor position when not painting (for tracking start position)
pub fn update_cursor_position(mut state: StrokeState, world_x: f32, world_y: f32) -> StrokeState {
    if !state.is_painting() {
        state.last_position = (world_x, world_y);
    }
    state
}

/// Finish the current stroke, returning it if it has points
pub fn finish_stroke(
    mut state: StrokeState,
    final_x: Option<f32>,
    final_y: Option<f32>,
) -> StrokeUpdateOutput {
    let mut completed_stroke = None;

    if let Some(ref stroke) = state.current_stroke {
        let mut final_stroke = stroke.clone();

        // Add final point if provided and we've moved
        if let (Some(x), Some(y)) = (final_x, final_y) {
            let (last_x, last_y) = state.last_position;
            let dx = x - last_x;
            let dy = y - last_y;
            let distance = (dx * dx + dy * dy).sqrt();

            if distance > 0.1 {
                let point = StrokePoint::new(x, y).with_velocity(distance);
                final_stroke = final_stroke.with_point(point);
            }
        }

        if !final_stroke.is_empty() {
            completed_stroke = Some(final_stroke);
        }
    }

    state.current_stroke = None;
    StrokeUpdateOutput {
        state,
        completed_stroke,
    }
}

/// Apply a stroke to a buffer - optimized version that converts Vector to Vec once
pub fn apply_stroke_optimized(buffer: &ImageBuffer, stroke: &Stroke, is_eraser: bool) -> ImageBuffer {
    if stroke.points.is_empty() {
        return buffer.clone();
    }

    // Convert to mutable Vec once
    let mut data: Vec<u8> = buffer.data.iter().cloned().collect();
    let width = buffer.width;
    let height = buffer.height;

    // Determine if we're using eraser mode
    let effective_brush = if is_eraser {
        let mut eraser_brush = stroke.brush.clone();
        eraser_brush.color = Color::TRANSPARENT;
        eraser_brush
    } else {
        stroke.brush.clone()
    };

    // If only one point, just draw it
    if stroke.points.len() == 1 {
        apply_brush_at_point_to_vec(&mut data, width, height, &effective_brush, &stroke.points[0], is_eraser);
    } else {
        // Interpolate between consecutive points for smooth lines
        for i in 0..stroke.points.len() - 1 {
            let p1 = &stroke.points[i];
            let p2 = &stroke.points[i + 1];

            let dx = p2.x() - p1.x();
            let dy = p2.y() - p1.y();
            let distance = (dx * dx + dy * dy).sqrt();

            // Calculate number of steps based on brush size
            let step_size = effective_brush.size.width.max(1.0) * 0.25;
            let steps = (distance / step_size).ceil() as usize;
            let steps = steps.max(1);

            for step in 0..=steps {
                let t = step as f32 / steps as f32;
                let interpolated_point = StrokePoint::new(p1.x() + dx * t, p1.y() + dy * t)
                    .with_pressure(p1.pressure.value() + (p2.pressure.value() - p1.pressure.value()) * t as f64)
                    .with_velocity(p1.velocity + (p2.velocity - p1.velocity) * t);

                apply_brush_at_point_to_vec(&mut data, width, height, &effective_brush, &interpolated_point, is_eraser);
            }
        }
    }

    // Convert back to immutable Vector
    ImageBuffer {
        width: buffer.width,
        height: buffer.height,
        channels: buffer.channels,
        data: imbl::Vector::from(data),
    }
}

/// Apply brush at a single point to a mutable Vec (optimized for repeated application)
fn apply_brush_at_point_to_vec(
    data: &mut Vec<u8>,
    width: u32,
    height: u32,
    brush: &Brush,
    point: &StrokePoint,
    is_eraser: bool,
) {
    let radius = brush.size.width / 2.0;

    // Convert world coordinates to pixel coordinates
    // World: (0,0) at center, +Y is up
    // Pixel: (0,0) at top-left, +Y is down
    let pixel_x = point.x() + (width as f32 / 2.0);
    let pixel_y = (height as f32 / 2.0) - point.y();

    // Calculate bounds with clamping
    let x_start = (pixel_x - radius).max(0.0).floor() as u32;
    let x_end = (pixel_x + radius).ceil() as u32;
    let y_start = (pixel_y - radius).max(0.0).floor() as u32;
    let y_end = (pixel_y + radius).ceil() as u32;

    if is_eraser {
        // Eraser mode: reduce alpha
        for y in y_start..=y_end.min(height - 1) {
            for x in x_start..=x_end.min(width - 1) {
                let dx = x as f32 - pixel_x;
                let dy = y as f32 - pixel_y;
                let distance = (dx * dx + dy * dy).sqrt();

                if distance <= radius {
                    let intensity = super::calculate_brush_intensity(
                        distance,
                        radius,
                        brush.hardness.value() as f32,
                        point.pressure.value() as f32,
                    );
                    let pixel_index = ((y * width + x) * 4) as usize;

                    if pixel_index + 3 < data.len() {
                        let current_alpha = data[pixel_index + 3] as f32;
                        let new_alpha = (current_alpha * (1.0 - intensity)).max(0.0) as u8;
                        data[pixel_index + 3] = new_alpha;
                    }
                }
            }
        }
    } else {
        // Normal brush mode: blend color
        let brush_color = brush.color.to_rgba();

        for y in y_start..=y_end.min(height - 1) {
            for x in x_start..=x_end.min(width - 1) {
                let dx = x as f32 - pixel_x;
                let dy = y as f32 - pixel_y;
                let distance = (dx * dx + dy * dy).sqrt();

                if distance <= radius {
                    let intensity = super::calculate_brush_intensity(
                        distance,
                        radius,
                        brush.hardness.value() as f32,
                        point.pressure.value() as f32,
                    );
                    let pixel_index = ((y * width + x) * 4) as usize;

                    if pixel_index + 3 < data.len() {
                        // Apply brush color with intensity
                        data[pixel_index] = (data[pixel_index] as f32 * (1.0 - intensity)
                            + brush_color[0] as f32 * intensity) as u8;
                        data[pixel_index + 1] = (data[pixel_index + 1] as f32 * (1.0 - intensity)
                            + brush_color[1] as f32 * intensity) as u8;
                        data[pixel_index + 2] = (data[pixel_index + 2] as f32 * (1.0 - intensity)
                            + brush_color[2] as f32 * intensity) as u8;
                        data[pixel_index + 3] = (data[pixel_index + 3] as f32 * (1.0 - intensity)
                            + brush_color[3] as f32 * intensity) as u8;
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_screen_to_world() {
        let coords = PaintingCoords {
            canvas_top_left_x: 310.0,
            canvas_top_left_y: 0.0,
            canvas_width: 800.0,
            canvas_height: 600.0,
            buffer_width: 800,
            buffer_height: 600,
        };

        // Click at center of canvas should map to (0, 0) in world coords
        let result = screen_to_world(310.0 + 400.0, 300.0, &coords);
        assert!(result.is_some());
        let (x, y) = result.unwrap();
        assert!((x - 0.0).abs() < 1.0);
        assert!((y - 0.0).abs() < 1.0);

        // Click outside canvas should return None
        let result = screen_to_world(100.0, 100.0, &coords);
        assert!(result.is_none());
    }

    #[test]
    fn test_stroke_state() {
        let mut state = StrokeState::new();
        assert!(!state.is_painting());

        let brush = Brush::default();
        state = start_stroke(state, brush, 10.0, 10.0, 0);
        assert!(state.is_painting());

        let output = finish_stroke(state, None, None);
        assert!(!output.state.is_painting());
        assert!(output.completed_stroke.is_some());
    }

    #[test]
    fn test_continue_stroke() {
        let brush = Brush::default().with_spacing(0.25);
        let mut state = start_stroke(StrokeState::new(), brush.clone(), 0.0, 0.0, 0);

        // Move far enough to add a point
        state = continue_stroke(state, 10.0, 10.0, brush.size.width * 0.25);
        assert_eq!(state.current_stroke.as_ref().unwrap().points.len(), 2);

        // Move too little - should not add point
        state = continue_stroke(state, 10.1, 10.1, brush.size.width * 0.25);
        assert_eq!(state.current_stroke.as_ref().unwrap().points.len(), 2);
    }
}
