//! Component-Driven Entity Spawning from TOML
//!
//! Entities are spawned by reading component declarations from TOML.
//! There are NO widget types - just components attached to entities.
//! Generic systems render anything with the right component composition.

use bevy::prelude::*;
use oxidized_core::{Path, Gradient, PositionConstraint, ConstraintVal, PositionAnchor};

use super::schema::*;
use super::components::*;
use super::actions::ActionRegistry;

// =============================================================================
// TOML Loading System
// =============================================================================

pub fn load_toml_ui_system(
    mut commands: Commands,
    query: Query<(Entity, &LoadTomlUi), Added<LoadTomlUi>>,
    registry: Res<ActionRegistry>,
) {
    for (entity, load_request) in query.iter() {
        match load_toml_ui_file(&load_request.path) {
            Ok(ui_file) => {
                info!("Loaded TOML UI from: {}", load_request.path);
                spawn_from_toml(&mut commands, entity, &ui_file, &registry);
                commands.entity(entity).remove::<LoadTomlUi>();
                commands.entity(entity).insert(TomlUiRoot);
            }
            Err(e) => {
                error!("Failed to load TOML UI from {}: {}", load_request.path, e);
                commands.entity(entity).remove::<LoadTomlUi>();
            }
        }
    }
}

fn load_toml_ui_file(path: &str) -> Result<TomlUiFile, Box<dyn std::error::Error>> {
    let content = std::fs::read_to_string(path)?;
    let ui_file: TomlUiFile = toml::from_str(&content)?;
    Ok(ui_file)
}

// =============================================================================
// Generic Component-Driven Spawning
// =============================================================================

fn spawn_from_toml(
    commands: &mut Commands,
    parent: Entity,
    ui_file: &TomlUiFile,
    registry: &ActionRegistry,
) {
    for widget in &ui_file.widgets {
        spawn_entity(commands, parent, widget, registry);
    }
}

/// Spawn an entity with components derived from TOML.
/// Pure data-driven: reads declared components and attaches them.
fn spawn_entity(
    commands: &mut Commands,
    parent: Entity,
    widget: &TomlWidget,
    registry: &ActionRegistry,
) {
    // Every entity gets Transform + Visibility
    let mut entity_commands = commands.spawn((
        Transform::default(),
        Visibility::default(),
    ));

    let entity = entity_commands.id();

    // Position component
    let position = build_position_constraint(widget);
    entity_commands.insert(UiPositionConstraint(position));

    // Size component
    if let (Some(w), Some(h)) = (widget.width, widget.height) {
        entity_commands.insert(ShapeSize { width: w, height: h });
    }

    // Shape component (from explicit shape declaration)
    if let Some(ref shape) = widget.shape {
        if let Some(path) = build_path_from_shape(shape, widget.width, widget.height) {
            entity_commands.insert(ShapePath(path));
            entity_commands.insert(build_shape_colors(widget));
            entity_commands.insert(UiInteractionState::default());
            entity_commands.insert(NeedsMeshSpawn);
        }
    }

    // Gradient component
    if let Some(ref gradient_def) = widget.gradient {
        if let Some(gradient) = build_gradient(gradient_def) {
            let width = widget.width.unwrap_or(100.0);
            let height = widget.height.unwrap_or(100.0);

            entity_commands.insert(GradientWidget {
                gradient_type: gradient_def.gradient_type.clone(),
            });

            // Different mesh spawners based on gradient type
            match gradient_def.gradient_type.as_str() {
                "hue_wheel" => {
                    let inner = gradient_def.inner_radius.unwrap_or(40.0);
                    let outer = gradient_def.outer_radius.unwrap_or(60.0);
                    entity_commands.insert(NeedsHueRingMeshSpawn {
                        inner_radius: inner,
                        outer_radius: outer,
                    });
                }
                "sv" => {
                    let hue = gradient_def.hue.unwrap_or(0.0);
                    entity_commands.insert(NeedsSVPickerMeshSpawn { width, height, hue });
                }
                _ => {
                    entity_commands.insert(NeedsGradientMeshSpawn { width, height, gradient });
                }
            }
        }
    }

    // Label component
    if let Some(ref label) = widget.label {
        entity_commands.insert(ButtonLabel(label.clone()));
        entity_commands.insert(ButtonTextStyle {
            font_size: widget.font_size.unwrap_or(14.0),
            color: widget.text_color.as_ref()
                .map(|c| c.to_bevy())
                .unwrap_or(Color::WHITE),
        });
    }

    // Container marker (if has children or direction)
    if !widget.children.is_empty() || widget.direction.is_some() {
        entity_commands.insert(UiContainer);
    }

    // Parent the entity
    commands.entity(parent).add_child(entity);

    // Action component (via registry for type-safe dispatch)
    if let Some(ref action) = widget.action {
        registry.spawn_action(commands, entity, action);
    }

    // Recursively spawn children
    for child in &widget.children {
        spawn_entity(commands, entity, child, registry);
    }
}

// =============================================================================
// Component Builders (pure functions)
// =============================================================================

fn build_position_constraint(widget: &TomlWidget) -> PositionConstraint {
    if let Some(ref pos) = widget.position {
        let x = pos.x.map(ConstraintVal::px)
            .or_else(|| pos.x_percent.map(ConstraintVal::percent))
            .unwrap_or_else(ConstraintVal::zero);

        let y = pos.y.map(ConstraintVal::px)
            .or_else(|| pos.y_percent.map(ConstraintVal::percent))
            .unwrap_or_else(ConstraintVal::zero);

        let anchor = pos.anchor.as_deref()
            .map(parse_anchor)
            .unwrap_or_default();

        PositionConstraint { x, y, anchor }
    } else {
        PositionConstraint {
            x: widget.x.map(ConstraintVal::px).unwrap_or_else(ConstraintVal::zero),
            y: widget.y.map(ConstraintVal::px).unwrap_or_else(ConstraintVal::zero),
            anchor: PositionAnchor::TopLeft,
        }
    }
}

