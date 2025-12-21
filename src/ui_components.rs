// UI resources for Oxidized

use bevy::prelude::*;
use imbl::Vector;

/// Resource to track selected layer
#[derive(Resource, Default)]
pub struct SelectedLayer {
    pub entity: Option<Entity>,
}


/// Image buffer snapshot for painting undo/redo
/// Uses imbl::Vector which provides structural sharing for memory efficiency
#[derive(Clone)]
pub struct ImageSnapshot {
    pub data: Vector<u8>,
    pub width: u32,
    pub height: u32,
    pub layer_entity: Entity,
}

/// Resource for tracking image buffer changes (painting undo/redo)
#[derive(Resource, Default)]
pub struct ImageUndoStack {
    pub undo_stack: Vec<ImageSnapshot>,
    pub redo_stack: Vec<ImageSnapshot>,
    pub max_history_size: usize,
}

impl ImageUndoStack {
    pub fn new() -> Self {
        ImageUndoStack {
            undo_stack: Vec::new(),
            redo_stack: Vec::new(),
            max_history_size: 30,
        }
    }

    pub fn push_undo(&mut self, snapshot: ImageSnapshot) {
        self.redo_stack.clear();
        self.undo_stack.push(snapshot);

        while self.undo_stack.len() > self.max_history_size {
            self.undo_stack.remove(0);
        }
    }

    pub fn undo(&mut self) -> Option<ImageSnapshot> {
        self.undo_stack.pop()
    }

    pub fn redo(&mut self) -> Option<ImageSnapshot> {
        self.redo_stack.pop()
    }

    pub fn push_redo(&mut self, snapshot: ImageSnapshot) {
        self.redo_stack.push(snapshot);
    }

    pub fn can_undo(&self) -> bool {
        !self.undo_stack.is_empty()
    }

    pub fn can_redo(&self) -> bool {
        !self.redo_stack.is_empty()
    }
}

/// Resource for color history
#[derive(Resource)]
pub struct ColorHistory {
    pub colors: Vec<[u8; 4]>,
    pub max_colors: usize,
}

impl Default for ColorHistory {
    fn default() -> Self {
        ColorHistory {
            colors: vec![[0, 0, 0, 255]], // Start with black (default brush color)
            max_colors: 8,
        }
    }
}

impl ColorHistory {
    /// Add a color to the history (at the front)
    /// If the color already exists, move it to the front
    /// If at max capacity, remove the oldest color
    pub fn add_color(&mut self, color: [u8; 4]) {
        // Remove if already exists (we'll re-add at front)
        if let Some(pos) = self.colors.iter().position(|c| *c == color) {
            self.colors.remove(pos);
        }

        // Add to front
        self.colors.insert(0, color);

        // Trim to max size
        if self.colors.len() > self.max_colors {
            self.colors.truncate(self.max_colors);
        }
    }
}

/// Resource for grid and guides
#[derive(Resource)]
pub struct GridAndGuides {
    pub grid_enabled: bool,
    pub grid_size: f32,
    pub grid_color: [u8; 4],
    pub snap_to_grid: bool,
}

impl Default for GridAndGuides {
    fn default() -> Self {
        GridAndGuides {
            grid_enabled: false,
            grid_size: 50.0,
            grid_color: [128, 128, 128, 128],
            snap_to_grid: false,
        }
    }
}

/// Resource for color picker popup state
#[derive(Resource, Default)]
pub struct ColorPickerState {
    pub is_open: bool,
    pub hue: f32,        // 0.0 - 360.0
    pub saturation: f32, // 0.0 - 1.0
    pub value: f32,      // 0.0 - 1.0
    pub is_dragging_wheel: bool,
    pub is_dragging_value: bool,
}

impl ColorPickerState {
    pub fn from_rgb(r: u8, g: u8, b: u8) -> Self {
        let (h, s, v) = rgb_to_hsv(r, g, b);
        ColorPickerState {
            is_open: false,
            hue: h,
            saturation: s,
            value: v,
            is_dragging_wheel: false,
            is_dragging_value: false,
        }
    }

    pub fn to_rgb(&self) -> [u8; 4] {
        let (r, g, b) = hsv_to_rgb(self.hue, self.saturation, self.value);
        [r, g, b, 255]
    }
}

/// Convert RGB to HSV
pub fn rgb_to_hsv(r: u8, g: u8, b: u8) -> (f32, f32, f32) {
    let r = r as f32 / 255.0;
    let g = g as f32 / 255.0;
    let b = b as f32 / 255.0;

    let max = r.max(g).max(b);
    let min = r.min(g).min(b);
    let delta = max - min;

    let h = if delta == 0.0 {
        0.0
    } else if max == r {
        60.0 * (((g - b) / delta) % 6.0)
    } else if max == g {
        60.0 * (((b - r) / delta) + 2.0)
    } else {
        60.0 * (((r - g) / delta) + 4.0)
    };

    let h = if h < 0.0 { h + 360.0 } else { h };

    let s = if max == 0.0 { 0.0 } else { delta / max };
    let v = max;

    (h, s, v)
}

