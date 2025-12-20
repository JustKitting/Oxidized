//! VAE encode/decode roundtrip using native CUDA backend
//!
//! Run with: cargo run --example vae_cuda --release --features cuda
//!
//! This uses Burn's native CUDA backend through cubecl-cuda.

#[cfg(feature = "cuda")]
mod cuda_impl {
    use oxidized::functional::ai::{SdVae, SdVaeConfig};
    use burn::backend::cuda::{Cuda, CudaDevice};
    use burn::prelude::*;
    use image::RgbImage;

    type Backend = Cuda;

    pub fn run() -> Result<(), Box<dyn std::error::Error>> {
        println!("=== VAE Encode/Decode Roundtrip (CUDA) ===\n");

        // Initialize native CUDA backend
        let device = CudaDevice::new(0); // First CUDA device (Blackwell)
        println!("Using device: {:?}", device);

        // Create VAE
        let config = SdVaeConfig::new();
        let vae: SdVae<Backend> = SdVae::new(&device, &config);
        println!("VAE created with random weights\n");

        // Create a test image (512x512 - CUDA handles larger images better)
        let width = 512;
        let height = 512;

        println!("Creating {}x{} test image...", width, height);

        // Create RGB image data
        let mut img_data = vec![0u8; (width * height * 3) as usize];
        for y in 0..height {
            for x in 0..width {
                let idx = ((y * width + x) * 3) as usize;
                img_data[idx] = (x as f32 / width as f32 * 255.0) as u8;
                img_data[idx + 1] = (y as f32 / height as f32 * 255.0) as u8;
                img_data[idx + 2] = ((x + y) as f32 / (width + height) as f32 * 255.0) as u8;
            }
        }

        // Save input image
        let input_img = RgbImage::from_raw(width, height, img_data.clone())
            .ok_or("Failed to create image")?;
        input_img.save("/tmp/vae_cuda_input.png")?;
        println!("Saved input image to /tmp/vae_cuda_input.png");

        // Convert to tensor [1, 3, H, W]
        let batch_size = 1;
        let channels = 3;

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

        let output_img = RgbImage::from_raw(width, height, output_rgb)
            .ok_or("Failed to create output image")?;
        output_img.save("/tmp/vae_cuda_output.png")?;
        println!("Saved output image to /tmp/vae_cuda_output.png");

        // Compute PSNR
        let diff = (input.clone() - reconstructed).abs();
        let mse = (diff.clone() * diff).mean();
        let mse_val: f32 = mse.to_data().to_vec::<f32>().unwrap()[0];
        let psnr = 10.0 * (255.0_f32 * 255.0 / mse_val).log10();
        println!("\nReconstruction PSNR: {:.2} dB", psnr);

        println!("\n=== Done! ===");
        Ok(())
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    #[cfg(feature = "cuda")]
    {
        cuda_impl::run()
    }

    #[cfg(not(feature = "cuda"))]
    {
        println!("CUDA feature not enabled!");
        println!("Run with: cargo run --example vae_cuda --release --features cuda");
        Ok(())
    }
}
