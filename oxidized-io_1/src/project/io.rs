//! Project save/load operations.

use std::path::Path;
use std::fs;
use std::io::Write;

use crate::error::{IoError, IoResult};
use super::types::ProjectData;
use super::validation::validate_project;

pub fn serialize(project: &ProjectData) -> IoResult<String> {
    validate_project(project)?;
    Ok(serde_json::to_string_pretty(project)?)
}

pub fn deserialize(json: &str) -> IoResult<ProjectData> {
    let project: ProjectData = serde_json::from_str(json)?;
    validate_project(&project)?;
    Ok(project)
}

pub fn save(project: &ProjectData, path: &Path) -> IoResult<()> {
    validate_project(project)?;
    let json = serde_json::to_string_pretty(project)?;

    let temp_path = path.with_extension("tmp");
    {
        let mut file = fs::File::create(&temp_path)?;
        file.write_all(json.as_bytes())?;
        file.flush()?;
    }
    fs::rename(&temp_path, path)?;
    Ok(())
}

pub fn load(path: &Path) -> IoResult<ProjectData> {
    if !path.exists() {
        return Err(IoError::FileNotFound(path.to_path_buf()));
    }
    let json = fs::read_to_string(path)?;
    let project: ProjectData = serde_json::from_str(&json)?;
    validate_project(&project)?;
    Ok(project)
}

pub fn backup(path: &Path) -> IoResult<std::path::PathBuf> {
    if !path.exists() {
        return Err(IoError::FileNotFound(path.to_path_buf()));
    }

    let timestamp = chrono::Utc::now().format("%Y%m%d_%H%M%S");
    let stem = path.file_stem().and_then(|s| s.to_str()).unwrap_or("backup");
    let ext = path.extension().and_then(|s| s.to_str()).unwrap_or("");

    let backup_path = path
        .parent()
        .unwrap_or_else(|| Path::new("."))
        .join(format!("{}_backup_{}.{}", stem, timestamp, ext));

    fs::copy(path, &backup_path)?;
    Ok(backup_path)
}
