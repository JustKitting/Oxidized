//! Brush molecule lens
//!
//! Provides Accessor-based property access for Brush entities.
//! Uses the Algebra + Accessor system for type-safe operations.

use bevy::ecs::query::QueryData;
use oxidized_core::primitives::Shape;
use oxidized_core::actions::{HasShapeField};

use crate::components::Brush;

/// Lens for Brush entity - provides Accessor-based property access.
///
/// The Brush component wraps oxidized_core::Brush which implements
/// Accessor traits for Width, Height, Opacity, Hardness, and Color channels.
#[derive(QueryData)]
#[query_data(mutable)]
pub struct BrushLens {
    pub brush: &'static mut Brush,
}

// Delegate Accessor traits to the inner core Brush.
// This enables UIAction implementations that use Accessor bounds.
oxidized_core::delegate_lens_accessor!(BrushLensItem => brush for oxidized_core::Brush {
    WidthProp => f32,
    HeightProp => f32,
    OpacityProp => f64,
    HardnessProp => f64,
    RedProp => f64,
    GreenProp => f64,
    BlueProp => f64,
    AlphaProp => f64,
});

// Implement HasShapeField for CycleShape action
impl<'w, 's> HasShapeField for BrushLensItem<'w, 's> {
    fn shape(&self) -> &Shape {
        &self.brush.shape
    }

    fn set_shape(&mut self, s: Shape) {
        self.brush.shape = s;
    }
}
