//! Auto-save functionality.

use std::path::PathBuf;
use std::fs;

use crate::error::IoResult;
use crate::paths;
use crate::project::{self, ProjectData, PROJECT_EXTENSION};

fn autosave_dir() -> PathBuf {
    paths::default_save_dir().join("autosaves")
}

pub fn save(proj: &ProjectData, base_name: &str) -> IoResult<PathBuf> {
    let dir = autosave_dir();
    paths::ensure_dir(&dir)?;

    let ts = chrono::Utc::now().format("%Y%m%d_%H%M%S");
    let name = format!("{}_autosave_{}.{}", base_name, ts, PROJECT_EXTENSION);
    let path = dir.join(name);

    project::save(proj, &path)?;
    Ok(path)
}

pub fn cleanup(base_name: &str, keep: usize) -> IoResult<()> {
    let dir = autosave_dir();
    if !dir.exists() { return Ok(()); }

    let pattern = format!("{}_autosave_", base_name);
    let mut saves: Vec<_> = fs::read_dir(&dir)?
        .filter_map(|e| {
            let e = e.ok()?;
            let name = e.file_name().to_string_lossy().into_owned();
            if name.starts_with(&pattern) && name.ends_with(&format!(".{}", PROJECT_EXTENSION)) {
                Some((e.path(), e.metadata().ok()?.modified().ok()?))
            } else {
                None
            }
        })
        .collect();

    saves.sort_by(|a, b| b.1.cmp(&a.1));

    for (path, _) in saves.into_iter().skip(keep) {
        let _ = fs::remove_file(path);
    }
    Ok(())
}
