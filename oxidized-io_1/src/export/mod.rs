//! Image export operations.

use std::path::Path;
use std::fs;

use crate::buffer::ImageBuffer;
use crate::error::{IoError, IoResult};

pub const SUPPORTED_FORMATS: &[&str] = &["png", "jpg", "jpeg", "bmp", "tiff", "webp"];

pub fn is_supported(ext: &str) -> bool {
    SUPPORTED_FORMATS.contains(&ext.to_lowercase().as_str())
}

pub fn validate_buffer(width: u32, height: u32, len: usize) -> IoResult<()> {
    let expected = (width as usize) * (height as usize) * 4;
    if len != expected {
        return Err(IoError::InvalidProjectData(format!("Buffer size mismatch: expected {}, got {}", expected, len)));
    }
    if width == 0 || height == 0 {
        return Err(IoError::InvalidProjectData("Invalid dimensions".into()));
    }
    Ok(())
}

pub fn export(buffer: &ImageBuffer, path: &Path) -> IoResult<()> {
    let ext = path.extension()
        .and_then(|s| s.to_str())
        .ok_or_else(|| IoError::InvalidFormat("No extension".into()))?;

    if !is_supported(ext) {
        return Err(IoError::InvalidFormat(ext.into()));
    }

    validate_buffer(buffer.width, buffer.height, buffer.data.len())?;

    let data = buffer.to_vec();
    let img = image::RgbaImage::from_raw(buffer.width, buffer.height, data)
        .ok_or_else(|| IoError::ImageProcessing("Failed to create image".into()))?;

    let format = match ext.to_lowercase().as_str() {
        "png" => image::ImageFormat::Png,
        "jpg" | "jpeg" => image::ImageFormat::Jpeg,
        "bmp" => image::ImageFormat::Bmp,
        "tiff" => image::ImageFormat::Tiff,
        "webp" => image::ImageFormat::WebP,
        _ => return Err(IoError::InvalidFormat(ext.into())),
    };

    img.save_with_format(path, format)
        .map_err(|e| IoError::ImageProcessing(e.to_string()))?;
    Ok(())
}

pub fn export_png(buffer: &ImageBuffer, path: &Path) -> IoResult<()> {
    let path = if path.extension().is_some() { path.to_path_buf() } else { path.with_extension("png") };
    export(buffer, &path)
}

pub fn export_jpeg(buffer: &ImageBuffer, path: &Path, quality: u8) -> IoResult<()> {
    validate_buffer(buffer.width, buffer.height, buffer.data.len())?;

    let data = buffer.to_vec();
    let img = image::RgbaImage::from_raw(buffer.width, buffer.height, data)
        .ok_or_else(|| IoError::ImageProcessing("Failed to create image".into()))?;

    let rgb = image::DynamicImage::ImageRgba8(img).to_rgb8();
    let file = fs::File::create(path)?;
    let mut encoder = image::codecs::jpeg::JpegEncoder::new_with_quality(file, quality);
    encoder.encode(rgb.as_raw(), rgb.width(), rgb.height(), image::ExtendedColorType::Rgb8)?;
    Ok(())
}
