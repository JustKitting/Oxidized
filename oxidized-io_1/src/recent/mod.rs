//! Recent files management.

use std::path::PathBuf;
use std::fs;

use crate::error::IoResult;
use crate::paths;

fn recent_file_path() -> PathBuf {
    paths::default_save_dir().join("recent_projects.txt")
}

pub fn get(max: usize) -> IoResult<Vec<PathBuf>> {
    let path = recent_file_path();
    if !path.exists() { return Ok(Vec::new()); }

    let content = fs::read_to_string(&path)?;
    let paths: Vec<PathBuf> = content
        .lines()
        .take(max)
        .filter_map(|line| {
            let p = PathBuf::from(line);
            if p.exists() { Some(p) } else { None }
        })
        .collect();
    Ok(paths)
}

pub fn add(file_path: &std::path::Path, max: usize) -> IoResult<()> {
    paths::ensure_dir(&paths::default_save_dir())?;

    let mut recent = get(max).unwrap_or_default();
    recent.retain(|p| p != file_path);
    recent.insert(0, file_path.to_path_buf());
    recent.truncate(max);

    let content: String = recent.iter()
        .map(|p| p.to_string_lossy().to_string())
        .collect::<Vec<_>>()
        .join("\n");

    fs::write(recent_file_path(), content)?;
    Ok(())
}
