//! Test candle-transformers VAE with SD Turbo weights
//!
//! This example loads the actual SD Turbo VAE and tests decode.

use oxidized::functional::ai::{
    CandleVae, SdVersion, ModelLoader, SDModelPaths,
    random_latent, tensor_to_image,
};
use candle_core::Device;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("=== Candle VAE Test with SD Turbo ===\n");

    // Find model path
    let loader = ModelLoader::new()?;
    let model_path = loader.model_path("sd-turbo");

    if !model_path.exists() {
        println!("SD Turbo not found at {:?}", model_path);
        println!("Please download to ~/.local/share/oxidized/models/sd-turbo");
        return Ok(());
    }

    println!("Found SD Turbo at: {:?}", model_path);

    // Get VAE path
    let paths = SDModelPaths::from_directory(&model_path)?;
    let vae_path = paths.vae.ok_or("No VAE found")?;
    println!("VAE path: {:?}\n", vae_path);

    // Use CPU for compatibility (or GPU if available)
    let device = Device::Cpu;
    println!("Using device: {:?}", device);

    // Load VAE
    println!("\nLoading VAE...");
    let vae = CandleVae::load(&vae_path, SdVersion::Turbo, &device)?;
    println!("VAE loaded successfully!");

    // Create random latent
    println!("\nCreating random latent (512x512 -> 64x64 latent)...");
    let latent = random_latent(1, 512, 512, &device)?;
    println!("Latent shape: {:?}", latent.dims());

    // Decode
    println!("\nDecoding latent to image...");
    let image_tensor = vae.decode(&latent)?;
    println!("Output tensor shape: {:?}", image_tensor.dims());

    // Convert to image
    println!("\nConverting to image...");
    let image = tensor_to_image(&image_tensor)?;
    println!("Image size: {}x{}", image.width(), image.height());

    // Save
    let output_path = "/tmp/candle_vae_test.png";
    image.save(output_path)?;
    println!("\nSaved to: {}", output_path);

    println!("\n=== Test Complete ===");
    println!("\nNote: Output is random noise since we used random latents.");
    println!("For real images, use encoded latents or run the full pipeline.");

    Ok(())
}
