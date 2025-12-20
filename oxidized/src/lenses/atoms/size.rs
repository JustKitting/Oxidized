//! Size atom lens

use bevy::ecs::query::QueryData;
use oxidized_core::primitives::Size;
use oxidized_core::HasSize;

/// Component wrapper for Size (when stored as its own component)
#[derive(bevy::prelude::Component, Clone, Debug, Default)]
pub struct SizeComponent(pub Size);

impl std::ops::Deref for SizeComponent {
    type Target = Size;
    fn deref(&self) -> &Size { &self.0 }
}

impl std::ops::DerefMut for SizeComponent {
    fn deref_mut(&mut self) -> &mut Size { &mut self.0 }
}

/// Lens for entities with a SizeComponent
#[derive(QueryData)]
#[query_data(mutable)]
pub struct SizeLens {
    pub size: &'static mut SizeComponent,
}

impl<'w, 's> HasSize for SizeLensItem<'w, 's> {
    fn width(&self) -> f32 { self.size.0.width }
    fn height(&self) -> f32 { self.size.0.height }
    fn set_width(&mut self, w: f32) { self.size.0.width = w; }
    fn set_height(&mut self, h: f32) { self.size.0.height = h; }
}
