//! Image buffer operations.

use crate::buffer::ImageBuffer;
use crate::error::{IoError, IoResult};
use crate::import::validate_dimensions;

pub fn resize(buf: &ImageBuffer, w: u32, h: u32) -> IoResult<ImageBuffer> {
    validate_dimensions(w, h)?;
    let data = buf.to_vec();
    let img = image::RgbaImage::from_raw(buf.width, buf.height, data)
        .ok_or_else(|| IoError::ImageProcessing("Invalid image data".into()))?;
    let resized = image::imageops::resize(&img, w, h, image::imageops::FilterType::Lanczos3);
    Ok(ImageBuffer::from_raw(w, h, resized.into_raw()))
}

pub fn crop(buf: &ImageBuffer, x: u32, y: u32, w: u32, h: u32) -> IoResult<ImageBuffer> {
    if x + w > buf.width || y + h > buf.height {
        return Err(IoError::InvalidProjectData("Crop exceeds bounds".into()));
    }
    let data = buf.to_vec();
    let mut img = image::RgbaImage::from_raw(buf.width, buf.height, data)
        .ok_or_else(|| IoError::ImageProcessing("Invalid image data".into()))?;
    let cropped = image::imageops::crop(&mut img, x, y, w, h).to_image();
    Ok(ImageBuffer::from_raw(w, h, cropped.into_raw()))
}

pub fn composite(layers: Vec<(ImageBuffer, f32, bool)>) -> ImageBuffer {
    if layers.is_empty() { return ImageBuffer::new(1, 1); }
    layers.iter()
        .find(|(_, _, vis)| *vis)
        .map(|(buf, _, _)| buf.clone())
        .unwrap_or_else(|| layers[0].0.clone())
}
