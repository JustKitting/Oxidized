//! Pointer molecule lens
//!
//! Provides Accessor-based access to pointer position and state.

use bevy::ecs::query::QueryData;

use crate::components::Pointer;

/// Lens for pointer entities.
///
/// Provides access to pointer position and pressed state via Accessors.
/// Uses standard OffsetX/OffsetY for position, PressedProp for button state.
#[derive(QueryData)]
#[query_data(mutable)]
pub struct PointerLens {
    pub pointer: &'static mut Pointer,
}

// Delegate Accessors to the inner Pointer type
oxidized_core::delegate_lens_accessor!(PointerLensItem => pointer for oxidized_core::Pointer {
    OffsetXProp => f64,
    OffsetYProp => f64,
    PressedProp => bool,
});