fn parse_anchor(s: &str) -> PositionAnchor {
    match s.to_lowercase().as_str() {
        "top_left" | "topleft" => PositionAnchor::TopLeft,
        "top_center" | "topcenter" => PositionAnchor::TopCenter,
        "top_right" | "topright" => PositionAnchor::TopRight,
        "center_left" | "centerleft" => PositionAnchor::CenterLeft,
        "center" => PositionAnchor::Center,
        "center_right" | "centerright" => PositionAnchor::CenterRight,
        "bottom_left" | "bottomleft" => PositionAnchor::BottomLeft,
        "bottom_center" | "bottomcenter" => PositionAnchor::BottomCenter,
        "bottom_right" | "bottomright" => PositionAnchor::BottomRight,
        _ => PositionAnchor::TopLeft,
    }
}

/// Build a Path from shape declaration
fn build_path_from_shape(shape: &TomlShape, width: Option<f32>, height: Option<f32>) -> Option<Path> {
    let w = width.unwrap_or(100.0);
    let h = height.unwrap_or(100.0);
    let half_w = w / 2.0;
    let half_h = h / 2.0;
    let r = half_w.min(half_h);

    let path = match shape.shape_type() {
        "rect" => Path::rect(-half_w, -half_h, w, h),
        "rounded_rect" => {
            let radius = shape.radius().unwrap_or(4.0);
            Path::rounded_rect(-half_w, -half_h, w, h, radius)
        }
        "pill" => Path::pill(-half_w, -half_h, w, h),
        "circle" => {
            let radius = shape.radius().unwrap_or(r);
            Path::circle(0.0, 0.0, radius)
        }
        "ellipse" => Path::ellipse(0.0, 0.0, half_w, half_h),
        "polygon" => {
            let sides = shape.sides().unwrap_or(6);
            let radius = shape.radius().unwrap_or(r);
            Path::polygon(0.0, 0.0, radius, sides)
        }
        "triangle" => Path::polygon(0.0, 0.0, r, 3),
        "diamond" => Path::polygon(0.0, 0.0, r, 4),
        "pentagon" => Path::polygon(0.0, 0.0, r, 5),
        "hexagon" => Path::polygon(0.0, 0.0, r, 6),
        "octagon" => Path::polygon(0.0, 0.0, r, 8),
        "star" => {
            let outer = shape.radius().unwrap_or(r);
            let inner = shape.inner_radius().unwrap_or(outer * 0.4);
            let points = shape.sides().unwrap_or(5);
            Path::star(0.0, 0.0, outer, inner, points)
        }
        _ => return None,
    };

    Some(path)
}

fn build_shape_colors(widget: &TomlWidget) -> ShapeButtonColors {
    let normal = widget.color.as_ref()
        .map(|c| c.to_bevy())
        .unwrap_or(Color::srgb(0.2, 0.2, 0.25));

    let hovered = widget.hover_color.as_ref()
        .map(|c| c.to_bevy())
        .unwrap_or_else(|| lighten(normal, 0.1));

    let pressed = widget.pressed_color.as_ref()
        .map(|c| c.to_bevy())
        .unwrap_or_else(|| darken(normal, 0.05));

    ShapeButtonColors { normal, hovered, pressed }
}

fn lighten(color: Color, amount: f32) -> Color {
    let srgba = color.to_srgba();
    Color::srgba(
        (srgba.red + amount).min(1.0),
        (srgba.green + amount).min(1.0),
        (srgba.blue + amount).min(1.0),
        srgba.alpha,
    )
}

fn darken(color: Color, amount: f32) -> Color {
    let srgba = color.to_srgba();
    Color::srgba(
        (srgba.red - amount).max(0.0),
        (srgba.green - amount).max(0.0),
        (srgba.blue - amount).max(0.0),
        srgba.alpha,
    )
}

fn build_gradient(gradient_def: &TomlGradient) -> Option<Gradient> {
    match gradient_def.gradient_type.as_str() {
        "horizontal" => {
            let start = gradient_def.start_color.as_ref()
                .map(toml_to_core_color)
                .unwrap_or(oxidized_core::primitives::Color::BLACK);
            let end = gradient_def.end_color.as_ref()
                .map(toml_to_core_color)
                .unwrap_or(oxidized_core::primitives::Color::WHITE);
            Some(Gradient::horizontal(start, end))
        }
        "vertical" => {
            let start = gradient_def.start_color.as_ref()
                .map(toml_to_core_color)
                .unwrap_or(oxidized_core::primitives::Color::BLACK);
            let end = gradient_def.end_color.as_ref()
                .map(toml_to_core_color)
                .unwrap_or(oxidized_core::primitives::Color::WHITE);
            Some(Gradient::vertical(start, end))
        }
        "hue_wheel" => Some(Gradient::hue_wheel()),
        "sv" => {
            let hue = gradient_def.hue.unwrap_or(0.0);
            Some(Gradient::sv_picker(hue))
        }
        _ => None,
    }
}

fn toml_to_core_color(c: &TomlColor) -> oxidized_core::primitives::Color {
    oxidized_core::primitives::Color::rgba(c.r as f64, c.g as f64, c.b as f64, c.a as f64)
}
