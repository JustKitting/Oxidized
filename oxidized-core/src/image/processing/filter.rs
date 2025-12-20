//! Convolution-based image filters.
//!
//! Filters work by applying kernels to pixel neighborhoods.
//! All filters compose: kernel → convolution → buffer operation.
//!
//! Uses Channel for type-safe saturation instead of raw clamping.

use crate::image::buffer::ImageBuffer;
use crate::primitives::Channel;
use super::color::to_grayscale;

/// A convolution kernel
#[derive(Debug, Clone)]
pub struct Kernel {
    pub data: Vec<f32>,
    pub size: usize,
}

impl Kernel {
    /// Create a kernel from a flat array
    pub fn new(data: Vec<f32>, size: usize) -> Self {
        assert_eq!(data.len(), size * size, "Kernel data must match size");
        Self { data, size }
    }

    /// Create from a slice (convenience)
    pub fn from_slice(data: &[f32], size: usize) -> Self {
        Self::new(data.to_vec(), size)
    }

    /// Generate a Gaussian blur kernel
    pub fn gaussian(size: usize, sigma: f32) -> Self {
        let mut data = Vec::with_capacity(size * size);
        let center = size / 2;
        let sigma_sq = sigma * sigma;
        let two_sigma_sq = 2.0 * sigma_sq;

        for y in 0..size {
            for x in 0..size {
                let dx = x as f32 - center as f32;
                let dy = y as f32 - center as f32;
                let exponent = -(dx * dx + dy * dy) / two_sigma_sq;
                let value = (1.0 / (std::f32::consts::PI * two_sigma_sq)) * exponent.exp();
                data.push(value);
            }
        }

        // Normalize
        let sum: f32 = data.iter().sum();
        data.iter_mut().for_each(|v| *v /= sum);

        Self { data, size }
    }

    /// 3x3 sharpen kernel
    pub fn sharpen() -> Self {
        Self::from_slice(&[
            0.0, -1.0, 0.0,
            -1.0, 5.0, -1.0,
            0.0, -1.0, 0.0,
        ], 3)
    }

    /// 3x3 emboss kernel
    pub fn emboss() -> Self {
        Self::from_slice(&[
            -2.0, -1.0, 0.0,
            -1.0, 1.0, 1.0,
            0.0, 1.0, 2.0,
        ], 3)
    }

    /// 3x3 edge detection kernel (Sobel X)
    pub fn sobel_x() -> Self {
        Self::from_slice(&[
            -1.0, 0.0, 1.0,
            -2.0, 0.0, 2.0,
            -1.0, 0.0, 1.0,
        ], 3)
    }

    /// 3x3 edge detection kernel (Sobel Y)
    pub fn sobel_y() -> Self {
        Self::from_slice(&[
            -1.0, -2.0, -1.0,
            0.0, 0.0, 0.0,
            1.0, 2.0, 1.0,
        ], 3)
    }

    /// 3x3 Laplacian edge detection
    pub fn laplacian() -> Self {
        Self::from_slice(&[
            0.0, -1.0, 0.0,
            -1.0, 4.0, -1.0,
            0.0, -1.0, 0.0,
        ], 3)
    }

    /// 3x3 box blur (simple average)
    pub fn box_blur(size: usize) -> Self {
        let count = (size * size) as f32;
        let data = vec![1.0 / count; size * size];
        Self { data, size }
    }
}

/// Apply a convolution kernel to a buffer
pub fn convolve(buffer: &ImageBuffer, kernel: &Kernel) -> ImageBuffer {
    let half = kernel.size / 2;
    let mut result = Vec::with_capacity(buffer.data.len());

    for y in 0..buffer.height {
        for x in 0..buffer.width {
            let mut r_sum = 0.0f32;
            let mut g_sum = 0.0f32;
            let mut b_sum = 0.0f32;

            for ky in 0..kernel.size {
                for kx in 0..kernel.size {
                    let px = x as i32 + (kx as i32 - half as i32);
                    let py = y as i32 + (ky as i32 - half as i32);

                    if px >= 0 && px < buffer.width as i32 && py >= 0 && py < buffer.height as i32 {
                        let pixel_idx = ((py * buffer.width as i32 + px) * 4) as usize;
                        if pixel_idx + 3 < buffer.data.len() {
                            let weight = kernel.data[ky * kernel.size + kx];
                            r_sum += buffer.data[pixel_idx] as f32 * weight;
                            g_sum += buffer.data[pixel_idx + 1] as f32 * weight;
                            b_sum += buffer.data[pixel_idx + 2] as f32 * weight;
                        }
                    }
                }
            }

            let pixel_idx = ((y * buffer.width + x) * 4) as usize;
            let alpha = if pixel_idx + 3 < buffer.data.len() {
                buffer.data[pixel_idx + 3]
            } else {
                255
            };

            result.push(Channel::from_f32(r_sum).value());
            result.push(Channel::from_f32(g_sum).value());
            result.push(Channel::from_f32(b_sum).value());
            result.push(alpha);
        }
    }

    ImageBuffer::from_raw(buffer.width, buffer.height, result)
}

