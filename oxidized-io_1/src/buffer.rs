//! Minimal image buffer type for I/O operations.
//!
//! This is a simple RGBA buffer used at the serialization boundary.
//! Runtime code should convert to/from oxidized-core's ImageBuffer.

use imbl::Vector;

#[derive(Clone, Debug)]
pub struct ImageBuffer {
    pub width: u32,
    pub height: u32,
    pub data: Vector<u8>,
}

impl ImageBuffer {
    pub fn new(width: u32, height: u32) -> Self {
        let pixel_count = (width as usize) * (height as usize);
        let data = Vector::from_iter((0..pixel_count).flat_map(|_| [255u8, 255, 255, 255]));
        Self { width, height, data }
    }

    pub fn from_raw(width: u32, height: u32, data: Vec<u8>) -> Self {
        Self { width, height, data: Vector::from(data) }
    }

    pub fn to_vec(&self) -> Vec<u8> {
        self.data.iter().cloned().collect()
    }
}