/// Convert HSV to RGB
pub fn hsv_to_rgb(h: f32, s: f32, v: f32) -> (u8, u8, u8) {
    let c = v * s;
    let h_prime = h / 60.0;
    let x = c * (1.0 - ((h_prime % 2.0) - 1.0).abs());
    let m = v - c;

    let (r, g, b) = if h_prime < 1.0 {
        (c, x, 0.0)
    } else if h_prime < 2.0 {
        (x, c, 0.0)
    } else if h_prime < 3.0 {
        (0.0, c, x)
    } else if h_prime < 4.0 {
        (0.0, x, c)
    } else if h_prime < 5.0 {
        (x, 0.0, c)
    } else {
        (c, 0.0, x)
    };

    (
        ((r + m) * 255.0) as u8,
        ((g + m) * 255.0) as u8,
        ((b + m) * 255.0) as u8,
    )
}

// ============================================================================
// TOAST NOTIFICATION SYSTEM
// ============================================================================

/// Message severity level for toast notifications
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ToastLevel {
    #[default]
    Info,
    Warning,
    Error,
    Debug,
}

impl ToastLevel {
    /// Get background color for this toast level
    pub fn background_color(&self) -> Color {
        match self {
            ToastLevel::Info => Color::srgba(0.2, 0.4, 0.6, 0.95),    // Blue
            ToastLevel::Warning => Color::srgba(0.7, 0.5, 0.1, 0.95), // Orange
            ToastLevel::Error => Color::srgba(0.7, 0.2, 0.2, 0.95),   // Red
            ToastLevel::Debug => Color::srgba(0.4, 0.4, 0.4, 0.95),   // Gray
        }
    }

    /// Get icon/prefix text for this toast level
    pub fn icon(&self) -> &'static str {
        match self {
            ToastLevel::Info => "[i]",
            ToastLevel::Warning => "[!]",
            ToastLevel::Error => "[X]",
            ToastLevel::Debug => "[D]",
        }
    }

    /// Get text color for this toast level
    pub fn text_color(&self) -> Color {
        Color::WHITE
    }

    /// Get default duration in seconds for this toast level
    pub fn default_duration(&self) -> f32 {
        match self {
            ToastLevel::Info => 3.0,
            ToastLevel::Warning => 5.0,
            ToastLevel::Error => 7.0,
            ToastLevel::Debug => 2.0,
        }
    }
}

/// A single toast notification
#[derive(Clone, Debug)]
pub struct Toast {
    pub message: String,
    pub level: ToastLevel,
    pub duration_secs: f32,
    pub created_at: f32,
}

impl Toast {
    pub fn new(message: impl Into<String>, level: ToastLevel) -> Self {
        Toast {
            message: message.into(),
            duration_secs: level.default_duration(),
            level,
            created_at: 0.0, // Will be set when spawned
        }
    }

    pub fn with_duration(mut self, duration_secs: f32) -> Self {
        self.duration_secs = duration_secs;
        self
    }

    /// Check if this toast has expired
    pub fn is_expired(&self, current_time: f32) -> bool {
        current_time - self.created_at >= self.duration_secs
    }
}

/// Resource for managing the toast queue
#[derive(Resource)]
pub struct ToastQueue {
    /// Pending toasts to be displayed
    pub pending: Vec<Toast>,
    /// Maximum number of visible toasts at once
    pub max_visible: usize,
}

impl Default for ToastQueue {
    fn default() -> Self {
        ToastQueue {
            pending: Vec::new(),
            max_visible: 5,
        }
    }
}

impl ToastQueue {
    pub fn new() -> Self {
        Self::default()
    }

    /// Add a toast to the queue
    pub fn push(&mut self, toast: Toast) {
        self.pending.push(toast);
    }

    /// Convenience method for info toasts
    pub fn info(&mut self, message: impl Into<String>) {
        self.push(Toast::new(message, ToastLevel::Info));
    }

    /// Convenience method for warning toasts
    pub fn warning(&mut self, message: impl Into<String>) {
        self.push(Toast::new(message, ToastLevel::Warning));
    }

    /// Convenience method for error toasts
    pub fn error(&mut self, message: impl Into<String>) {
        self.push(Toast::new(message, ToastLevel::Error));
    }

    /// Convenience method for debug toasts
    pub fn debug(&mut self, message: impl Into<String>) {
        self.push(Toast::new(message, ToastLevel::Debug));
    }
}

/// Message event to trigger a toast notification
/// Use with MessageWriter<ToastEvent> to send from any system
#[derive(Clone, Debug, bevy::ecs::message::Message)]
pub struct ToastEvent {
    pub message: String,
    pub level: ToastLevel,
    pub duration_secs: Option<f32>,
}

impl ToastEvent {
    pub fn info(message: impl Into<String>) -> Self {
        ToastEvent {
            message: message.into(),
            level: ToastLevel::Info,
            duration_secs: None,
        }
    }

    pub fn warning(message: impl Into<String>) -> Self {
        ToastEvent {
            message: message.into(),
            level: ToastLevel::Warning,
            duration_secs: None,
        }
    }

    pub fn error(message: impl Into<String>) -> Self {
        ToastEvent {
            message: message.into(),
            level: ToastLevel::Error,
            duration_secs: None,
        }
    }

    pub fn debug(message: impl Into<String>) -> Self {
        ToastEvent {
            message: message.into(),
            level: ToastLevel::Debug,
            duration_secs: None,
        }
    }
}
