//! AdjointType - Bidirectional ECS↔Core conversion trait
//!
//! Provides the trait definition that the derive macro implements.

/// Marker trait for types that can cross the ECS↔Core boundary.
///
/// For newtype wrappers (struct Foo(CoreType)), use `#[derive(AdjointType)]`.
#[allow(dead_code)]
pub trait AdjointType: Clone + Sized {
    /// The ECS component/resource type that wraps this core type
    type EcsWrapper;

    /// Extract core type from ECS wrapper
    fn from_ecs(wrapper: &Self::EcsWrapper) -> Self;

    /// Convert core type to ECS wrapper
    fn to_ecs(self) -> Self::EcsWrapper;
}
