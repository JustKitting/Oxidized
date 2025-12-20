//! Canvas molecule lens
//!
//! Provides Accessor-based property access for Canvas entities.
//! Uses the Algebra + Accessor system for type-safe operations.

use bevy::ecs::query::QueryData;

use crate::components::Canvas;

/// Lens for Canvas entity - provides Accessor-based property access.
///
/// The Canvas component wraps oxidized_core::Canvas which implements
/// Accessor traits for Width, Height, Rotation, OffsetX, OffsetY.
///
/// Note: Zoom is handled via ScaleBy action which multiplies width/height.
#[derive(QueryData)]
#[query_data(mutable)]
pub struct CanvasLens {
    pub canvas: &'static mut Canvas,
}

// Delegate Accessor traits to the inner core Canvas.
// This enables UIAction implementations that use Accessor bounds.
oxidized_core::delegate_lens_accessor!(CanvasLensItem => canvas for oxidized_core::Canvas {
    WidthProp => f32,
    HeightProp => f32,
    RotationProp => f64,
    OffsetXProp => f64,
    OffsetYProp => f64,
});
