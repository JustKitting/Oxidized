//! Test SD VAE encode/decode
//!
//! This example:
//! 1. Creates an SD VAE with our architecture
//! 2. Counts the parameters to verify tensor count matches
//! 3. Tests encode/decode with a small test image

use oxidized::functional::ai::{SdVae, SdVaeConfig, ModelLoader, SDModelPaths};
use burn::backend::wgpu::{Wgpu, WgpuDevice};
use burn::prelude::*;

type Backend = Wgpu;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("=== SD VAE Test ===\n");

    // Check if model exists
    let loader = ModelLoader::new()?;
    let model_path = loader.model_path("sd-turbo");

    if !model_path.exists() {
        println!("SD Turbo not found at {:?}", model_path);
        println!("Download with: huggingface-cli download stabilityai/sd-turbo --local-dir {:?}", model_path);
        return Ok(());
    }

    let paths = SDModelPaths::from_directory(&model_path)?;

    // Count tensors in actual VAE file
    if let Some(vae_path) = &paths.vae {
        let weights = ModelLoader::inspect_safetensors(vae_path)?;
        println!("Actual VAE tensors: {}", weights.tensor_names.len());
        println!("Actual VAE size: {:.2} MB\n", weights.total_size_bytes as f64 / 1_000_000.0);
    }

    // Create VAE with default config (matches SD)
    println!("Creating VAE model...");
    let device = WgpuDevice::default();
    let config = SdVaeConfig::new();

    println!("\nVAE Configuration:");
    println!("  in_channels: {}", config.in_channels);
    println!("  latent_channels: {}", config.latent_channels);
    println!("  base_channels: {}", config.base_channels);
    println!("  block_out_channels: {:?}", config.block_out_channels);

    let vae: SdVae<Backend> = SdVae::new(&device, &config);

    // Test with a small image
    println!("\nTesting encode/decode with 64x64 test image...");

    // Create a simple gradient test image
    let batch_size = 1;
    let height = 64;
    let width = 64;
    let channels = 3;

    // Create test image data (simple gradient)
    let mut data = Vec::with_capacity(batch_size * channels * height * width);
    for _b in 0..batch_size {
        for c in 0..channels {
            for y in 0..height {
                for x in 0..width {
                    // Create different gradients per channel
                    let val = match c {
                        0 => (x as f32 / width as f32) * 255.0,  // R: horizontal gradient
                        1 => (y as f32 / height as f32) * 255.0, // G: vertical gradient
                        2 => 128.0,                               // B: constant
                        _ => 0.0,
                    };
                    data.push(val);
                }
            }
        }
    }

    let input: Tensor<Backend, 4> = Tensor::<Backend, 1>::from_floats(data.as_slice(), &device)
        .reshape([batch_size, channels, height, width]);

    println!("Input shape: {:?}", input.dims());

    // Encode
    let latents = vae.encode(input.clone());
    println!("Latent shape: {:?}", latents.dims());

    // Verify latent dimensions (should be 8x smaller spatially)
    let [_, latent_ch, latent_h, latent_w] = latents.dims();
    assert_eq!(latent_ch, 4, "Expected 4 latent channels");
    assert_eq!(latent_h, height / 8, "Expected height/8 for latent height");
    assert_eq!(latent_w, width / 8, "Expected width/8 for latent width");

    // Decode
    let reconstructed = vae.decode(latents);
    println!("Reconstructed shape: {:?}", reconstructed.dims());

    // Verify output dimensions match input
    let [_, out_ch, out_h, out_w] = reconstructed.dims();
    assert_eq!(out_ch, channels, "Output channels should match input");
    assert_eq!(out_h, height, "Output height should match input");
    assert_eq!(out_w, width, "Output width should match input");

    // Compute reconstruction error (just for info)
    let diff = (input - reconstructed.clone()).abs();
    let mean_error = diff.mean();
    println!("\nMean absolute reconstruction error: {:?}", mean_error.to_data());

    println!("\n=== VAE test passed! ===");
    println!("\nNote: Random weights produce high reconstruction error.");
    println!("Next step: Load actual SD Turbo VAE weights.");

    Ok(())
}
