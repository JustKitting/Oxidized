//! Opacity atom lens

use bevy::ecs::query::QueryData;
use oxidized_core::primitives::Opacity;
use oxidized_core::HasOpacity;

/// Component wrapper for Opacity
#[derive(bevy::prelude::Component, Clone, Debug, Default)]
pub struct OpacityComponent(pub Opacity);

impl std::ops::Deref for OpacityComponent {
    type Target = Opacity;
    fn deref(&self) -> &Opacity { &self.0 }
}

impl std::ops::DerefMut for OpacityComponent {
    fn deref_mut(&mut self) -> &mut Opacity { &mut self.0 }
}

/// Lens for entities with an OpacityComponent
#[derive(QueryData)]
#[query_data(mutable)]
pub struct OpacityLens {
    pub opacity: &'static mut OpacityComponent,
}

impl<'w, 's> HasOpacity for OpacityLensItem<'w, 's> {
    fn opacity(&self) -> f64 { self.opacity.0.value() }
    fn set_opacity(&mut self, o: f64) { self.opacity.0 = Opacity::new(o); }
}
