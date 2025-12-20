//! Color atom lens

use bevy::ecs::query::QueryData;
use oxidized_core::primitives::Color;
use oxidized_core::HasColor;

/// Component wrapper for Color
#[derive(bevy::prelude::Component, Clone, Debug)]
pub struct ColorComponent(pub Color);

impl Default for ColorComponent {
    fn default() -> Self { Self(Color::BLACK) }
}

impl std::ops::Deref for ColorComponent {
    type Target = Color;
    fn deref(&self) -> &Color { &self.0 }
}

impl std::ops::DerefMut for ColorComponent {
    fn deref_mut(&mut self) -> &mut Color { &mut self.0 }
}

/// Lens for entities with a ColorComponent
#[derive(QueryData)]
#[query_data(mutable)]
pub struct ColorLens {
    pub color: &'static mut ColorComponent,
}

impl<'w, 's> HasColor for ColorLensItem<'w, 's> {
    fn color(&self) -> Color { self.color.0 }
    fn set_color(&mut self, c: Color) { self.color.0 = c; }
}
