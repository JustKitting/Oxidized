//! Serializable project data types.

use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ProjectData {
    pub version: String,
    pub canvas: CanvasData,
    pub layers: Vec<LayerData>,
    pub brush: BrushData,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct CanvasData {
    pub width: u32,
    pub height: u32,
    pub zoom: f32,
    pub rotation: f32,
    pub offset_x: f32,
    pub offset_y: f32,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct LayerData {
    pub name: String,
    pub opacity: f32,
    pub blend_mode: String,
    pub visible: bool,
    pub locked: bool,
    pub image_data: Vec<u8>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct BrushData {
    pub size: f32,
    pub hardness: f32,
    pub opacity: f32,
    pub spacing: f32,
    pub color: [u8; 4],
}

impl Default for BrushData {
    fn default() -> Self {
        Self {
            size: 10.0,
            hardness: 0.8,
            opacity: 1.0,
            spacing: 0.1,
            color: [0, 0, 0, 255],
        }
    }
}

impl Default for ProjectData {
    fn default() -> Self {
        Self {
            version: "1.0".to_string(),
            canvas: CanvasData {
                width: 800,
                height: 600,
                zoom: 1.0,
                rotation: 0.0,
                offset_x: 0.0,
                offset_y: 0.0,
            },
            layers: Vec::new(),
            brush: BrushData::default(),
        }
    }
}
