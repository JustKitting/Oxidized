//! Pure image I/O operations for oxidized-core.
//!
//! Load/save images without ECS dependencies.

use image::{DynamicImage, ImageError, RgbaImage};
use crate::image::{ImageBuffer, ImageLayer, BlendMode};

/// Load an image from a file path
pub fn load_image(path: &str) -> Result<ImageBuffer, ImageError> {
    let img = image::open(path)?;
    let rgba_img = img.to_rgba8();
    let (width, height) = (rgba_img.width(), rgba_img.height());
    Ok(ImageBuffer::from_raw(width, height, rgba_img.into_raw()))
}

/// Save an ImageBuffer to a file
pub fn save_image(buffer: &ImageBuffer, path: &str) -> Result<(), ImageError> {
    let data: Vec<u8> = buffer.data.iter().cloned().collect();
    let img = RgbaImage::from_raw(buffer.width, buffer.height, data)
        .ok_or_else(|| ImageError::Parameter(
            image::error::ParameterError::from_kind(
                image::error::ParameterErrorKind::Generic("Invalid image data".into())
            )
        ))?;
    img.save(path)
}

/// Convert DynamicImage to ImageBuffer
pub fn dynamic_image_to_buffer(img: DynamicImage) -> ImageBuffer {
    let rgba = img.to_rgba8();
    let (w, h) = (rgba.width(), rgba.height());
    ImageBuffer::from_raw(w, h, rgba.into_raw())
}

/// Create empty transparent buffer
pub fn create_empty_buffer(width: u32, height: u32) -> ImageBuffer {
    ImageBuffer::new(width, height)
}

/// Load image as a layer
pub fn load_image_as_layer(path: &str) -> Result<ImageLayer, ImageError> {
    let buffer = load_image(path)?;
    Ok(ImageLayer {
        buffer,
        opacity: 1.0,
        blend_mode: BlendMode::Normal,
    })
}

/// Load image from bytes
pub fn load_image_from_bytes(bytes: &[u8]) -> Result<ImageBuffer, ImageError> {
    let img = image::load_from_memory(bytes)?;
    Ok(dynamic_image_to_buffer(img))
}

/// Get image format from path extension
pub fn get_image_format(path: &str) -> Result<image::ImageFormat, ImageError> {
    let ext = std::path::Path::new(path)
        .extension()
        .and_then(|e| e.to_str())
        .ok_or_else(|| ImageError::Unsupported(
            image::error::UnsupportedError::from_format_and_kind(
                image::error::ImageFormatHint::Unknown,
                image::error::UnsupportedErrorKind::Format(image::error::ImageFormatHint::Unknown)
            )
        ))?;

    match ext.to_lowercase().as_str() {
        "png" => Ok(image::ImageFormat::Png),
        "jpg" | "jpeg" => Ok(image::ImageFormat::Jpeg),
        "bmp" => Ok(image::ImageFormat::Bmp),
        "tiff" | "tif" => Ok(image::ImageFormat::Tiff),
        "webp" => Ok(image::ImageFormat::WebP),
        _ => Err(ImageError::Unsupported(
            image::error::UnsupportedError::from_format_and_kind(
                image::error::ImageFormatHint::Unknown,
                image::error::UnsupportedErrorKind::Format(image::error::ImageFormatHint::Unknown)
            )
        )),
    }
}

/// Resize buffer using Lanczos3 filter
pub fn resize_buffer(buffer: &ImageBuffer, new_width: u32, new_height: u32) -> Result<ImageBuffer, ImageError> {
    let data: Vec<u8> = buffer.data.iter().cloned().collect();
    let img = RgbaImage::from_raw(buffer.width, buffer.height, data)
        .ok_or_else(|| ImageError::Parameter(
            image::error::ParameterError::from_kind(
                image::error::ParameterErrorKind::Generic("Invalid image data".into())
            )
        ))?;

    let resized = image::imageops::resize(&img, new_width, new_height, image::imageops::FilterType::Lanczos3);
    Ok(ImageBuffer::from_raw(new_width, new_height, resized.into_raw()))
}

/// Crop buffer to rectangle
pub fn crop_buffer(buffer: &ImageBuffer, x: u32, y: u32, width: u32, height: u32) -> Result<ImageBuffer, ImageError> {
    if x + width > buffer.width || y + height > buffer.height {
        return Err(ImageError::Parameter(
            image::error::ParameterError::from_kind(
                image::error::ParameterErrorKind::Generic("Crop exceeds bounds".into())
            )
        ));
    }

    let data: Vec<u8> = buffer.data.iter().cloned().collect();
    let mut img = RgbaImage::from_raw(buffer.width, buffer.height, data)
        .ok_or_else(|| ImageError::Parameter(
            image::error::ParameterError::from_kind(
                image::error::ParameterErrorKind::Generic("Invalid image data".into())
            )
        ))?;

    let cropped = image::imageops::crop(&mut img, x, y, width, height).to_image();
    Ok(ImageBuffer::from_raw(width, height, cropped.into_raw()))
}
