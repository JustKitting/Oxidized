//! UIAction - Declarative UI-to-Logic Binding via Algebra + Accessor
//!
//! This module provides type-safe ways to wire UI elements to data modifications
//! using the Algebra + Accessor system for simple operations and UIAction trait
//! for complex multi-step operations.
//!
//! # Architecture
//!
//! ```text
//! Simple Operations (Algebra):
//! ┌─────────────────┐     ┌──────────────┐     ┌─────────────────┐
//! │  Button Entity  │────▶│  Set<f32>    │────▶│  Accessor::map  │
//! │  + OpacityProp  │     │  Add, Mul    │     │  (type-safe)    │
//! └─────────────────┘     └──────────────┘     └─────────────────┘
//!
//! Complex Operations (UIAction):
//! ┌─────────────────┐     ┌──────────────┐     ┌─────────────────┐
//! │  Button Entity  │────▶│  CycleSize   │────▶│  Custom Logic   │
//! │  + UIAction     │     │  .apply()    │     │  using Accessor │
//! └─────────────────┘     └──────────────┘     └─────────────────┘
//! ```
//!
//! # Migration from Behaviors
//!
//! Old: `impl<T: HasOpacity> UIAction<T> for SetOpacity { target.set_opacity(v) }`
//! New: Use `Accessor<OpacityProp, L, f64>::map(lens, Set(v))` directly
//!
//! The Algebra system handles Set/Add/Mul/Toggle automatically for any property.
//! UIAction is only needed for complex logic (cycling, conditional changes, etc.)

use crate::accessor::{
    Accessor,
    WidthProp, HeightProp, OpacityProp, HardnessProp, RotationProp,
    OffsetXProp, OffsetYProp, VisibleProp, LockedProp,
    RedProp, GreenProp, BlueProp, AlphaProp,
};
use crate::algebra::{Set, Add, Mul, Toggle, AddClamped, MulClamped};
use crate::primitives::{Color, Shape};
use crate::BlendMode;

#[cfg(feature = "reflect")]
use bevy_reflect::Reflect;

// =============================================================================
// Core UIAction Trait (for complex operations only)
// =============================================================================

/// A UI action that performs complex logic on a target.
///
/// For simple Set/Add/Mul operations, use Accessor::map with Algebra directly.
/// UIAction is only needed when:
/// - Cycling through presets
/// - Conditional logic (if current > x, then...)
/// - Multi-property operations
/// - Custom business logic
pub trait UIAction<L> {
    /// Apply this action to the target lens
    fn apply(&self, target: &mut L);
}

// =============================================================================
// Size Actions (Complex - use cycling/scaling logic)
// =============================================================================

/// Scale width and height by a factor
#[derive(Clone, Debug)]
#[cfg_attr(feature = "reflect", derive(Reflect))]
pub struct ScaleBy(pub f32);

impl<L> UIAction<L> for ScaleBy
where
    L: Accessor<WidthProp, L, f32> + Accessor<HeightProp, L, f32>,
{
    fn apply(&self, target: &mut L) {
        <L as Accessor<WidthProp, L, f32>>::map(target, Mul(self.0));
        <L as Accessor<HeightProp, L, f32>>::map(target, Mul(self.0));
    }
}

/// Set square size (sets both width and height)
#[derive(Clone, Debug)]
#[cfg_attr(feature = "reflect", derive(Reflect))]
pub struct SetSize(pub f32);

impl<L> UIAction<L> for SetSize
where
    L: Accessor<WidthProp, L, f32> + Accessor<HeightProp, L, f32>,
{
    fn apply(&self, target: &mut L) {
        <L as Accessor<WidthProp, L, f32>>::map(target, Set(self.0));
        <L as Accessor<HeightProp, L, f32>>::map(target, Set(self.0));
    }
}

/// Set width and height independently
#[derive(Clone, Debug)]
#[cfg_attr(feature = "reflect", derive(Reflect))]
pub struct SetDimensions {
    pub width: f32,
    pub height: f32,
}

impl<L> UIAction<L> for SetDimensions
where
    L: Accessor<WidthProp, L, f32> + Accessor<HeightProp, L, f32>,
{
    fn apply(&self, target: &mut L) {
        <L as Accessor<WidthProp, L, f32>>::map(target, Set(self.width));
        <L as Accessor<HeightProp, L, f32>>::map(target, Set(self.height));
    }
}

