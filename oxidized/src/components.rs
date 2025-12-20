use bevy::prelude::*;

// Re-export AdjointType derive macro
pub use oxidized_macros::AdjointType as AdjointTypeDerive;

// =============================================================================
// Core ECS Components - wrappers around oxidized_core types
// =============================================================================

/// Brush ECS component - wraps the functional core Brush type.
///
/// Uses Deref/DerefMut to provide transparent access to the inner core type.
#[derive(Component, Clone, Debug, Deref, DerefMut, AdjointTypeDerive)]
pub struct Brush(pub oxidized_core::brush::Brush);

impl Default for Brush {
    fn default() -> Self {
        Self(oxidized_core::brush::Brush::default())
    }
}

impl From<oxidized_core::brush::Brush> for Brush {
    fn from(brush: oxidized_core::brush::Brush) -> Self {
        Self(brush)
    }
}

/// Canvas ECS component - wraps the functional core Canvas type.
///
/// Uses Deref/DerefMut for transparent access to canvas properties.
#[derive(Component, Clone, Debug, Deref, DerefMut, AdjointTypeDerive)]
pub struct Canvas(pub oxidized_core::Canvas);

impl Default for Canvas {
    fn default() -> Self {
        Self(oxidized_core::Canvas::default())
    }
}

/// Pointer ECS component - represents mouse/stylus/touch position.
///
/// Uses Deref/DerefMut for transparent access to pointer properties.
/// A single Pointer entity tracks the current pointing device state.
#[derive(Component, Clone, Debug, Deref, DerefMut, Default)]
pub struct Pointer(pub oxidized_core::Pointer);

impl Pointer {
    #[allow(dead_code)]
    pub fn new() -> Self {
        Self(oxidized_core::Pointer::new())
    }

    #[allow(dead_code)]
    pub fn at(x: f64, y: f64) -> Self {
        Self(oxidized_core::Pointer::at(x, y))
    }
}

/// Marker component for the primary pointer entity
#[derive(Component)]
#[allow(dead_code)]
pub struct PrimaryPointer;

/// Marker for the active/primary tool (brush, eraser, etc.)
#[derive(Component, Default)]
pub struct ActiveToolMarker;
