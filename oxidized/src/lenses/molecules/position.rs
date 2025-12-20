//! Position molecule lens

use bevy::ecs::query::QueryData;
use bevy::prelude::Transform;
use oxidized_core::{HasConstrainedPosition, PositionConstraint};

use crate::toml_ui::UiPositionConstraint;

/// Lens for UI elements with position constraints.
///
/// Provides trait-based access to position constraint and transform.
/// Used by the position resolution driver system.
#[derive(QueryData)]
#[query_data(mutable)]
pub struct PositionLens {
    pub constraint: &'static UiPositionConstraint,
    pub transform: &'static mut Transform,
}

impl HasConstrainedPosition for PositionLensItem<'_, '_> {
    fn position_constraint(&self) -> &PositionConstraint {
        &self.constraint.0
    }

    fn set_position_constraint(&mut self, _c: PositionConstraint) {
        // Constraint is read-only through the lens (defined in TOML)
        // To change it, modify the component directly
    }
}

impl PositionLensItem<'_, '_> {
    /// Apply the resolved position to the transform
    ///
    /// Converts from screen coordinates (origin top-left, Y-down) to
    /// Bevy world coordinates (origin center, Y-up).
    pub fn apply_position(&mut self, container_width: f32, container_height: f32) {
        let (screen_x, screen_y) = self.resolved_position(container_width, container_height);

        // Convert from screen coords to world coords:
        // Screen: origin at top-left, Y increases downward
        // World: origin at center, Y increases upward
        let world_x = screen_x - container_width / 2.0;
        let world_y = container_height / 2.0 - screen_y;

        self.transform.translation.x = world_x;
        self.transform.translation.y = world_y;
    }
}
