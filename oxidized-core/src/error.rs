//! Error handling and validation for Oxidized
//!
//! Pure error types without ECS dependencies.

use thiserror::Error;

/// Comprehensive error type for Oxidized operations
#[derive(Error, Debug)]
pub enum OxidizedError {
    /// Image-related errors
    #[error("Image error: {0}")]
    Image(#[from] image::ImageError),

    /// I/O related errors
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),

    /// Validation errors
    #[error("Validation error: {message}")]
    Validation { message: String },

    /// Dimension errors
    #[error("Dimension error: {message}")]
    Dimension { message: String },

    /// Layer errors
    #[error("Layer error: {0}")]
    Layer(String),

    /// Rendering errors
    #[error("Rendering error: {0}")]
    Rendering(String),

    /// Canvas errors
    #[error("Canvas error: {message}")]
    Canvas { message: String },

    /// Brush errors
    #[error("Brush error: {message}")]
    Brush { message: String },

    /// History/undo errors
    #[error("History error: {message}")]
    History { message: String },
}

impl OxidizedError {
    pub fn validation<T: Into<String>>(message: T) -> Self {
        Self::Validation { message: message.into() }
    }

    pub fn dimension<T: Into<String>>(message: T) -> Self {
        Self::Dimension { message: message.into() }
    }

    pub fn layer<T: Into<String>>(message: T) -> Self {
        Self::Layer(message.into())
    }

    pub fn rendering<T: Into<String>>(message: T) -> Self {
        Self::Rendering(message.into())
    }

    pub fn canvas<T: Into<String>>(message: T) -> Self {
        Self::Canvas { message: message.into() }
    }

    pub fn brush<T: Into<String>>(message: T) -> Self {
        Self::Brush { message: message.into() }
    }

    pub fn history<T: Into<String>>(message: T) -> Self {
        Self::History { message: message.into() }
    }
}

/// Result type alias for Oxidized operations
pub type OxidizedResult<T> = Result<T, OxidizedError>;

/// Validation utilities for image dimensions
pub mod validation {
    use super::*;

    const MAX_IMAGE_DIMENSION: u32 = 16384;
    const MIN_IMAGE_DIMENSION: u32 = 1;
    const MAX_CANVAS_DIMENSION: u32 = 32768;
    const MIN_CANVAS_DIMENSION: u32 = 1;

    pub fn validate_image_dimensions(width: u32, height: u32) -> OxidizedResult<()> {
        if width < MIN_IMAGE_DIMENSION || height < MIN_IMAGE_DIMENSION {
            return Err(OxidizedError::dimension(format!(
                "Image dimensions {}x{} are too small (minimum: {}x{})",
                width, height, MIN_IMAGE_DIMENSION, MIN_IMAGE_DIMENSION
            )));
        }

        if width > MAX_IMAGE_DIMENSION || height > MAX_IMAGE_DIMENSION {
            return Err(OxidizedError::dimension(format!(
                "Image dimensions {}x{} are too large (maximum: {}x{})",
                width, height, MAX_IMAGE_DIMENSION, MAX_IMAGE_DIMENSION
            )));
        }

        let aspect_ratio = width as f64 / height as f64;
        if !(0.001..=1000.0).contains(&aspect_ratio) {
            return Err(OxidizedError::dimension(format!(
                "Image aspect ratio {} is too extreme",
                aspect_ratio
            )));
        }

        Ok(())
    }

    pub fn validate_canvas_dimensions(width: u32, height: u32) -> OxidizedResult<()> {
        if width < MIN_CANVAS_DIMENSION || height < MIN_CANVAS_DIMENSION {
            return Err(OxidizedError::dimension(format!(
                "Canvas dimensions {}x{} are too small",
                width, height
            )));
        }

        if width > MAX_CANVAS_DIMENSION || height > MAX_CANVAS_DIMENSION {
            return Err(OxidizedError::dimension(format!(
                "Canvas dimensions {}x{} are too large",
                width, height
            )));
        }

        Ok(())
    }

    pub fn validate_layer_index(index: usize, layer_count: usize) -> OxidizedResult<()> {
        if index >= layer_count {
            return Err(OxidizedError::layer(format!(
                "Layer index {} is out of bounds (valid range: 0 to {})",
                index, layer_count.saturating_sub(1)
            )));
        }
        Ok(())
    }

    pub fn validate_brush_parameters(size: f32, hardness: f32, opacity: f32) -> OxidizedResult<()> {
        if size <= 0.0 || size > 1000.0 {
            return Err(OxidizedError::brush("Brush size must be between 0 and 1000"));
        }
        if !(0.0..=1.0).contains(&hardness) {
            return Err(OxidizedError::brush("Brush hardness must be between 0.0 and 1.0"));
        }
        if !(0.0..=1.0).contains(&opacity) {
            return Err(OxidizedError::brush("Brush opacity must be between 0.0 and 1.0"));
        }
        Ok(())
    }

    pub fn validate_zoom_level(zoom: f32) -> OxidizedResult<()> {
        if zoom <= 0.0 || zoom > 100.0 {
            return Err(OxidizedError::canvas("Zoom level must be between 0 and 100"));
        }
        Ok(())
    }

    pub fn validate_file_path(path: &str) -> OxidizedResult<()> {
        if path.is_empty() {
            return Err(OxidizedError::validation("File path cannot be empty"));
        }

        if path.contains("..") || path.contains("~") {
            return Err(OxidizedError::validation("File path contains unsafe characters"));
        }

        let extension = std::path::Path::new(path)
            .extension()
            .and_then(|ext| ext.to_str())
            .unwrap_or("");

        match extension.to_lowercase().as_str() {
            "png" | "jpg" | "jpeg" | "gif" | "bmp" | "tiff" | "tif" | "webp" => Ok(()),
            _ => Err(OxidizedError::validation(format!(
                "Unsupported file extension: {}",
                extension
            ))),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_validate_image_dimensions() {
        assert!(validation::validate_image_dimensions(100, 100).is_ok());
        assert!(validation::validate_image_dimensions(0, 100).is_err());
        assert!(validation::validate_image_dimensions(20000, 100).is_err());
    }

    #[test]
    fn test_validate_brush_parameters() {
        assert!(validation::validate_brush_parameters(10.0, 0.5, 1.0).is_ok());
        assert!(validation::validate_brush_parameters(-1.0, 0.5, 1.0).is_err());
    }
}
