//! Rotation/Angle atom lens

use bevy::ecs::query::QueryData;
use oxidized_core::primitives::Angle;
use oxidized_core::HasRotation;

/// Component wrapper for Angle (rotation)
#[derive(bevy::prelude::Component, Clone, Debug, Default)]
pub struct AngleComponent(pub Angle);

impl std::ops::Deref for AngleComponent {
    type Target = Angle;
    fn deref(&self) -> &Angle { &self.0 }
}

impl std::ops::DerefMut for AngleComponent {
    fn deref_mut(&mut self) -> &mut Angle { &mut self.0 }
}

/// Lens for entities with an AngleComponent
#[derive(QueryData)]
#[query_data(mutable)]
pub struct RotationLens {
    pub angle: &'static mut AngleComponent,
}

impl<'w, 's> HasRotation for RotationLensItem<'w, 's> {
    fn rotation_degrees(&self) -> f64 { self.angle.0.degrees() }
    fn rotation_radians(&self) -> f64 { self.angle.0.radians() }
    fn set_rotation_degrees(&mut self, deg: f64) { self.angle.0 = Angle::from_degrees(deg); }
    fn set_rotation_radians(&mut self, rad: f64) { self.angle.0 = Angle::new(rad); }
}
