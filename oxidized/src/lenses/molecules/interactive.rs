//! Interactive molecule lens
//!
//! Provides trait-based access to interactive UI elements.
//! Any entity with bounds and interaction state can use this lens.

use bevy::ecs::query::QueryData;
use bevy::prelude::GlobalTransform;
use oxidized_core::InteractionState;

use crate::toml_ui::{UiInteractionState, ShapeSize};

/// Lens for interactive UI elements.
///
/// Queries entities with bounds (ShapeSize) and interaction state.
/// Used by the interaction driver to update hover/press state.
#[derive(QueryData)]
#[query_data(mutable)]
pub struct InteractiveLens {
    pub transform: &'static GlobalTransform,
    pub size: &'static ShapeSize,
    pub state: &'static mut UiInteractionState,
}

impl InteractiveLensItem<'_, '_> {
    /// Check if a point (in world coordinates) is within this element's bounds
    pub fn contains_point(&self, x: f32, y: f32) -> bool {
        let pos = self.transform.translation();
        let half_w = self.size.width / 2.0;
        let half_h = self.size.height / 2.0;

        x >= pos.x - half_w
            && x <= pos.x + half_w
            && y >= pos.y - half_h
            && y <= pos.y + half_h
    }

    /// Update interaction state based on cursor position and press state
    pub fn update_interaction(&mut self, cursor_x: f32, cursor_y: f32, is_pressed: bool) {
        let in_bounds = self.contains_point(cursor_x, cursor_y);
        let new_state = InteractionState::compute(in_bounds, is_pressed);

        if self.state.0 != new_state {
            self.state.0 = new_state;
        }
    }
}
