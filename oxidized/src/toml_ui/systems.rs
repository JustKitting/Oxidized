//! Systems for TOML UI - Mesh spawning, color updates, and mouse interaction

use bevy::prelude::*;

use crate::shape_rendering::{path_to_mesh, create_gradient_rect_mesh, create_hue_ring_mesh, create_sv_rect_mesh};

use super::components::*;

// =============================================================================
// Shape Button Mesh Spawning System
// =============================================================================

/// System to spawn meshes for shape buttons that need them
pub fn spawn_shape_button_meshes(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
    query: Query<(
        Entity,
        &ShapePath,
        &ShapeButtonColors,
        &Transform,
        Option<&ButtonLabel>,
        Option<&ButtonTextStyle>,
    ), With<NeedsMeshSpawn>>,
) {
    for (entity, shape_path, colors, _transform, label, text_style) in query.iter() {
        // Create mesh from path
        let mesh = path_to_mesh(&shape_path.0);
        let mesh_handle = meshes.add(mesh);
        let material_handle = materials.add(colors.normal);

        // Spawn the mesh entity as child
        let mesh_entity = commands.spawn((
            Mesh2d(mesh_handle),
            MeshMaterial2d(material_handle),
            Transform::from_translation(Vec3::new(0.0, 0.0, 0.0)),
            ShapeButtonMesh,
        )).id();

        // Add mesh as child of button
        commands.entity(entity).add_child(mesh_entity);

        // Spawn text entity if label exists
        let text_entity = if let (Some(label), Some(style)) = (label, text_style) {
            let text_ent = commands.spawn((
                Text2d::new(&label.0),
                TextFont {
                    font_size: style.font_size,
                    ..default()
                },
                TextColor(style.color),
                Transform::from_translation(Vec3::new(0.0, 0.0, 1.0)),
            )).id();
            commands.entity(entity).add_child(text_ent);
            Some(text_ent)
        } else {
            None
        };

        // Update the button entity
        commands.entity(entity)
            .remove::<NeedsMeshSpawn>()
            .insert(ShapeMeshEntity(mesh_entity));

        if let Some(text_ent) = text_entity {
            commands.entity(entity).insert(ButtonTextEntity(text_ent));
        }
    }
}

/// System to update mesh colors based on interaction state
pub fn update_interactive_colors(
    query: Query<(&UiInteractionState, &ShapeButtonColors, &ShapeMeshEntity), Changed<UiInteractionState>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
    mesh_query: Query<&MeshMaterial2d<ColorMaterial>, With<ShapeButtonMesh>>,
) {
    for (state, colors, mesh_entity) in query.iter() {
        if let Ok(material_handle) = mesh_query.get(mesh_entity.0) {
            use oxidized_core::InteractionState;
            let color = match state.0 {
                InteractionState::None => colors.normal,
                InteractionState::Hovered => colors.hovered,
                InteractionState::Pressed => colors.pressed,
                _ => colors.normal,
            };
            if let Some(material) = materials.get_mut(&material_handle.0) {
                material.color = color;
            }
        }
    }
}

// =============================================================================
// Gradient Mesh Spawning System
// =============================================================================

/// System to spawn gradient meshes
pub fn spawn_gradient_meshes(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
    gradient_query: Query<(Entity, &NeedsGradientMeshSpawn)>,
    hue_ring_query: Query<(Entity, &NeedsHueRingMeshSpawn)>,
    sv_picker_query: Query<(Entity, &NeedsSVPickerMeshSpawn)>,
) {
    // Spawn gradient rect meshes
    for (entity, needs) in gradient_query.iter() {
        let mesh = create_gradient_rect_mesh(needs.width, needs.height, &needs.gradient);
        let mesh_handle = meshes.add(mesh);
        let material_handle = materials.add(ColorMaterial::default());

        let mesh_entity = commands.spawn((
            Mesh2d(mesh_handle),
            MeshMaterial2d(material_handle),
            Transform::default(),
        )).id();

        commands.entity(entity)
            .remove::<NeedsGradientMeshSpawn>()
            .add_child(mesh_entity);
    }

    // Spawn hue ring meshes
    for (entity, needs) in hue_ring_query.iter() {
        let mesh = create_hue_ring_mesh(needs.inner_radius, needs.outer_radius, 64);
        let mesh_handle = meshes.add(mesh);
        let material_handle = materials.add(ColorMaterial::default());

        let mesh_entity = commands.spawn((
            Mesh2d(mesh_handle),
            MeshMaterial2d(material_handle),
            Transform::default(),
        )).id();

        commands.entity(entity)
            .remove::<NeedsHueRingMeshSpawn>()
            .add_child(mesh_entity);
    }

    // Spawn SV picker meshes
    for (entity, needs) in sv_picker_query.iter() {
        let mesh = create_sv_rect_mesh(needs.width, needs.height, needs.hue);
        let mesh_handle = meshes.add(mesh);
        let material_handle = materials.add(ColorMaterial::default());

        let mesh_entity = commands.spawn((
            Mesh2d(mesh_handle),
            MeshMaterial2d(material_handle),
            Transform::default(),
        )).id();

        commands.entity(entity)
            .remove::<NeedsSVPickerMeshSpawn>()
            .add_child(mesh_entity);
    }
}

// =============================================================================
// Interaction
// =============================================================================

// Mouse interaction is handled by the InteractiveLens driver in lenses/drivers/interaction.rs
// See: update_interaction_state()

