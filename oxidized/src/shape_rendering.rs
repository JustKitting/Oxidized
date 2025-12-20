//! Shape Rendering - Mesh generation from Path and Gradient primitives
//!
//! This module converts oxidized-core primitives into Bevy meshes for rendering.

use bevy::prelude::*;
use bevy::mesh::{Indices, PrimitiveTopology};
use oxidized_core::{Path, PathSegment, Gradient, GradientDirection};
use oxidized_core::primitives::gradient::hsv_to_rgb;

/// Convert a Path to a Bevy Mesh (simple triangulation)
pub fn path_to_mesh(path: &Path) -> Mesh {
    // Simple convex polygon triangulation from path segments
    let mut vertices: Vec<[f32; 3]> = Vec::new();

    // Extract points from path
    for segment in &path.segments {
        match segment {
            PathSegment::MoveTo(p) | PathSegment::LineTo(p) => {
                vertices.push([p.x, p.y, 0.0]);
            }
            PathSegment::QuadTo(_, end) => {
                // Simplified: just use endpoint
                vertices.push([end.x, end.y, 0.0]);
            }
            PathSegment::CubicTo(_, _, end) => {
                // Simplified: just use endpoint
                vertices.push([end.x, end.y, 0.0]);
            }
            PathSegment::Close => {}
        }
    }

    if vertices.len() < 3 {
        // Return a minimal mesh if not enough vertices
        return Mesh::new(PrimitiveTopology::TriangleList, default())
            .with_inserted_attribute(
                Mesh::ATTRIBUTE_POSITION,
                vec![[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.5, 1.0, 0.0]],
            )
            .with_inserted_attribute(
                Mesh::ATTRIBUTE_NORMAL,
                vec![[0.0, 0.0, 1.0]; 3],
            )
            .with_inserted_attribute(
                Mesh::ATTRIBUTE_UV_0,
                vec![[0.0, 0.0], [1.0, 0.0], [0.5, 1.0]],
            )
            .with_inserted_indices(Indices::U32(vec![0, 1, 2]));
    }

    // Fan triangulation from first vertex
    let mut indices: Vec<u32> = Vec::new();
    for i in 1..(vertices.len() as u32 - 1) {
        indices.push(0);
        indices.push(i);
        indices.push(i + 1);
    }

    let normals = vec![[0.0, 0.0, 1.0]; vertices.len()];

    // Generate UVs based on bounding box
    let (min_x, min_y, max_x, max_y) = vertices.iter().fold(
        (f32::MAX, f32::MAX, f32::MIN, f32::MIN),
        |(min_x, min_y, max_x, max_y), v| {
            (min_x.min(v[0]), min_y.min(v[1]), max_x.max(v[0]), max_y.max(v[1]))
        },
    );
    let width = (max_x - min_x).max(0.001);
    let height = (max_y - min_y).max(0.001);

    let uvs: Vec<[f32; 2]> = vertices
        .iter()
        .map(|v| [(v[0] - min_x) / width, (v[1] - min_y) / height])
        .collect();

    Mesh::new(PrimitiveTopology::TriangleList, default())
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, vertices)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uvs)
        .with_inserted_indices(Indices::U32(indices))
}

/// Create a gradient-filled rectangle mesh with vertex colors
pub fn create_gradient_rect_mesh(width: f32, height: f32, gradient: &Gradient) -> Mesh {
    let segments = 16; // Higher for smoother gradients

    match gradient {
        Gradient::Solid(color) => {
            // Simple quad with uniform color
            let c = color.to_rgba();
            let color_attr = [c[0] as f32 / 255.0, c[1] as f32 / 255.0, c[2] as f32 / 255.0, c[3] as f32 / 255.0];
            create_colored_quad(width, height, [color_attr; 4])
        }
        Gradient::Linear { direction, .. } => {
            // Create mesh with gradient vertex colors
            match direction {
                GradientDirection::Horizontal => {
                    create_horizontal_gradient_mesh(width, height, gradient, segments)
                }
                GradientDirection::Vertical => {
                    create_vertical_gradient_mesh(width, height, gradient, segments)
                }
                GradientDirection::Angle(_) => {
                    // Fall back to horizontal for angled gradients
                    create_horizontal_gradient_mesh(width, height, gradient, segments)
                }
            }
        }
        _ => {
            // Default to white quad for unsupported gradient types
            create_colored_quad(width, height, [[1.0, 1.0, 1.0, 1.0]; 4])
        }
    }
}

