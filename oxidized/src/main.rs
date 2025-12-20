//! Oxidized Image Editor - Main Entry Point
//!
//! # Architecture: Compositional Lens System
//!
//! This application implements the vision of merging ECS with Functional Types:
//!
//! 1. **Lenses** (QueryData): Semantic views over ECS components
//! 2. **Behaviors** (Traits): Functional interfaces (HasSize, HasOpacity, etc.)
//! 3. **Actions** (UIAction<T>): Type-safe operations on behavior traits
//! 4. **Meta Handlers**: Generic systems that wire UI to behaviors
//!
//! ```text
//! ┌─────────────────────────────────────────────────────────────────┐
//! │  TOML UI Definition                                              │
//! │  action = { type = "ScaleBy", value = 1.25 }                     │
//! ├─────────────────────────────────────────────────────────────────┤
//! │  Action Registry (toml_ui/actions.rs)                           │
//! │  Maps "ScaleBy" string → Action<ScaleBy> component              │
//! ├─────────────────────────────────────────────────────────────────┤
//! │  Meta Handler (action_handlers.rs)                              │
//! │  action_handler::<ScaleBy, CanvasLens>                          │
//! ├─────────────────────────────────────────────────────────────────┤
//! │  Lens (lenses/molecules.rs)                                     │
//! │  CanvasLens → HasSize trait                                     │
//! ├─────────────────────────────────────────────────────────────────┤
//! │  Core Logic (oxidized-core)                                     │
//! │  ScaleBy.apply(target) → target.scale(1.25)                     │
//! └─────────────────────────────────────────────────────────────────┘
//! ```

use bevy::prelude::*;
use bevy::window::{Window, WindowPlugin, WindowMode, WindowResolution};

mod adjoint;
mod lenses;
mod action_handlers;
mod components;
mod shape_rendering;
mod toml_ui;

use action_handlers::ActionAppExt;
use lenses::{BrushLens, CanvasLens};
use toml_ui::TomlUiPlugin;

// Import action types for registration
use oxidized_core::{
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
    // Offset/Pan actions
    TranslateBy, SetOffset, ResetOffset,
    // Shape actions
    CycleShape,
};

fn main() {
    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "Oxidized Image Editor".to_string(),
                mode: WindowMode::Windowed,
                resizable: true,
                resolution: WindowResolution::new(1280, 720),
                ..default()
            }),
            ..default()
        }))
        .add_plugins(TomlUiPlugin)
        // =========================================================================
        // Action Registration: Declarative UI-to-Logic Wiring
        // =========================================================================
        // Canvas actions - scale (zoom), pan, rotate
        .register_action::<ScaleBy, CanvasLens>()  // Use ScaleBy for zoom operations
        .register_action::<RotateBy, CanvasLens>()
        .register_action::<SetRotation, CanvasLens>()
        .register_action::<ResetRotation, CanvasLens>()
        .register_action::<Flip180, CanvasLens>()
        .register_action::<TranslateBy, CanvasLens>()
        .register_action::<SetOffset, CanvasLens>()
        .register_action::<ResetOffset, CanvasLens>()
        // Brush actions - size, opacity, hardness, color, shape
        .register_action::<SetSize, BrushLens>()
        .register_action::<SetDimensions, BrushLens>()
        .register_action::<ScaleBy, BrushLens>()
        .register_action::<CycleSize, BrushLens>()
        .register_action::<SetOpacity, BrushLens>()
        .register_action::<AdjustOpacity, BrushLens>()
        .register_action::<FadeBy, BrushLens>()
        .register_action::<CycleOpacity, BrushLens>()
        .register_action::<SetHardness, BrushLens>()
        .register_action::<AdjustHardness, BrushLens>()
        .register_action::<CycleHardness, BrushLens>()
        .register_action::<SetColor, BrushLens>()
        .register_action::<SetColorRGBA, BrushLens>()
        .register_action::<CycleColor, BrushLens>()
        .register_action::<CycleShape, BrushLens>()
        // =========================================================================
        .add_systems(Startup, setup)
        .add_systems(Update, debug_brush_changes)
        .run();
}

fn setup(mut commands: Commands) {
    // Spawn 2D camera
    commands.spawn(Camera2d);

    // Spawn the active brush entity
    commands.spawn((
        components::Brush::default(),
        components::ActiveToolMarker,
    ));

    // Spawn the canvas entity
    commands.spawn(components::Canvas::default());

    // Load the TOML UI
    toml_ui::spawn_toml_ui_from_file(&mut commands, "oxidized/assets/ui/layout.toml");
}

/// Debug system to log brush changes - demonstrates the functional lens system working
fn debug_brush_changes(
    query: Query<&components::Brush, Changed<components::Brush>>,
) {
    use oxidized_core::{Accessor, WidthProp, HeightProp, OpacityProp, Brush as CoreBrush};
    for brush in query.iter() {
        info!(
            "Brush changed: size={}x{}, opacity={:.2}",
            <CoreBrush as Accessor<WidthProp, CoreBrush, f32>>::get(&brush.0),
            <CoreBrush as Accessor<HeightProp, CoreBrush, f32>>::get(&brush.0),
            <CoreBrush as Accessor<OpacityProp, CoreBrush, f64>>::get(&brush.0),
        );
    }
}
