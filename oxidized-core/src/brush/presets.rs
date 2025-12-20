//! Brush presets for quick brush switching.

use serde::{Deserialize, Serialize};

/// A brush preset definition
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct BrushPreset {
    pub name: String,
    pub size: f32,
    pub hardness: f32,
    pub opacity: f32,
    pub spacing: f32,
    pub color: [u8; 4],
}

impl Default for BrushPreset {
    fn default() -> Self {
        BrushPreset {
            name: "Default".to_string(),
            size: 10.0,
            hardness: 0.8,
            opacity: 1.0,
            spacing: 0.1,
            color: [0, 0, 0, 255],
        }
    }
}

/// Brush presets collection
#[derive(Clone, Debug)]
pub struct BrushPresetsState {
    pub presets: Vec<BrushPreset>,
    pub current_preset: Option<usize>,
}

impl Default for BrushPresetsState {
    fn default() -> Self {
        BrushPresetsState {
            presets: vec![
                BrushPreset {
                    name: "Soft Round".to_string(),
                    size: 25.0,
                    hardness: 0.8,
                    opacity: 1.0,
                    spacing: 0.1,
                    color: [0, 0, 0, 255],
                },
                BrushPreset {
                    name: "Hard Round".to_string(),
                    size: 10.0,
                    hardness: 1.0,
                    opacity: 1.0,
                    spacing: 0.15,
                    color: [0, 0, 0, 255],
                },
            ],
            current_preset: Some(0),
        }
    }
}

impl BrushPresetsState {
    pub fn add_preset(&mut self, preset: BrushPreset) {
        self.presets.push(preset);
    }

    pub fn remove_preset(&mut self, index: usize) {
        if index < self.presets.len() {
            self.presets.remove(index);
            if let Some(current) = self.current_preset {
                if current >= self.presets.len() {
                    self.current_preset = self.presets.len().checked_sub(1);
                }
            }
        }
    }

    pub fn select_preset(&mut self, index: usize) {
        if index < self.presets.len() {
            self.current_preset = Some(index);
        }
    }

    pub fn current(&self) -> Option<&BrushPreset> {
        self.current_preset.and_then(|i| self.presets.get(i))
    }
}
