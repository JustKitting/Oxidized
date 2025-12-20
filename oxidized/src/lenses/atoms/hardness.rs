//! Hardness atom lens

use bevy::ecs::query::QueryData;
use oxidized_core::primitives::Hardness;
use oxidized_core::HasHardness;

/// Component wrapper for Hardness
#[derive(bevy::prelude::Component, Clone, Debug)]
pub struct HardnessComponent(pub Hardness);

impl Default for HardnessComponent {
    fn default() -> Self { Self(Hardness::new(1.0)) }
}

impl std::ops::Deref for HardnessComponent {
    type Target = Hardness;
    fn deref(&self) -> &Hardness { &self.0 }
}

impl std::ops::DerefMut for HardnessComponent {
    fn deref_mut(&mut self) -> &mut Hardness { &mut self.0 }
}

/// Lens for entities with a HardnessComponent
#[derive(QueryData)]
#[query_data(mutable)]
pub struct HardnessLens {
    pub hardness: &'static mut HardnessComponent,
}

impl<'w, 's> HasHardness for HardnessLensItem<'w, 's> {
    fn hardness(&self) -> f64 { self.hardness.0.value() }
    fn set_hardness(&mut self, h: f64) { self.hardness.0 = Hardness::new(h); }
}
