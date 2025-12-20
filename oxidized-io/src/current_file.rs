//! Current file path tracking.

use std::path::{Path, PathBuf};

#[derive(Clone, Debug, Default)]
pub struct CurrentFile {
    pub path: Option<String>,
    pub is_modified: bool,
}

impl CurrentFile {
    pub fn new() -> Self { Self::default() }

    pub fn set(&mut self, path: &str) {
        self.path = Some(path.to_string());
        self.is_modified = false;
    }

    pub fn mark_modified(&mut self) { self.is_modified = true; }
    pub fn mark_saved(&mut self) { self.is_modified = false; }
    pub fn clear(&mut self) { self.path = None; self.is_modified = false; }

    pub fn filename(&self) -> Option<String> {
        self.path.as_ref().map(|p| {
            Path::new(p).file_name().and_then(|n| n.to_str()).unwrap_or("Untitled").to_string()
        })
    }

    pub fn as_path(&self) -> Option<PathBuf> {
        self.path.as_ref().map(PathBuf::from)
    }
}
