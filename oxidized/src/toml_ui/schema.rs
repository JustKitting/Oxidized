//! TOML Schema Types - Styles and Layout definitions

use serde::Deserialize;

// =============================================================================
// TOML Schema Types - Styles
// =============================================================================

/// Color definition in TOML
#[derive(Debug, Deserialize, Clone, Default)]
pub struct TomlColor {
    pub r: f32,
    pub g: f32,
    pub b: f32,
    #[serde(default = "default_alpha")]
    pub a: f32,
}

fn default_alpha() -> f32 { 1.0 }

impl TomlColor {
    pub fn to_bevy(&self) -> bevy::prelude::Color {
        bevy::prelude::Color::srgba(self.r, self.g, self.b, self.a)
    }
}


// =============================================================================
// TOML Schema Types - Layout
// =============================================================================

/// Raw TOML structure for a UI file
#[derive(Debug, Deserialize)]
pub struct TomlUiFile {
    #[serde(default)]
    pub widgets: Vec<TomlWidget>,
}

/// Position in TOML - supports px or percent
#[derive(Debug, Deserialize, Clone, Default)]
pub struct TomlPosition {
    #[serde(default)]
    pub x: Option<f32>,      // x in pixels
    #[serde(default)]
    pub y: Option<f32>,      // y in pixels
    #[serde(default)]
    pub x_percent: Option<f32>,  // x as percentage of window width
    #[serde(default)]
    pub y_percent: Option<f32>,  // y as percentage of window height
    #[serde(default)]
    pub anchor: Option<String>,  // "top_left", "center", etc.
}

/// Shape definition - common shapes or custom path
#[derive(Debug, Deserialize, Clone)]
#[serde(untagged)]
pub enum TomlShape {
    /// Named shape with optional parameters
    Named {
        #[serde(rename = "type")]
        shape_type: String,  // "rect", "rounded_rect", "circle", "ellipse", "polygon", "star", "pill"
        #[serde(default)]
        radius: Option<f32>,  // corner radius for rounded_rect, or main radius for circle/polygon
        #[serde(default)]
        sides: Option<u32>,   // for polygon
        #[serde(default)]
        inner_radius: Option<f32>,  // for star (ratio of outer)
    },
    /// Simple string shorthand: "rect", "circle", etc.
    Simple(String),
}

impl TomlShape {
    pub fn shape_type(&self) -> &str {
        match self {
            TomlShape::Named { shape_type, .. } => shape_type,
            TomlShape::Simple(s) => s,
        }
    }

    pub fn radius(&self) -> Option<f32> {
        match self {
            TomlShape::Named { radius, .. } => *radius,
            TomlShape::Simple(_) => None,
        }
    }

    pub fn sides(&self) -> Option<u32> {
        match self {
            TomlShape::Named { sides, .. } => *sides,
            TomlShape::Simple(_) => None,
        }
    }

    pub fn inner_radius(&self) -> Option<f32> {
        match self {
            TomlShape::Named { inner_radius, .. } => *inner_radius,
            TomlShape::Simple(_) => None,
        }
    }
}

/// A widget definition in TOML
///
/// Widgets are just entities with components. The TOML declares which
/// components to attach - there are no special "widget types".
#[derive(Debug, Deserialize, Clone)]
pub struct TomlWidget {
    // Shape component (optional - entities don't need to be visible)
    #[serde(default)]
    pub shape: Option<TomlShape>,

    // Size component
    #[serde(default)]
    pub width: Option<f32>,
    #[serde(default)]
    pub height: Option<f32>,

    // Position component
    #[serde(default)]
    pub position: Option<TomlPosition>,
    #[serde(default)]
    pub x: Option<f32>,
    #[serde(default)]
    pub y: Option<f32>,

    // Color component (fill color for shapes)
    #[serde(default)]
    pub color: Option<TomlColor>,
    #[serde(default)]
    pub hover_color: Option<TomlColor>,
    #[serde(default)]
    pub pressed_color: Option<TomlColor>,

    // Gradient component (alternative to solid color)
    #[serde(default)]
    pub gradient: Option<TomlGradient>,

    // Label/text component
    #[serde(default)]
    pub label: Option<String>,
    #[serde(default)]
    pub font_size: Option<f32>,
    #[serde(default)]
    pub text_color: Option<TomlColor>,

    // Action component (for interactive elements)
    #[serde(default)]
    pub action: Option<TomlAction>,

    // Children (for containers)
    #[serde(default)]
    pub children: Vec<TomlWidget>,

    // Container layout
    #[serde(default)]
    pub direction: Option<String>, // "row" or "column"
}

/// Gradient definition in TOML
#[derive(Debug, Deserialize, Clone)]
pub struct TomlGradient {
    #[serde(rename = "type")]
    pub gradient_type: String,  // "horizontal", "vertical", "radial", "hue_wheel", "sv"
    #[serde(default)]
    pub start_color: Option<TomlColor>,
    #[serde(default)]
    pub end_color: Option<TomlColor>,
    #[serde(default)]
    pub hue: Option<f32>,  // for sv picker
    #[serde(default)]
    pub inner_radius: Option<f32>,  // for hue ring
    #[serde(default)]
    pub outer_radius: Option<f32>,  // for hue ring
}

/// An action definition in TOML
#[derive(Debug, Deserialize, Clone)]
pub struct TomlAction {
    #[serde(rename = "type")]
    pub action_type: String,
    #[serde(default)]
    pub value: Option<toml::Value>,
    #[serde(flatten)]
    pub fields: std::collections::HashMap<String, toml::Value>,
}
