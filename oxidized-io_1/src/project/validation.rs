//! Project validation.

use crate::error::{IoError, IoResult};
use super::types::ProjectData;

pub fn validate_project(project: &ProjectData) -> IoResult<()> {
    if project.version.is_empty() {
        return Err(IoError::InvalidProjectData("Version is empty".into()));
    }

    if project.canvas.width == 0 || project.canvas.height == 0 {
        return Err(IoError::InvalidProjectData("Invalid canvas dimensions".into()));
    }

    if project.layers.is_empty() {
        return Err(IoError::InvalidProjectData("No layers".into()));
    }

    for (i, layer) in project.layers.iter().enumerate() {
        if layer.name.is_empty() {
            return Err(IoError::InvalidProjectData(format!("Layer {} has empty name", i)));
        }
        if !(0.0..=1.0).contains(&layer.opacity) {
            return Err(IoError::InvalidProjectData(format!("Layer {} has invalid opacity", i)));
        }
        let expected = (project.canvas.width * project.canvas.height * 4) as usize;
        if layer.image_data.len() != expected {
            return Err(IoError::InvalidProjectData(
                format!("Layer {} size mismatch: expected {}, got {}", i, expected, layer.image_data.len())
            ));
        }
    }

    if project.brush.size < 0.0 || project.brush.size > 1000.0 {
        return Err(IoError::InvalidProjectData("Invalid brush size".into()));
    }
    if !(0.0..=1.0).contains(&project.brush.hardness) {
        return Err(IoError::InvalidProjectData("Invalid brush hardness".into()));
    }
    if !(0.0..=1.0).contains(&project.brush.opacity) {
        return Err(IoError::InvalidProjectData("Invalid brush opacity".into()));
    }

    Ok(())
}
