//! Path utilities.

use std::path::{Path, PathBuf};
use std::fs;

use crate::error::IoResult;
use crate::project::PROJECT_EXTENSION;

pub fn default_save_dir() -> PathBuf {
    dirs::document_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("OxidizedProjects")
}

pub fn ensure_dir(path: &Path) -> IoResult<()> {
    if !path.exists() { fs::create_dir_all(path)?; }
    Ok(())
}

pub fn project_filename() -> String {
    let ts = chrono::Utc::now().format("%Y%m%d_%H%M%S");
    format!("project_{}.{}", ts, PROJECT_EXTENSION)
}

pub fn export_filename(format: &str) -> String {
    let ts = chrono::Utc::now().format("%Y%m%d_%H%M%S");
    format!("export_{}.{}", ts, format)
}
