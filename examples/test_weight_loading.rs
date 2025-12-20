//! Test loading actual SD Turbo VAE weights

use oxidized::functional::ai::{VaeDecoderLoader, ModelLoader, SDModelPaths};
use burn::backend::wgpu::{Wgpu, WgpuDevice};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("=== Test VAE Weight Loading ===\n");

    let loader = ModelLoader::new()?;
    let model_path = loader.model_path("sd-turbo");

    if !model_path.exists() {
        println!("SD Turbo not found at {:?}", model_path);
        return Ok(());
    }

    let paths = SDModelPaths::from_directory(&model_path)?;
    let vae_path = paths.vae.ok_or("No VAE found")?;

    println!("Loading weights from: {:?}", vae_path);

    // Use Blackwell GPU
    let device = WgpuDevice::DiscreteGpu(0);
    println!("Using device: {:?}\n", device);

    // Load decoder weights
    println!("Loading decoder weights...");
    let weights = VaeDecoderLoader::load_decoder_weights::<Wgpu>(&vae_path, &device)?;

    println!("Successfully loaded:");
    println!("  - post_quant_conv");
    println!("  - conv_in");
    println!("  - conv_norm_out");
    println!("  - conv_out");

    // Create simple decoder
    let decoder = oxidized::functional::ai::SimpleVaeDecoder::from_weights(weights, 0.18215);
    println!("\nSimpleVaeDecoder created with loaded weights!");

    // Test with a small latent
    println!("\nTesting decode with random latent...");
    use burn::prelude::*;
    let latent: Tensor<Wgpu, 4> = Tensor::random(
        [1, 4, 8, 8],  // Small latent for testing
        burn::tensor::Distribution::Normal(0.0, 1.0),
        &device
    );
    println!("Latent shape: {:?}", latent.dims());

    // Note: This will only partially decode since we skip mid/up blocks
    let output = decoder.decode_simple(latent);
    println!("Output shape: {:?}", output.dims());

    println!("\n=== Weight loading test passed! ===");
    println!("\nNote: Full VAE requires loading all ResNet and Attention blocks.");
    println!("This test demonstrates the weight loading mechanism works.");

    Ok(())
}