fn create_colored_quad(width: f32, height: f32, colors: [[f32; 4]; 4]) -> Mesh {
    let half_w = width / 2.0;
    let half_h = height / 2.0;

    let vertices: Vec<[f32; 3]> = vec![
        [-half_w, -half_h, 0.0], // bottom-left
        [half_w, -half_h, 0.0],  // bottom-right
        [half_w, half_h, 0.0],   // top-right
        [-half_w, half_h, 0.0],  // top-left
    ];

    let normals = vec![[0.0, 0.0, 1.0]; 4];
    let uvs: Vec<[f32; 2]> = vec![[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]];
    let indices: Vec<u32> = vec![0, 1, 2, 0, 2, 3];

    Mesh::new(PrimitiveTopology::TriangleList, default())
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, vertices)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uvs)
        .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, colors.to_vec())
        .with_inserted_indices(Indices::U32(indices))
}

fn create_horizontal_gradient_mesh(width: f32, height: f32, gradient: &Gradient, segments: u32) -> Mesh {
    let half_w = width / 2.0;
    let half_h = height / 2.0;

    let mut vertices: Vec<[f32; 3]> = Vec::new();
    let mut colors: Vec<[f32; 4]> = Vec::new();
    let mut uvs: Vec<[f32; 2]> = Vec::new();
    let mut indices: Vec<u32> = Vec::new();

    for i in 0..=segments {
        let t = i as f32 / segments as f32;
        let x = -half_w + width * t;
        let color = gradient.sample(t);
        let c = color.to_rgba();
        let color_attr = [c[0] as f32 / 255.0, c[1] as f32 / 255.0, c[2] as f32 / 255.0, c[3] as f32 / 255.0];

        // Bottom vertex
        vertices.push([x, -half_h, 0.0]);
        colors.push(color_attr);
        uvs.push([t, 0.0]);

        // Top vertex
        vertices.push([x, half_h, 0.0]);
        colors.push(color_attr);
        uvs.push([t, 1.0]);

        if i < segments {
            let base = i * 2;
            indices.extend_from_slice(&[
                base,
                base + 2,
                base + 1,
                base + 1,
                base + 2,
                base + 3,
            ]);
        }
    }

    let normals = vec![[0.0, 0.0, 1.0]; vertices.len()];

    Mesh::new(PrimitiveTopology::TriangleList, default())
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, vertices)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uvs)
        .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, colors)
        .with_inserted_indices(Indices::U32(indices))
}

fn create_vertical_gradient_mesh(width: f32, height: f32, gradient: &Gradient, segments: u32) -> Mesh {
    let half_w = width / 2.0;
    let half_h = height / 2.0;

    let mut vertices: Vec<[f32; 3]> = Vec::new();
    let mut colors: Vec<[f32; 4]> = Vec::new();
    let mut uvs: Vec<[f32; 2]> = Vec::new();
    let mut indices: Vec<u32> = Vec::new();

    for i in 0..=segments {
        let t = i as f32 / segments as f32;
        let y = -half_h + height * t;
        let color = gradient.sample(t);
        let c = color.to_rgba();
        let color_attr = [c[0] as f32 / 255.0, c[1] as f32 / 255.0, c[2] as f32 / 255.0, c[3] as f32 / 255.0];

        // Left vertex
        vertices.push([-half_w, y, 0.0]);
        colors.push(color_attr);
        uvs.push([0.0, t]);

        // Right vertex
        vertices.push([half_w, y, 0.0]);
        colors.push(color_attr);
        uvs.push([1.0, t]);

        if i < segments {
            let base = i * 2;
            indices.extend_from_slice(&[
                base,
                base + 1,
                base + 2,
                base + 2,
                base + 1,
                base + 3,
            ]);
        }
    }

    let normals = vec![[0.0, 0.0, 1.0]; vertices.len()];

    Mesh::new(PrimitiveTopology::TriangleList, default())
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, vertices)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uvs)
        .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, colors)
        .with_inserted_indices(Indices::U32(indices))
}

