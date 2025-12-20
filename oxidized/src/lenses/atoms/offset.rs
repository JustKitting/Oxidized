//! Offset/Pan atom lens

use bevy::ecs::query::QueryData;
use oxidized_core::primitives::Offset;
use oxidized_core::HasOffset;

/// Component wrapper for Offset (pan position)
#[derive(bevy::prelude::Component, Clone, Debug, Default)]
pub struct OffsetComponent(pub Offset);

impl std::ops::Deref for OffsetComponent {
    type Target = Offset;
    fn deref(&self) -> &Offset { &self.0 }
}

impl std::ops::DerefMut for OffsetComponent {
    fn deref_mut(&mut self) -> &mut Offset { &mut self.0 }
}

/// Lens for entities with an OffsetComponent
#[derive(QueryData)]
#[query_data(mutable)]
pub struct OffsetLens {
    pub offset: &'static mut OffsetComponent,
}

impl<'w, 's> HasOffset for OffsetLensItem<'w, 's> {
    fn offset_x(&self) -> f64 { self.offset.0.x }
    fn offset_y(&self) -> f64 { self.offset.0.y }
    fn set_offset_x(&mut self, x: f64) { self.offset.0.x = x; }
    fn set_offset_y(&mut self, y: f64) { self.offset.0.y = y; }
}