// =============================================================================
// High-level filter operations (composed from convolution)
// =============================================================================

/// Apply Gaussian blur
pub fn gaussian_blur(buffer: &ImageBuffer, sigma: f32) -> ImageBuffer {
    let kernel_size = (sigma * 3.0).ceil() as usize * 2 + 1;
    let kernel_size = kernel_size.clamp(3, 15);
    let kernel = Kernel::gaussian(kernel_size, sigma);
    convolve(buffer, &kernel)
}

/// Apply box blur (fast, simple)
pub fn box_blur(buffer: &ImageBuffer, radius: usize) -> ImageBuffer {
    let size = radius * 2 + 1;
    let kernel = Kernel::box_blur(size);
    convolve(buffer, &kernel)
}

/// Apply sharpen filter
pub fn sharpen(buffer: &ImageBuffer) -> ImageBuffer {
    convolve(buffer, &Kernel::sharpen())
}

/// Apply emboss filter
pub fn emboss(buffer: &ImageBuffer) -> ImageBuffer {
    // Emboss works best on grayscale
    let gray = to_grayscale(buffer);
    let convolved = convolve(&gray, &Kernel::emboss());

    // Add 128 offset to center the values
    let mut result = Vec::with_capacity(convolved.data.len());
    let data_len = convolved.data.len();
    let mut i = 0;
    while i + 3 < data_len {
        result.push(Channel::from_i32(convolved.data[i] as i32 + 128).value());
        result.push(Channel::from_i32(convolved.data[i + 1] as i32 + 128).value());
        result.push(Channel::from_i32(convolved.data[i + 2] as i32 + 128).value());
        result.push(convolved.data[i + 3]);
        i += 4;
    }

    ImageBuffer::from_raw(convolved.width, convolved.height, result)
}

/// Detect edges using Sobel operator
pub fn edge_detect(buffer: &ImageBuffer) -> ImageBuffer {
    let gray = to_grayscale(buffer);
    let gx = convolve(&gray, &Kernel::sobel_x());
    let gy = convolve(&gray, &Kernel::sobel_y());

    let mut result = Vec::with_capacity(buffer.data.len());
    let data_len = buffer.data.len();

    let mut i = 0;
    while i + 3 < data_len {
        let x = gx.data[i] as f32;
        let y = gy.data[i] as f32;
        let magnitude = Channel::from_f32((x * x + y * y).sqrt()).value();
        result.push(magnitude);
        result.push(magnitude);
        result.push(magnitude);
        result.push(buffer.data[i + 3]);
        i += 4;
    }

    ImageBuffer::from_raw(buffer.width, buffer.height, result)
}

/// Apply unsharp mask (sharpen based on blur difference)
pub fn unsharp_mask(buffer: &ImageBuffer, sigma: f32, amount: f32) -> ImageBuffer {
    let blurred = gaussian_blur(buffer, sigma);
    let mut result = Vec::with_capacity(buffer.data.len());

    let data_len = buffer.data.len();
    let mut i = 0;
    while i + 3 < data_len {
        for c in 0..3 {
            let original = buffer.data[i + c] as f32;
            let blur = blurred.data[i + c] as f32;
            let diff = original - blur;
            let sharpened = original + diff * amount;
            result.push(Channel::from_f32(sharpened).value());
        }
        result.push(buffer.data[i + 3]);
        i += 4;
    }

    ImageBuffer::from_raw(buffer.width, buffer.height, result)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_gaussian_kernel_normalized() {
        let kernel = Kernel::gaussian(5, 1.0);
        let sum: f32 = kernel.data.iter().sum();
        assert!((sum - 1.0).abs() < 0.01);
    }

    #[test]
    fn test_box_blur_kernel() {
        let kernel = Kernel::box_blur(3);
        assert_eq!(kernel.data.len(), 9);
        let sum: f32 = kernel.data.iter().sum();
        assert!((sum - 1.0).abs() < 0.01);
    }

    #[test]
    fn test_blur_preserves_dimensions() {
        let buffer = ImageBuffer::new(100, 100);
        let blurred = gaussian_blur(&buffer, 2.0);
        assert_eq!(blurred.width, 100);
        assert_eq!(blurred.height, 100);
    }
}