/// Create a hue ring mesh for color pickers
pub fn create_hue_ring_mesh(inner_radius: f32, outer_radius: f32, segments: u32) -> Mesh {
    let mut vertices: Vec<[f32; 3]> = Vec::new();
    let mut colors: Vec<[f32; 4]> = Vec::new();
    let mut uvs: Vec<[f32; 2]> = Vec::new();
    let mut indices: Vec<u32> = Vec::new();

    for i in 0..=segments {
        let t = i as f32 / segments as f32;
        let angle = t * std::f32::consts::TAU;
        let (r, g, b) = hsv_to_rgb(t * 360.0, 1.0, 1.0);
        let color_attr = [r as f32, g as f32, b as f32, 1.0];

        let cos_a = angle.cos();
        let sin_a = angle.sin();

        // Inner vertex
        vertices.push([inner_radius * cos_a, inner_radius * sin_a, 0.0]);
        colors.push(color_attr);
        uvs.push([t, 0.0]);

        // Outer vertex
        vertices.push([outer_radius * cos_a, outer_radius * sin_a, 0.0]);
        colors.push(color_attr);
        uvs.push([t, 1.0]);

        if i < segments {
            let base = i * 2;
            indices.extend_from_slice(&[
                base,
                base + 2,
                base + 1,
                base + 1,
                base + 2,
                base + 3,
            ]);
        }
    }

    let normals = vec![[0.0, 0.0, 1.0]; vertices.len()];

    Mesh::new(PrimitiveTopology::TriangleList, default())
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, vertices)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uvs)
        .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, colors)
        .with_inserted_indices(Indices::U32(indices))
}

/// Create a saturation-value rectangle mesh for color pickers
pub fn create_sv_rect_mesh(width: f32, height: f32, hue: f32) -> Mesh {
    let half_w = width / 2.0;
    let half_h = height / 2.0;
    let segments = 16;

    let mut vertices: Vec<[f32; 3]> = Vec::new();
    let mut colors: Vec<[f32; 4]> = Vec::new();
    let mut uvs: Vec<[f32; 2]> = Vec::new();
    let mut indices: Vec<u32> = Vec::new();

    // Create a grid of vertices with SV colors
    for j in 0..=segments {
        let v = j as f32 / segments as f32; // Value (bottom = 0, top = 1)
        let y = -half_h + height * v;

        for i in 0..=segments {
            let s = i as f32 / segments as f32; // Saturation (left = 0, right = 1)
            let x = -half_w + width * s;

            let (r, g, b) = hsv_to_rgb(hue, s, v);
            let color_attr = [r as f32, g as f32, b as f32, 1.0];

            vertices.push([x, y, 0.0]);
            colors.push(color_attr);
            uvs.push([s, v]);
        }
    }

    // Generate indices for grid
    for j in 0..segments {
        for i in 0..segments {
            let base = j * (segments + 1) + i;
            let next_row = (j + 1) * (segments + 1) + i;

            indices.extend_from_slice(&[
                base,
                base + 1,
                next_row,
                next_row,
                base + 1,
                next_row + 1,
            ]);
        }
    }

    let normals = vec![[0.0, 0.0, 1.0]; vertices.len()];

    Mesh::new(PrimitiveTopology::TriangleList, default())
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, vertices)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uvs)
        .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, colors)
        .with_inserted_indices(Indices::U32(indices))
}
