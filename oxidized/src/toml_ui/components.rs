//! ECS Components for TOML UI system

use bevy::prelude::*;
use oxidized_core::{Path, Gradient, PositionConstraint, InteractionState};

// =============================================================================
// Components for styled buttons
// =============================================================================

/// Marker component for TOML-loaded UI roots
#[derive(Component)]
pub struct TomlUiRoot;

/// Component storing the Path for a button's shape (for mesh rendering)
#[derive(Component)]
pub struct ShapePath(pub Path);

/// Component storing the size of a shape button
#[derive(Component)]
pub struct ShapeSize {
    pub width: f32,
    pub height: f32,
}

/// Component wrapper for PositionConstraint from core
#[derive(Component, Debug, Clone, Default)]
pub struct UiPositionConstraint(pub PositionConstraint);

/// Colors for different button states
#[derive(Component)]
pub struct ShapeButtonColors {
    pub normal: Color,
    pub hovered: Color,
    pub pressed: Color,
}

/// Current interaction state of a UI element (wrapper for core InteractionState)
#[derive(Component, Default, Clone, Copy, PartialEq, Eq, Deref, DerefMut)]
pub struct UiInteractionState(pub InteractionState);

/// Marker for buttons that need their mesh spawned
#[derive(Component)]
pub struct NeedsMeshSpawn;

/// Reference to the mesh entity for a shape button
#[derive(Component)]
pub struct ShapeMeshEntity(pub Entity);

/// Button label text
#[derive(Component)]
pub struct ButtonLabel(pub String);

/// Text style for button label
#[derive(Component)]
pub struct ButtonTextStyle {
    pub font_size: f32,
    pub color: Color,
}

/// Reference to the text entity for a shape button (used during mesh spawning)
#[derive(Component)]
#[allow(dead_code)]
pub struct ButtonTextEntity(pub Entity);

/// Component to request loading a TOML UI file
#[derive(Component)]
pub struct LoadTomlUi {
    pub path: String,
}

/// Marker for mesh entities that are part of shape buttons
#[derive(Component)]
pub struct ShapeButtonMesh;

/// Container marker (groups children, position defined in TOML)
#[derive(Component)]
pub struct UiContainer;

// =============================================================================
// Gradient Widget Components
// =============================================================================

/// Marker for gradient mesh widgets
#[derive(Component)]
#[allow(dead_code)]
pub struct GradientWidget {
    pub gradient_type: String,
}

/// Marker component for gradient widgets needing mesh spawn
#[derive(Component)]
pub struct NeedsGradientMeshSpawn {
    pub width: f32,
    pub height: f32,
    pub gradient: Gradient,
}

/// Marker component for hue ring widgets needing mesh spawn
#[derive(Component)]
pub struct NeedsHueRingMeshSpawn {
    pub inner_radius: f32,
    pub outer_radius: f32,
}

/// Marker component for SV picker widgets needing mesh spawn
#[derive(Component)]
pub struct NeedsSVPickerMeshSpawn {
    pub width: f32,
    pub height: f32,
    pub hue: f32,
}

