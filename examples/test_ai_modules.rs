//! Test the AI modules (VAE, UNet, and Pipeline)
//!
//! Run with:
//!   cargo run --example test_ai_modules           # WGPU backend (default)
//!   cargo run --example test_ai_modules --features cuda  # CUDA backend with autodiff
//!
//! This demonstrates creating and running the neural network modules.

use oxidized::functional::ai::{Vae, VaeConfig, UNet, UNetConfig, DiffusionPipeline, GenerationConfig};
use burn::prelude::*;

// Use LibTorch with CUDA and autodiff when the cuda feature is enabled
#[cfg(feature = "cuda")]
mod backend {
    use burn::backend::{Autodiff, LibTorch};
    pub type Backend = Autodiff<LibTorch>;
    pub fn device() -> burn::backend::libtorch::LibTorchDevice {
        burn::backend::libtorch::LibTorchDevice::Cuda(0)
    }
    pub const NAME: &str = "LibTorch (CUDA + Autodiff)";
}

// Default to WGPU for inference
#[cfg(not(feature = "cuda"))]
mod backend {
    use burn::backend::Wgpu;
    pub type Backend = Wgpu;
    pub fn device() -> burn::backend::wgpu::WgpuDevice {
        burn::backend::wgpu::WgpuDevice::default()
    }
    pub const NAME: &str = "WGPU";
}

use backend::{Backend, device, NAME};

fn main() {
    println!("=== Oxidized AI Modules Test ===\n");
    println!("Backend: {}", NAME);

    let device = device();
    println!("Device: {:?}", device);

    // Test VAE
    println!("\n--- Testing VAE ---");
    let vae_config = VaeConfig::new()
        .with_hidden_dim(64); // Smaller for testing

    println!("VAE Config: hidden_dim={}", vae_config.hidden_dim);

    let vae = Vae::<Backend>::new(&device, &vae_config);
    println!("VAE created successfully");

    // Create a small test image tensor [batch, channels, height, width]
    let test_image: Tensor<Backend, 4> = Tensor::zeros([1, 3, 64, 64], &device);
    println!("Test image shape: {:?}", test_image.dims());

    // Encode to latent space
    let latent = vae.encode(test_image.clone());
    println!("Latent shape: {:?}", latent.dims());

    // Decode back
    let decoded = vae.decode(latent);
    println!("Decoded shape: {:?}", decoded.dims());

    // Full forward pass
    let reconstructed = vae.forward(test_image);
    println!("Reconstructed shape: {:?}", reconstructed.dims());

    // Test UNet
    println!("\n--- Testing UNet ---");
    let unet_config = UNetConfig::new()
        .with_model_channels(64) // Smaller for testing
        .with_num_heads(4);

    println!("UNet Config: model_channels={}, num_heads={}",
        unet_config.model_channels, unet_config.num_heads);

    let unet = UNet::<Backend>::new(&device, &unet_config);
    println!("UNet created successfully");

    // Create test latent and timestep
    let test_latent: Tensor<Backend, 4> = Tensor::zeros([1, 4, 8, 8], &device);
    let timestep: Tensor<Backend, 1> = Tensor::from_floats([500.0], &device);

    println!("Test latent shape: {:?}", test_latent.dims());
    println!("Timestep: 500");

    // Forward pass (predicts noise)
    let noise_pred = unet.forward(test_latent, timestep);
    println!("Noise prediction shape: {:?}", noise_pred.dims());

    // Test Pipeline
    println!("\n--- Testing Diffusion Pipeline ---");
    let pipeline = DiffusionPipeline::<Backend>::new(&device);
    println!("Pipeline created successfully");

    // Test encode/decode cycle
    let test_img: Tensor<Backend, 4> = Tensor::zeros([1, 3, 64, 64], &device);
    let encoded = pipeline.encode_image(test_img.clone());
    println!("Encoded shape: {:?}", encoded.dims());

    let decoded = pipeline.decode_latents(encoded);
    println!("Decoded shape: {:?}", decoded.dims());

    // Test generation with small config (no actual generation, just verify shapes)
    let gen_config = GenerationConfig::preview(); // 256x256, 8 steps
    println!("Generation config: {}x{}, {} steps",
        gen_config.width, gen_config.height, gen_config.steps);

    // Demonstrate autodiff capability when using CUDA
    #[cfg(feature = "cuda")]
    {
        println!("\n--- Testing Autodiff (CUDA) ---");
        // Create tensors that require gradients
        let x: Tensor<Backend, 4> = Tensor::zeros([1, 4, 8, 8], &device).require_grad();
        let t: Tensor<Backend, 1> = Tensor::from_floats([500.0], &device);

        // Forward pass
        let pred = unet.forward(x, t);

        // Compute loss (MSE with target)
        let target: Tensor<Backend, 4> = Tensor::zeros([1, 4, 8, 8], &device);
        let loss = (pred - target).powf_scalar(2.0).mean();

        println!("Loss: {:?}", loss.clone().into_data());

        // Backward pass
        let grads = loss.backward();
        println!("Gradients computed successfully!");
    }

    println!("\n=== All Tests Passed ===");
}
