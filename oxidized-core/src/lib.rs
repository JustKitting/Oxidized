//! oxidized-core: Pure functional core library for image editing
//!
//! This library contains all image manipulation logic without any Bevy dependencies.
//! The main binary uses this as its foundation, keeping ECS code thin.
//!
//! # Architecture
//!
//! ## Primitives (foundational types)
//! - **primitives**: Bounded types (Color, Opacity, Size, etc.) with compile-time validation
//!
//! ## Operations (composable verbs)
//! - **transform**: 2D affine transforms for any spatial type
//! - **image::processing**: Image operations (blend, color, filter, fill)
//!
//! ## Entities (discrete nouns)
//! - **image::buffer**: ImageBuffer, ImageLayer, BlendMode
//! - **brush**: Brush entity with settings and dynamics
//! - **coords**: Type-safe coordinate types
//!
//! ## UI (compositional type system)
//! - **ui**: Elements, components built from primitives
//!
//! # Design Principle
//!
//! Operations compose: `grayscale |> brightness |> blur`
//! Entities are discrete: a Brush is a complete thing, not a composition.

pub mod primitives;
pub mod delegate;
pub mod actions;
pub mod algebra;
pub mod accessor;
pub mod interaction;
pub mod coords;
pub mod error;
pub mod image;
pub mod brush;
pub mod transform;
pub mod canvas;
pub mod shapes;
pub mod ui;
pub mod io;
pub mod grid;
pub mod keybinds;
pub mod settings;
pub mod pointer;

// Re-export coordinate types
pub use coords::{BufferPos, CanvasPos, CoordContext, ScreenPos};

// Re-export entity types (discrete nouns)
pub use image::{BlendMode, ImageBuffer, ImageLayer, Group, GroupItem};
pub use brush::{Brush, BrushDynamics, Stroke, StrokePoint, calculate_brush_intensity};
pub use brush::ops::{lerp, smoothstep, generate_round_brush_mask, generate_square_brush_mask, interpolate_stroke_points};
pub use brush::adjustments as brush_adjustments;
pub use brush::painting::{
    PaintingCoords, StrokeState, StrokeUpdateOutput,
    screen_to_world, start_stroke, continue_stroke, update_cursor_position,
    finish_stroke, apply_stroke_optimized,
};
pub use canvas::Canvas;
pub use pointer::Pointer;
// Pointer props are re-exported from accessor below
pub use shapes::{set_pixel, draw_line, draw_rectangle_outline, draw_rectangle_filled, draw_ellipse_outline, draw_ellipse_filled, draw_circle_outline, draw_circle_filled};

// Re-export transform types (universal operations)
pub use transform::{
    Rect2D, Transform2D, Transformable,
    rotate_around, scale_around, flip_horizontal_around, flip_vertical_around,
};

// Re-export processing operations
pub use image::processing;

// Re-export error types
pub use error::{OxidizedError, OxidizedResult, validation};

// Re-export interaction adjuncts (Bevy 0.17 widget system bridge)
pub use interaction::{
    Checkable, Draggable, Focusable, Hoverable, Pressable, Selectable,
    Clickable, InteractionState,
};

// Also export the marker traits from actions directly
pub use actions::{
    HasShapeField, HasBlendModeField, HasNameField,
};

// Re-export UIAction trait and concrete actions
pub use actions::{
    UIAction,
    // Size actions (use ScaleBy for zoom operations)
    SetSize, SetDimensions, ScaleBy, CycleSize,
    // Opacity actions
    SetOpacity, AdjustOpacity, FadeBy, CycleOpacity,
    // Hardness actions
    SetHardness, AdjustHardness, CycleHardness,
    // Color actions
    SetColor, SetColorRGBA, CycleColor,
    // Rotation actions
    RotateBy, SetRotation, ResetRotation, Flip180,
    // Offset actions
    TranslateBy, SetOffset, ResetOffset,
    // Visibility actions
    ToggleVisibility, Show, Hide,
    // Locked actions
    ToggleLocked, Lock, Unlock,
    // Shape actions
    CycleShape,
    // Blend mode actions
    SetBlendMode, CycleBlendMode,
    // Name actions
    Rename,
};

// Re-export UI types (data types only, no thunk Input/Output)
pub use ui::{
    ImageAdjustments, AdjustmentType, adjust_image_adjustments, reset_adjustments,
    SliderType, ToolSwitch, KeyCode as CoreKeyCode,
    // Router functions (pure utility functions)
    tool_allows_panning,
    route_push_history, route_reset_adjustments,
    route_cycle_blend_mode,
    route_move_layer_up, route_move_layer_down,
    route_new_layer_name, route_duplicate_layer_name,
};

// Re-export from distributed modules
pub use shapes::{ShapeType, ShapeState};
pub use brush::presets::{BrushPreset, BrushPresetsState};
pub use grid::{GuideOrientation, Guide, GridAndGuidesState};
pub use keybinds::{KeybindConflict, KeybindsState};
pub use settings::{GpuBackend, ResolvedBackend, AiSettings, SettingsState, detect_nvidia_gpu};

// Re-export position constraint types for UI layout
pub use primitives::{
    PositionConstraint, ConstraintVal, PositionAnchor,
    Path, PathCommand, PathSegment,
    Gradient, GradientDirection, ColorStop,
};
pub use primitives::position::HasConstrainedPosition;

// Re-export Algebra system (universal operations on primitives)
pub use algebra::{
    Algebra,
    Set, Add, Mul, Toggle, Clamp, Lerp,
    AddClamped, MulClamped,
    DynOp,
};

// Re-export Accessor system (type-level property access)
pub use accessor::{
    Accessor, AccessorRef, HasProperty,
    // Standard property tags
    WidthProp, HeightProp, OpacityProp, HardnessProp, RotationProp,
    OffsetXProp, OffsetYProp, VisibleProp, LockedProp, ZIndexProp,
    PressedProp,
    // Color property tags
    RedProp, GreenProp, BlueProp, AlphaProp,
    HueProp, SaturationProp, LightnessProp,
    // Helper function
    apply_to_property,
};

// Delegation macros are exported via #[macro_export] in delegate.rs
// Use: oxidized_core::delegate_trait! or oxidized_core::delegate_deref!
//
// Lens-specific delegation macros for QueryData items:
// - delegate_lens_trait!(LensItem => field.path as Trait { methods... })
// - delegate_has_size!(LensItem => field.path)
// - delegate_has_opacity!(LensItem => field.path)
// - delegate_has_color!(LensItem => field.path)
// - delegate_has_hardness!(LensItem => field.path)
// - delegate_has_rotation!(LensItem => field.path)
// - delegate_has_offset!(LensItem => field.path)
//
// Accessor macros for property-level algebra:
// - derive_accessor!(Lens, field, PropTag, ValueType)
// - derive_composite_accessor!(Lens, field, PropTag, Type, [Sub: field, ...])
