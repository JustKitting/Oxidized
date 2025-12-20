//! VAE encode/decode roundtrip test with a real image
//!
//! This example demonstrates:
//! 1. Loading an image
//! 2. Encoding to latent space
//! 3. Decoding back to image
//! 4. Saving the result

use oxidized::functional::ai::{SdVae, SdVaeConfig};
use burn::backend::wgpu::{Wgpu, WgpuDevice};
use burn::prelude::*;
use image::{DynamicImage, RgbImage, GenericImageView};

type Backend = Wgpu;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("=== VAE Encode/Decode Roundtrip ===\n");

    // Initialize WGPU backend - use Blackwell GPU (index 0)
    let device = WgpuDevice::DiscreteGpu(0);
    println!("Using device: {:?} (Blackwell)", device);

    // Create VAE
    let config = SdVaeConfig::new();
    let vae: SdVae<Backend> = SdVae::new(&device, &config);
    println!("VAE created with random weights\n");

    // Create a test image (256x256 - WGPU buffer limit prevents larger sizes with current architecture)
    // TODO: Implement tiled processing for larger images
    let width = 256;
    let height = 256;

    println!("Creating {}x{} test image...", width, height);

    // Create RGB image data
    let mut img_data = vec![0u8; (width * height * 3) as usize];
    for y in 0..height {
        for x in 0..width {
            let idx = ((y * width + x) * 3) as usize;
            // Red gradient horizontal
            img_data[idx] = (x as f32 / width as f32 * 255.0) as u8;
            // Green gradient vertical
            img_data[idx + 1] = (y as f32 / height as f32 * 255.0) as u8;
            // Blue: diagonal
            img_data[idx + 2] = ((x + y) as f32 / (width + height) as f32 * 255.0) as u8;
        }
    }

    // Save input image
    let input_img = RgbImage::from_raw(width, height, img_data.clone())
        .ok_or("Failed to create image")?;
    input_img.save("/tmp/vae_input.png")?;
    println!("Saved input image to /tmp/vae_input.png");

    // Convert to tensor [1, 3, H, W] with values in [0, 255]
    let batch_size = 1;
    let channels = 3;

    // Reorder from HWC to CHW
    let mut tensor_data = Vec::with_capacity((batch_size * channels * height * width) as usize);
    for c in 0..channels {
        for y in 0..height {
            for x in 0..width {
                let idx = ((y * width + x) * 3 + c) as usize;
                tensor_data.push(img_data[idx] as f32);
            }
        }
    }

    let input: Tensor<Backend, 4> = Tensor::<Backend, 1>::from_floats(tensor_data.as_slice(), &device)
        .reshape([batch_size as usize, channels as usize, height as usize, width as usize]);

    println!("Input tensor shape: {:?}", input.dims());

    // Encode to latent space
    println!("\nEncoding to latent space...");
    let latents = vae.encode_deterministic(input.clone());
    println!("Latent shape: {:?}", latents.dims());

    // Decode back to image
    println!("\nDecoding from latent space...");
    let reconstructed = vae.decode(latents);
    println!("Reconstructed shape: {:?}", reconstructed.dims());

    // Convert tensor back to image
    let output_data = reconstructed.to_data();
    let output_floats: Vec<f32> = output_data.to_vec().unwrap();

    // Reorder from CHW to HWC
    let mut output_rgb = vec![0u8; (width * height * 3) as usize];
    for c in 0..channels {
        for y in 0..height {
            for x in 0..width {
                let tensor_idx = (c * height * width + y * width + x) as usize;
                let img_idx = ((y * width + x) * 3 + c) as usize;
                output_rgb[img_idx] = output_floats[tensor_idx].clamp(0.0, 255.0) as u8;
            }
        }
    }

    // Save output image
    let output_img = RgbImage::from_raw(width, height, output_rgb)
        .ok_or("Failed to create output image")?;
    output_img.save("/tmp/vae_output.png")?;
    println!("Saved output image to /tmp/vae_output.png");

    // Compute PSNR (Peak Signal-to-Noise Ratio)
    let diff = (input.clone() - reconstructed).abs();
    let mse = (diff.clone() * diff).mean();
    let mse_val: f32 = mse.to_data().to_vec::<f32>().unwrap()[0];
    let psnr = 10.0 * (255.0_f32 * 255.0 / mse_val).log10();
    println!("\nReconstruction PSNR: {:.2} dB", psnr);
    println!("(Note: Random weights produce low PSNR. Loaded weights should give >30 dB)");

    println!("\n=== Done! ===");
    println!("Input: /tmp/vae_input.png");
    println!("Output: /tmp/vae_output.png");

    Ok(())
}
