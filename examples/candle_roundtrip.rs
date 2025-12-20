//! Test encode/decode roundtrip with candle VAE
//!
//! This verifies the VAE can accurately reconstruct images.

use oxidized::functional::ai::{
    CandleVae, SdVersion, ModelLoader, SDModelPaths,
    image_to_tensor, tensor_to_image,
};
use candle_core::Device;
use image::{DynamicImage, RgbImage};

fn create_test_image(width: u32, height: u32) -> DynamicImage {
    let mut img = RgbImage::new(width, height);

    for (x, y, pixel) in img.enumerate_pixels_mut() {
        // Create a gradient pattern
        let r = ((x as f32 / width as f32) * 255.0) as u8;
        let g = ((y as f32 / height as f32) * 255.0) as u8;
        let b = (((x + y) as f32 / (width + height) as f32) * 255.0) as u8;
        *pixel = image::Rgb([r, g, b]);
    }

    DynamicImage::ImageRgb8(img)
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("=== VAE Roundtrip Test ===\n");

    // Find model
    let loader = ModelLoader::new()?;
    let model_path = loader.model_path("sd-turbo");

    if !model_path.exists() {
        println!("SD Turbo not found at {:?}", model_path);
        return Ok(());
    }

    let paths = SDModelPaths::from_directory(&model_path)?;
    let vae_path = paths.vae.ok_or("No VAE found")?;

    let device = Device::Cpu;
    println!("Using device: {:?}", device);

    // Load VAE
    println!("\nLoading VAE...");
    let vae = CandleVae::load(&vae_path, SdVersion::Turbo, &device)?;
    println!("VAE loaded!");

    // Create test image (must be divisible by 8)
    let width = 512;
    let height = 512;
    println!("\nCreating {}x{} test image...", width, height);
    let original = create_test_image(width, height);
    original.save("/tmp/vae_original.png")?;
    println!("Saved original to /tmp/vae_original.png");

    // Convert to tensor
    println!("\nConverting to tensor...");
    let input_tensor = image_to_tensor(&original, &device)?;
    println!("Input shape: {:?}", input_tensor.dims());

    // Encode
    println!("\nEncoding...");
    let latent = vae.encode(&input_tensor)?;
    println!("Latent shape: {:?}", latent.dims());

    // Decode
    println!("\nDecoding...");
    let output_tensor = vae.decode(&latent)?;
    println!("Output shape: {:?}", output_tensor.dims());

    // Convert back to image
    println!("\nConverting to image...");
    let reconstructed = tensor_to_image(&output_tensor)?;
    reconstructed.save("/tmp/vae_reconstructed.png")?;
    println!("Saved reconstructed to /tmp/vae_reconstructed.png");

    // Calculate difference
    let original_rgb = original.to_rgb8();
    let reconstructed_rgb = reconstructed.to_rgb8();

    let mut total_diff: f64 = 0.0;
    let pixel_count = (width * height) as f64;

    for (orig, recon) in original_rgb.pixels().zip(reconstructed_rgb.pixels()) {
        let dr = (orig[0] as f64 - recon[0] as f64).abs();
        let dg = (orig[1] as f64 - recon[1] as f64).abs();
        let db = (orig[2] as f64 - recon[2] as f64).abs();
        total_diff += (dr + dg + db) / 3.0;
    }

    let avg_diff = total_diff / pixel_count;
    println!("\nAverage pixel difference: {:.2} (out of 255)", avg_diff);

    if avg_diff < 30.0 {
        println!("Quality: GOOD - Reconstruction is close to original");
    } else if avg_diff < 60.0 {
        println!("Quality: ACCEPTABLE - Some information loss");
    } else {
        println!("Quality: POOR - Significant information loss");
    }

    println!("\n=== Roundtrip Test Complete ===");
    println!("\nCompare:");
    println!("  Original:      /tmp/vae_original.png");
    println!("  Reconstructed: /tmp/vae_reconstructed.png");

    Ok(())
}
