//! Image import operations.

use std::path::Path;

use crate::buffer::ImageBuffer;
use crate::error::{IoError, IoResult};

pub fn load(path: &Path) -> IoResult<ImageBuffer> {
    if !path.exists() {
        return Err(IoError::FileNotFound(path.to_path_buf()));
    }
    let img = image::open(path)?;
    let rgba = img.to_rgba8();
    let (w, h) = rgba.dimensions();
    Ok(ImageBuffer::from_raw(w, h, rgba.into_raw()))
}

pub fn load_bytes(data: &[u8]) -> IoResult<ImageBuffer> {
    let img = image::load_from_memory(data)?;
    let rgba = img.to_rgba8();
    let (w, h) = rgba.dimensions();
    Ok(ImageBuffer::from_raw(w, h, rgba.into_raw()))
}

pub fn get_format(path: &Path) -> IoResult<image::ImageFormat> {
    let ext = path.extension()
        .and_then(|e| e.to_str())
        .ok_or_else(|| IoError::InvalidFormat("No extension".into()))?;

    match ext.to_lowercase().as_str() {
        "png" => Ok(image::ImageFormat::Png),
        "jpg" | "jpeg" => Ok(image::ImageFormat::Jpeg),
        "bmp" => Ok(image::ImageFormat::Bmp),
        "tiff" | "tif" => Ok(image::ImageFormat::Tiff),
        "webp" => Ok(image::ImageFormat::WebP),
        _ => Err(IoError::InvalidFormat(ext.into())),
    }
}

pub fn validate_dimensions(width: u32, height: u32) -> IoResult<()> {
    const MAX: u32 = 16384;
    const MIN: u32 = 1;
    if width < MIN || height < MIN {
        return Err(IoError::InvalidProjectData("Dimensions too small".into()));
    }
    if width > MAX || height > MAX {
        return Err(IoError::InvalidProjectData("Dimensions too large".into()));
    }
    Ok(())
}