/// Cycle through preset sizes
#[derive(Clone, Debug, Default)]
#[cfg_attr(feature = "reflect", derive(Reflect))]
pub struct CycleSize {
    pub presets: Vec<f32>,
}

impl CycleSize {
    pub fn new(presets: Vec<f32>) -> Self {
        Self { presets }
    }

    pub fn standard() -> Self {
        Self::new(vec![5.0, 10.0, 20.0, 30.0, 50.0, 100.0])
    }
}

impl<L> UIAction<L> for CycleSize
where
    L: Accessor<WidthProp, L, f32> + Accessor<HeightProp, L, f32>,
{
    fn apply(&self, target: &mut L) {
        if self.presets.is_empty() { return; }

        let current = <L as Accessor<WidthProp, L, f32>>::get(target) as i32;
        let next_idx = self.presets.iter()
            .position(|&p| p as i32 > current)
            .unwrap_or(0);

        let new_size = self.presets[next_idx];
        <L as Accessor<WidthProp, L, f32>>::map(target, Set(new_size));
        <L as Accessor<HeightProp, L, f32>>::map(target, Set(new_size));
    }
}

// =============================================================================
// Opacity Actions
// =============================================================================

/// Set absolute opacity
#[derive(Clone, Debug)]
#[cfg_attr(feature = "reflect", derive(Reflect))]
pub struct SetOpacity(pub f64);

impl<L> UIAction<L> for SetOpacity
where
    L: Accessor<OpacityProp, L, f64>,
{
    fn apply(&self, target: &mut L) {
        <L as Accessor<OpacityProp, L, f64>>::map(target, Set(self.0));
    }
}

/// Adjust opacity by delta (clamped to 0..1)
#[derive(Clone, Debug)]
#[cfg_attr(feature = "reflect", derive(Reflect))]
pub struct AdjustOpacity(pub f64);

impl<L> UIAction<L> for AdjustOpacity
where
    L: Accessor<OpacityProp, L, f64>,
{
    fn apply(&self, target: &mut L) {
        <L as Accessor<OpacityProp, L, f64>>::map(target, AddClamped {
            delta: self.0,
            min: 0.0,
            max: 1.0,
        });
    }
}

/// Fade by factor (multiply opacity)
#[derive(Clone, Debug)]
#[cfg_attr(feature = "reflect", derive(Reflect))]
pub struct FadeBy(pub f64);

impl<L> UIAction<L> for FadeBy
where
    L: Accessor<OpacityProp, L, f64>,
{
    fn apply(&self, target: &mut L) {
        <L as Accessor<OpacityProp, L, f64>>::map(target, MulClamped {
            factor: self.0,
            min: 0.0,
            max: 1.0,
        });
    }
}

/// Cycle through opacity presets
#[derive(Clone, Debug, Default)]
#[cfg_attr(feature = "reflect", derive(Reflect))]
pub struct CycleOpacity {
    pub presets: Vec<f64>,
}

impl CycleOpacity {
    pub fn new(presets: Vec<f64>) -> Self {
        Self { presets }
    }

    pub fn standard() -> Self {
        Self::new(vec![0.25, 0.5, 0.75, 1.0])
    }
}

impl<L> UIAction<L> for CycleOpacity
where
    L: Accessor<OpacityProp, L, f64>,
{
    fn apply(&self, target: &mut L) {
        if self.presets.is_empty() { return; }

        let current = (<L as Accessor<OpacityProp, L, f64>>::get(target) * 100.0).round() as i32;
        let next_idx = self.presets.iter()
            .position(|&p| (p * 100.0).round() as i32 > current)
            .unwrap_or(0);

        <L as Accessor<OpacityProp, L, f64>>::map(target, Set(self.presets[next_idx]));
    }
}

// =============================================================================
// Hardness Actions
// =============================================================================

/// Set absolute hardness
#[derive(Clone, Debug)]
#[cfg_attr(feature = "reflect", derive(Reflect))]
pub struct SetHardness(pub f64);

impl<L> UIAction<L> for SetHardness
where
    L: Accessor<HardnessProp, L, f64>,
{
    fn apply(&self, target: &mut L) {
        <L as Accessor<HardnessProp, L, f64>>::map(target, Set(self.0));
    }
}

/// Adjust hardness by delta (clamped to 0..1)
#[derive(Clone, Debug)]
#[cfg_attr(feature = "reflect", derive(Reflect))]
pub struct AdjustHardness(pub f64);

