//! File operations for Oxidized
//! Provides comprehensive save/load functionality with error handling

use std::path::{Path, PathBuf};
use std::fs;
use std::io::{self, Write};

use thiserror::Error;
use bevy::prelude::Resource;
use crate::SavedProject;
use crate::components::ImageBuffer;

#[derive(Error, Debug)]
pub enum FileOperationError {
    #[error("IO error: {0}")]
    Io(#[from] io::Error),
    #[error("Serialization error: {0}")]
    Serialization(#[from] serde_json::Error),
    #[error("Image processing error: {0}")]
    ImageProcessing(String),
    #[error("Invalid file format: {0}")]
    InvalidFormat(String),
    #[error("File not found: {0}")]
    FileNotFound(PathBuf),
    #[error("Permission denied: {0}")]
    PermissionDenied(PathBuf),
    #[error("Invalid project data")]
    InvalidProjectData,
}

/// Result type for file operations
pub type FileResult<T> = Result<T, FileOperationError>;

/// File operations structure
#[derive(Debug, Clone)]
pub struct FileOperations {
    default_save_dir: PathBuf,
    supported_image_formats: Vec<&'static str>,
    #[allow(dead_code)]
    supported_project_formats: Vec<&'static str>,
}

impl FileOperations {
    /// Create a new FileOperations instance
    pub fn new() -> Self {
        let default_save_dir = dirs::document_dir()
            .unwrap_or_else(|| PathBuf::from("."))
            .join("SavedProjects");

        FileOperations {
            default_save_dir,
            supported_image_formats: vec!["png", "jpg", "jpeg", "bmp", "tiff", "webp"],
            supported_project_formats: vec!["oxidized"],
        }
    }

    /// Get the default save location
    pub fn suggest_save_location(&self) -> PathBuf {
        if !self.default_save_dir.exists() {
            let _ = fs::create_dir_all(&self.default_save_dir);
        }
        self.default_save_dir.clone()
    }

    /// Generate default project filename
    pub fn get_default_project_name(&self) -> String {
        use chrono::Utc;
        let timestamp = Utc::now().format("%Y%m%d_%H%M%S");
        format!("project_{}.oxidized", timestamp)
    }

    /// Validate project structure before saving
    pub fn validate_project_file(&self, project: &SavedProject) -> FileResult<()> {
        if project.canvas.width == 0 || project.canvas.height == 0 {
            return Err(FileOperationError::InvalidProjectData);
        }

        if project.layers.is_empty() {
            return Err(FileOperationError::InvalidProjectData);
        }

        for layer in &project.layers {
            if layer.name.is_empty() {
                return Err(FileOperationError::InvalidProjectData);
            }
            if layer.opacity < 0.0 || layer.opacity > 1.0 {
                return Err(FileOperationError::InvalidProjectData);
            }
            let expected_size = (project.canvas.width * project.canvas.height * 4) as usize;
            if layer.image_data.len() != expected_size {
                return Err(FileOperationError::InvalidProjectData);
            }
        }

        if project.brush.size < 0.0 || project.brush.size > 1000.0 {
            return Err(FileOperationError::InvalidProjectData);
        }
        if project.brush.hardness < 0.0 || project.brush.hardness > 1.0 {
            return Err(FileOperationError::InvalidProjectData);
        }
        if project.brush.opacity < 0.0 || project.brush.opacity > 1.0 {
            return Err(FileOperationError::InvalidProjectData);
        }

        Ok(())
    }

    /// Save project to file with backup
    pub fn save_project(&self, project: &SavedProject, file_path: &Path) -> FileResult<()> {
        self.validate_project_file(project)?;

        if file_path.exists() {
            let backup_path = self.create_backup_path(file_path);
            fs::copy(file_path, &backup_path)?;
        }

        let json_data = serde_json::to_string_pretty(project)?;

        let temp_path = file_path.with_extension("tmp");
        {
            let mut file = fs::File::create(&temp_path)?;
            file.write_all(json_data.as_bytes())?;
            file.flush()?;
        }

        fs::rename(&temp_path, file_path)?;

        println!("Project saved successfully to: {:?}", file_path);
        Ok(())
    }

    /// Load project from file
    pub fn load_project(&self, file_path: &Path) -> FileResult<SavedProject> {
        if !file_path.exists() {
            return Err(FileOperationError::FileNotFound(file_path.to_path_buf()));
        }

        let json_data = fs::read_to_string(file_path)?;
        let project: SavedProject = serde_json::from_str(&json_data)?;

        self.validate_project_file(&project)?;

        println!("Project loaded successfully from: {:?}", file_path);
        Ok(project)
    }

    /// Export image buffer to various formats
    pub fn export_image(&self, image_buffer: &ImageBuffer, file_path: &Path) -> FileResult<()> {
        let format = file_path
            .extension()
            .and_then(|s| s.to_str())
            .ok_or_else(|| FileOperationError::InvalidFormat("No file extension".to_string()))?;

        if !self.supported_image_formats.contains(&format) {
            return Err(FileOperationError::InvalidFormat(format.to_string()));
        }

        let img_buffer = image::RgbaImage::from_raw(
            image_buffer.width,
            image_buffer.height,
            image_buffer.data.iter().cloned().collect::<Vec<u8>>(),
        ).ok_or_else(|| FileOperationError::ImageProcessing("Failed to create image buffer".to_string()))?;

        match format {
            "png" => img_buffer.save_with_format(file_path, image::ImageFormat::Png),
            "jpg" | "jpeg" => img_buffer.save_with_format(file_path, image::ImageFormat::Jpeg),
            "bmp" => img_buffer.save_with_format(file_path, image::ImageFormat::Bmp),
            "tiff" => img_buffer.save_with_format(file_path, image::ImageFormat::Tiff),
            "webp" => img_buffer.save_with_format(file_path, image::ImageFormat::WebP),
            _ => return Err(FileOperationError::InvalidFormat(format.to_string())),
        }
        .map_err(|e| FileOperationError::ImageProcessing(e.to_string()))?;

        println!("Image exported successfully to: {:?}", file_path);
        Ok(())
    }

    /// Create backup path for file
    fn create_backup_path(&self, file_path: &Path) -> PathBuf {
        use chrono::Utc;
        let timestamp = Utc::now().format("%Y%m%d_%H%M%S");
        let stem = file_path
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("backup");
        let extension = file_path
            .extension()
            .and_then(|s| s.to_str())
            .unwrap_or("");

        file_path
            .parent()
            .unwrap_or_else(|| Path::new("."))
            .join(format!("{}_backup_{}.{}", stem, timestamp, extension))
    }
}

impl Default for FileOperations {
    fn default() -> Self {
        Self::new()
    }
}

/// Resource to track current file path
#[derive(Resource)]
pub struct CurrentFilePath {
    pub path: Option<PathBuf>,
    pub is_modified: bool,
}

impl Default for CurrentFilePath {
    fn default() -> Self {
        Self::new()
    }
}

impl CurrentFilePath {
    pub fn new() -> Self {
        CurrentFilePath {
            path: None,
            is_modified: false,
        }
    }

    pub fn set_path<P: AsRef<Path>>(&mut self, path: P) {
        self.path = Some(path.as_ref().to_path_buf());
        self.is_modified = false;
    }

    pub fn mark_modified(&mut self) {
        self.is_modified = true;
    }

    pub fn mark_saved(&mut self) {
        self.is_modified = false;
    }

    pub fn clear(&mut self) {
        self.path = None;
        self.is_modified = false;
    }

    pub fn get_filename(&self) -> Option<String> {
        self.path.as_ref().map(|p| {
            p.file_name()
                .and_then(|name| name.to_str())
                .unwrap_or("Untitled")
                .to_string()
        })
    }
}
