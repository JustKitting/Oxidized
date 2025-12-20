//! File operation error types.

use std::path::PathBuf;
use thiserror::Error;

#[derive(Error, Debug)]
pub enum IoError {
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),

    #[error("Serialization error: {0}")]
    Serialization(#[from] serde_json::Error),

    #[error("Image processing error: {0}")]
    ImageProcessing(String),

    #[error("Invalid file format: {0}")]
    InvalidFormat(String),

    #[error("File not found: {0}")]
    FileNotFound(PathBuf),

    #[error("Invalid project data: {0}")]
    InvalidProjectData(String),

    #[error("Image error: {0}")]
    Image(#[from] image::ImageError),
}

pub type IoResult<T> = Result<T, IoError>;