impl<L> UIAction<L> for AdjustHardness
where
    L: Accessor<HardnessProp, L, f64>,
{
    fn apply(&self, target: &mut L) {
        <L as Accessor<HardnessProp, L, f64>>::map(target, AddClamped {
            delta: self.0,
            min: 0.0,
            max: 1.0,
        });
    }
}

/// Cycle through hardness presets
#[derive(Clone, Debug, Default)]
#[cfg_attr(feature = "reflect", derive(Reflect))]
pub struct CycleHardness {
    pub presets: Vec<f64>,
}

impl CycleHardness {
    pub fn standard() -> Self {
        Self { presets: vec![0.2, 0.4, 0.6, 0.8, 1.0] }
    }
}

impl<L> UIAction<L> for CycleHardness
where
    L: Accessor<HardnessProp, L, f64>,
{
    fn apply(&self, target: &mut L) {
        if self.presets.is_empty() { return; }

        let current = (<L as Accessor<HardnessProp, L, f64>>::get(target) * 10.0).round() as i32;
        let next_idx = self.presets.iter()
            .position(|&p| (p * 10.0).round() as i32 > current)
            .unwrap_or(0);

        <L as Accessor<HardnessProp, L, f64>>::map(target, Set(self.presets[next_idx]));
    }
}

// =============================================================================
// Color Actions
// =============================================================================

/// Set absolute color via RGBA channels (f64, 0.0-1.0)
#[derive(Clone, Debug)]
#[cfg_attr(feature = "reflect", derive(Reflect))]
pub struct SetColor(pub Color);

impl<L> UIAction<L> for SetColor
where
    L: Accessor<RedProp, L, f64> + Accessor<GreenProp, L, f64>
     + Accessor<BlueProp, L, f64> + Accessor<AlphaProp, L, f64>,
{
    fn apply(&self, target: &mut L) {
        <L as Accessor<RedProp, L, f64>>::map(target, Set(self.0.r()));
        <L as Accessor<GreenProp, L, f64>>::map(target, Set(self.0.g()));
        <L as Accessor<BlueProp, L, f64>>::map(target, Set(self.0.b()));
        <L as Accessor<AlphaProp, L, f64>>::map(target, Set(self.0.a()));
    }
}

/// Set color from RGBA values (u8 0-255, converted to f64 internally)
#[derive(Clone, Debug)]
#[cfg_attr(feature = "reflect", derive(Reflect))]
pub struct SetColorRGBA {
    pub r: u8,
    pub g: u8,
    pub b: u8,
    pub a: u8,
}

impl<L> UIAction<L> for SetColorRGBA
where
    L: Accessor<RedProp, L, f64> + Accessor<GreenProp, L, f64>
     + Accessor<BlueProp, L, f64> + Accessor<AlphaProp, L, f64>,
{
    fn apply(&self, target: &mut L) {
        <L as Accessor<RedProp, L, f64>>::map(target, Set(self.r as f64 / 255.0));
        <L as Accessor<GreenProp, L, f64>>::map(target, Set(self.g as f64 / 255.0));
        <L as Accessor<BlueProp, L, f64>>::map(target, Set(self.b as f64 / 255.0));
        <L as Accessor<AlphaProp, L, f64>>::map(target, Set(self.a as f64 / 255.0));
    }
}

/// Cycle through color presets
#[derive(Clone, Debug, Default)]
#[cfg_attr(feature = "reflect", derive(Reflect))]
pub struct CycleColor {
    pub presets: Vec<Color>,
}

impl CycleColor {
    pub fn new(presets: Vec<Color>) -> Self {
        Self { presets }
    }

    pub fn standard() -> Self {
        Self::new(vec![
            Color::BLACK,
            Color::WHITE,
            Color::RED,
            Color::GREEN,
            Color::BLUE,
        ])
    }
}

impl<L> UIAction<L> for CycleColor
where
    L: Accessor<RedProp, L, f64> + Accessor<GreenProp, L, f64>
     + Accessor<BlueProp, L, f64> + Accessor<AlphaProp, L, f64>,
{
    fn apply(&self, target: &mut L) {
        if self.presets.is_empty() { return; }

        let current = (
            <L as Accessor<RedProp, L, f64>>::get(target),
            <L as Accessor<GreenProp, L, f64>>::get(target),
            <L as Accessor<BlueProp, L, f64>>::get(target),
            <L as Accessor<AlphaProp, L, f64>>::get(target),
        );

        // Compare as u8 for tolerance
        let current_u8 = [
            (current.0 * 255.0) as u8,
            (current.1 * 255.0) as u8,
            (current.2 * 255.0) as u8,
            (current.3 * 255.0) as u8,
        ];

        let next_idx = self.presets.iter()
            .position(|p| p.to_rgba() != current_u8)
            .unwrap_or(0);

        let color = self.presets[next_idx];
        <L as Accessor<RedProp, L, f64>>::map(target, Set(color.r()));
        <L as Accessor<GreenProp, L, f64>>::map(target, Set(color.g()));
        <L as Accessor<BlueProp, L, f64>>::map(target, Set(color.b()));
        <L as Accessor<AlphaProp, L, f64>>::map(target, Set(color.a()));
    }
}

// =============================================================================
// Rotation Actions
// =============================================================================

/// Rotate by degrees (add to current rotation)
#[derive(Clone, Debug)]
#[cfg_attr(feature = "reflect", derive(Reflect))]
pub struct RotateBy(pub f64);

impl<L> UIAction<L> for RotateBy
where
    L: Accessor<RotationProp, L, f64>,
{
    fn apply(&self, target: &mut L) {
        <L as Accessor<RotationProp, L, f64>>::map(target, Add(self.0));
    }
}

/// Set absolute rotation in degrees
#[derive(Clone, Debug)]
#[cfg_attr(feature = "reflect", derive(Reflect))]
pub struct SetRotation(pub f64);

impl<L> UIAction<L> for SetRotation
where
    L: Accessor<RotationProp, L, f64>,
{
    fn apply(&self, target: &mut L) {
        <L as Accessor<RotationProp, L, f64>>::map(target, Set(self.0));
    }
}

/// Reset rotation to 0
#[derive(Clone, Debug, Default)]
#[cfg_attr(feature = "reflect", derive(Reflect))]
pub struct ResetRotation;

impl<L> UIAction<L> for ResetRotation
where
    L: Accessor<RotationProp, L, f64>,
{
    fn apply(&self, target: &mut L) {
        <L as Accessor<RotationProp, L, f64>>::map(target, Set(0.0));
    }
}

/// Flip/reflect (rotate 180 degrees)
#[derive(Clone, Debug, Default)]
#[cfg_attr(feature = "reflect", derive(Reflect))]
pub struct Flip180;

impl<L> UIAction<L> for Flip180
where
    L: Accessor<RotationProp, L, f64>,
{
    fn apply(&self, target: &mut L) {
        <L as Accessor<RotationProp, L, f64>>::map(target, Add(180.0));
    }
}

// =============================================================================
// Offset/Pan Actions
// =============================================================================

/// Translate by delta
#[derive(Clone, Debug)]
#[cfg_attr(feature = "reflect", derive(Reflect))]
pub struct TranslateBy {
    pub dx: f64,
    pub dy: f64,
}

impl<L> UIAction<L> for TranslateBy
where
    L: Accessor<OffsetXProp, L, f64> + Accessor<OffsetYProp, L, f64>,
{
    fn apply(&self, target: &mut L) {
        <L as Accessor<OffsetXProp, L, f64>>::map(target, Add(self.dx));
        <L as Accessor<OffsetYProp, L, f64>>::map(target, Add(self.dy));
    }
}

/// Set absolute offset
#[derive(Clone, Debug)]
#[cfg_attr(feature = "reflect", derive(Reflect))]
pub struct SetOffset {
    pub x: f64,
    pub y: f64,
}

impl<L> UIAction<L> for SetOffset
where
    L: Accessor<OffsetXProp, L, f64> + Accessor<OffsetYProp, L, f64>,
{
    fn apply(&self, target: &mut L) {
        <L as Accessor<OffsetXProp, L, f64>>::map(target, Set(self.x));
        <L as Accessor<OffsetYProp, L, f64>>::map(target, Set(self.y));
    }
}

/// Reset offset to origin
#[derive(Clone, Debug, Default)]
#[cfg_attr(feature = "reflect", derive(Reflect))]
pub struct ResetOffset;

impl<L> UIAction<L> for ResetOffset
where
    L: Accessor<OffsetXProp, L, f64> + Accessor<OffsetYProp, L, f64>,
{
    fn apply(&self, target: &mut L) {
        <L as Accessor<OffsetXProp, L, f64>>::map(target, Set(0.0));
        <L as Accessor<OffsetYProp, L, f64>>::map(target, Set(0.0));
    }
}

// =============================================================================
// Visibility Actions
// =============================================================================

/// Toggle visibility
#[derive(Clone, Debug, Default)]
#[cfg_attr(feature = "reflect", derive(Reflect))]
pub struct ToggleVisibility;

impl<L> UIAction<L> for ToggleVisibility
where
    L: Accessor<VisibleProp, L, bool>,
{
    fn apply(&self, target: &mut L) {
        <L as Accessor<VisibleProp, L, bool>>::map(target, Toggle);
    }
}

/// Show (set visible = true)
#[derive(Clone, Debug, Default)]
#[cfg_attr(feature = "reflect", derive(Reflect))]
pub struct Show;

impl<L> UIAction<L> for Show
where
    L: Accessor<VisibleProp, L, bool>,
{
    fn apply(&self, target: &mut L) {
        <L as Accessor<VisibleProp, L, bool>>::map(target, Set(true));
    }
}

/// Hide (set visible = false)
#[derive(Clone, Debug, Default)]
#[cfg_attr(feature = "reflect", derive(Reflect))]
pub struct Hide;

impl<L> UIAction<L> for Hide
where
    L: Accessor<VisibleProp, L, bool>,
{
    fn apply(&self, target: &mut L) {
        <L as Accessor<VisibleProp, L, bool>>::map(target, Set(false));
    }
}

// =============================================================================
// Locked Actions
// =============================================================================

/// Toggle locked state
#[derive(Clone, Debug, Default)]
#[cfg_attr(feature = "reflect", derive(Reflect))]
pub struct ToggleLocked;

impl<L> UIAction<L> for ToggleLocked
where
    L: Accessor<LockedProp, L, bool>,
{
    fn apply(&self, target: &mut L) {
        <L as Accessor<LockedProp, L, bool>>::map(target, Toggle);
    }
}

/// Lock (prevent editing)
#[derive(Clone, Debug, Default)]
#[cfg_attr(feature = "reflect", derive(Reflect))]
pub struct Lock;

impl<L> UIAction<L> for Lock
where
    L: Accessor<LockedProp, L, bool>,
{
    fn apply(&self, target: &mut L) {
        <L as Accessor<LockedProp, L, bool>>::map(target, Set(true));
    }
}

/// Unlock (allow editing)
#[derive(Clone, Debug, Default)]
#[cfg_attr(feature = "reflect", derive(Reflect))]
pub struct Unlock;

impl<L> UIAction<L> for Unlock
where
    L: Accessor<LockedProp, L, bool>,
{
    fn apply(&self, target: &mut L) {
        <L as Accessor<LockedProp, L, bool>>::map(target, Set(false));
    }
}

// =============================================================================
// Shape Actions (require direct field access - use marker trait)
// =============================================================================

/// Marker trait for types that have a Shape field
pub trait HasShapeField {
    fn shape(&self) -> &Shape;
    fn set_shape(&mut self, s: Shape);

    fn cycle_shape(&mut self) {
        let next = match self.shape() {
            Shape::Circle => Shape::Rect,
            Shape::Rect => Shape::Circle,
            Shape::Custom(_) => Shape::Circle,
        };
        self.set_shape(next);
    }
}

/// Cycle through shapes
#[derive(Clone, Debug, Default)]
#[cfg_attr(feature = "reflect", derive(Reflect))]
pub struct CycleShape;

impl<L: HasShapeField> UIAction<L> for CycleShape {
    fn apply(&self, target: &mut L) {
        target.cycle_shape();
    }
}

// =============================================================================
// Blend Mode Actions (require direct field access - use marker trait)
// =============================================================================

/// Marker trait for types that have a BlendMode field
pub trait HasBlendModeField {
    fn blend_mode(&self) -> BlendMode;
    fn set_blend_mode(&mut self, m: BlendMode);

    fn cycle_blend_mode(&mut self) {
        let next = match self.blend_mode() {
            BlendMode::Normal => BlendMode::Multiply,
            BlendMode::Multiply => BlendMode::Screen,
            BlendMode::Screen => BlendMode::Overlay,
            BlendMode::Overlay => BlendMode::SoftLight,
            BlendMode::SoftLight => BlendMode::HardLight,
            BlendMode::HardLight => BlendMode::ColorDodge,
            BlendMode::ColorDodge => BlendMode::ColorBurn,
            BlendMode::ColorBurn => BlendMode::Darken,
            BlendMode::Darken => BlendMode::Lighten,
            BlendMode::Lighten => BlendMode::Hue,
            BlendMode::Hue => BlendMode::Saturation,
            BlendMode::Saturation => BlendMode::Color,
            BlendMode::Color => BlendMode::Luminosity,
            BlendMode::Luminosity => BlendMode::Normal,
        };
        self.set_blend_mode(next);
    }
}

/// Set blend mode
#[derive(Clone, Debug)]
#[cfg_attr(feature = "reflect", derive(Reflect))]
pub struct SetBlendMode(pub BlendMode);

impl<L: HasBlendModeField> UIAction<L> for SetBlendMode {
    fn apply(&self, target: &mut L) {
        target.set_blend_mode(self.0);
    }
}

/// Cycle through blend modes
#[derive(Clone, Debug, Default)]
#[cfg_attr(feature = "reflect", derive(Reflect))]
pub struct CycleBlendMode;

impl<L: HasBlendModeField> UIAction<L> for CycleBlendMode {
    fn apply(&self, target: &mut L) {
        target.cycle_blend_mode();
    }
}

// =============================================================================
// Name Actions (require direct field access - use marker trait)
// =============================================================================

/// Marker trait for types that have a name field
pub trait HasNameField {
    fn name(&self) -> &str;
    fn set_name(&mut self, name: String);
}

/// Rename an entity
#[derive(Clone, Debug)]
#[cfg_attr(feature = "reflect", derive(Reflect))]
pub struct Rename(pub String);

impl<L: HasNameField> UIAction<L> for Rename {
    fn apply(&self, target: &mut L) {
        target.set_name(self.0.clone());
    }
}

// =============================================================================
// Tests
// =============================================================================

#[cfg(test)]
mod tests {
    use super::*;
    use crate::brush::Brush;

    #[test]
    fn test_set_size_action() {
        let mut brush = Brush::default();
        let action = SetSize(20.0);
        action.apply(&mut brush);
        assert_eq!(brush.size.width, 20.0);
        assert_eq!(brush.size.height, 20.0);
    }

    #[test]
    fn test_scale_by_action() {
        let mut brush = Brush::default().with_size(10.0);
        let action = ScaleBy(2.0);
        action.apply(&mut brush);
        assert_eq!(brush.size.width, 20.0);
        assert_eq!(brush.size.height, 20.0);
    }

    #[test]
    fn test_cycle_size_action() {
        let mut brush = Brush::default().with_size(10.0);
        let action = CycleSize::standard();

        action.apply(&mut brush); // 10 -> 20
        assert_eq!(brush.size.width, 20.0);

        action.apply(&mut brush); // 20 -> 30
        assert_eq!(brush.size.width, 30.0);
    }

    #[test]
    fn test_set_opacity_action() {
        let mut brush = Brush::default().with_opacity(0.5);
        let action = SetOpacity(0.8);
        action.apply(&mut brush);
        assert!((brush.opacity.value() - 0.8).abs() < 0.001);
    }

    #[test]
    fn test_adjust_opacity_action() {
        let mut brush = Brush::default().with_opacity(0.5);
        let action = AdjustOpacity(0.3);
        action.apply(&mut brush);
        assert!((brush.opacity.value() - 0.8).abs() < 0.001);
    }

    #[test]
    fn test_adjust_opacity_clamped() {
        let mut brush = Brush::default().with_opacity(0.9);
        let action = AdjustOpacity(0.5); // Would exceed 1.0
        action.apply(&mut brush);
        assert!((brush.opacity.value() - 1.0).abs() < 0.001);
    }

    #[test]
    fn test_scale_as_zoom() {
        // Zoom is just scaling - use ScaleBy for zoom operations
        let mut brush = Brush::default().with_size(100.0);

        // "Zoom in" = scale up by 1.25
        ScaleBy(1.25).apply(&mut brush);
        assert_eq!(brush.size.width, 125.0);

        // "Zoom out" = scale down by 0.8
        ScaleBy(0.8).apply(&mut brush);
        assert_eq!(brush.size.width, 100.0);
    }
}
