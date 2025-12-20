//! SD Turbo Text-to-Image Generation
//!
//! This example demonstrates full text-to-image generation using
//! candle-transformers with the locally downloaded SD Turbo model.

use std::path::PathBuf;
use candle_core::{Device, DType, Tensor, Module};
use candle_transformers::models::stable_diffusion::{self, StableDiffusionConfig};
use tokenizers::tokenizer::{Tokenizer, Result as TokenResult};
use tokenizers::models::bpe::BPE;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("=== SD Turbo Text-to-Image Generation ===\n");

    // Paths
    let model_dir = PathBuf::from(
        dirs::data_dir()
            .unwrap_or_else(|| PathBuf::from("."))
            .join("oxidized/models/sd-turbo")
    );

    if !model_dir.exists() {
        println!("SD Turbo not found at {:?}", model_dir);
        println!("Please download the model first.");
        return Ok(());
    }

    println!("Model directory: {:?}", model_dir);

    let vae_path = model_dir.join("vae/diffusion_pytorch_model.safetensors");
    let unet_path = model_dir.join("unet/diffusion_pytorch_model.safetensors");
    let clip_path = model_dir.join("text_encoder/model.safetensors");
    let tokenizer_path = model_dir.join("tokenizer/vocab.json");

    // Check files exist
    for (name, path) in [
        ("VAE", &vae_path),
        ("UNet", &unet_path),
        ("CLIP", &clip_path),
        ("Tokenizer", &tokenizer_path),
    ] {
        if !path.exists() {
            println!("{} not found at {:?}", name, path);
            return Ok(());
        }
    }

    // Device - auto-detect based on settings
    let settings = oxidized::settings::Settings::load();
    println!("GPU Backend: {}", settings.gpu_backend_description());

    let device = oxidized::functional::ai::auto_detect_device()
        .unwrap_or_else(|_| Device::Cpu);
    let dtype = DType::F32;
    println!("Using device: {:?}", device);

    // Config - SD Turbo uses v2.1 architecture but with different scheduler
    // However, it also works with SD 2.1 config
    let height = 512usize;
    let width = 512usize;
    let config = StableDiffusionConfig::v2_1(None, Some(height), Some(width));

    // Load BPE tokenizer from vocab.json and merges.txt
    println!("\nLoading tokenizer...");
    let vocab_path = model_dir.join("tokenizer/vocab.json");
    let merges_path = model_dir.join("tokenizer/merges.txt");

    // Build BPE tokenizer
    let bpe = BPE::from_file(&vocab_path.to_string_lossy(), &merges_path.to_string_lossy())
        .end_of_word_suffix("</w>".to_string())
        .build()
        .map_err(|e| format!("BPE build error: {:?}", e))?;

    let mut tokenizer = Tokenizer::new(bpe);
    println!("Tokenizer loaded!");

    // Special tokens
    let bos_token = 49406u32;
    let eos_token = 49407u32;
    let pad_token = eos_token;

    // Load CLIP text encoder
    println!("\nLoading CLIP text encoder...");
    let clip = stable_diffusion::build_clip_transformer(
        &config.clip,
        &clip_path,
        &device,
        dtype,
    )?;
    println!("CLIP loaded!");

    // Load VAE
    println!("\nLoading VAE...");
    let vae = config.build_vae(&vae_path, &device, dtype)?;
    println!("VAE loaded!");

    // Load UNet
    println!("\nLoading UNet...");
    let unet = config.build_unet(&unet_path, &device, 4, false, dtype)?;
    println!("UNet loaded!");

    // Build scheduler - SD Turbo works with 1-4 steps
    // Using 4 steps for better quality on CPU
    let n_steps = 4;

    // Use Euler Ancestral scheduler (closest to Euler Discrete)
    use candle_transformers::models::stable_diffusion::euler_ancestral_discrete::EulerAncestralDiscreteSchedulerConfig;
    use candle_transformers::models::stable_diffusion::schedulers::{PredictionType, TimestepSpacing, SchedulerConfig};

    let scheduler_config = EulerAncestralDiscreteSchedulerConfig {
        prediction_type: PredictionType::Epsilon,
        timestep_spacing: TimestepSpacing::Trailing,
        ..Default::default()
    };
    let mut scheduler = scheduler_config.build(n_steps)?;
    println!("Scheduler built for {} step(s)", n_steps);

    // Prompt
    let prompt = "A beautiful sunset over mountains, photorealistic, 4k";
    println!("\nPrompt: \"{}\"", prompt);

    // Proper BPE tokenization
    println!("\nTokenizing...");

    let encoding = tokenizer.encode(prompt, false)
        .map_err(|e| format!("Tokenization error: {:?}", e))?;

    // Build token sequence with BOS and EOS
    let mut tokens: Vec<u32> = vec![bos_token];
    tokens.extend(encoding.get_ids().iter().cloned());
    tokens.push(eos_token);

    // Pad to 77 tokens (CLIP max length)
    let max_len = 77;
    tokens.resize(max_len, pad_token);

    println!("Tokens: {:?}...", &tokens[..15.min(tokens.len())]);

    let token_tensor = Tensor::new(tokens.as_slice(), &device)?
        .unsqueeze(0)?;
    println!("Token shape: {:?}", token_tensor.dims());

    // Get text embeddings
    println!("\nEncoding text...");
    let text_embeddings = clip.forward(&token_tensor)?;
    println!("Text embedding shape: {:?}", text_embeddings.dims());

    // For SD Turbo with 1 step, we don't need classifier-free guidance
    // So we can skip the uncond embedding

    // Initial latents - scale by init_noise_sigma
    println!("\nCreating initial latents...");
    let latent_height = height / 8;
    let latent_width = width / 8;

    use candle_transformers::models::stable_diffusion::schedulers::Scheduler;
    let init_noise_sigma = scheduler.init_noise_sigma();
    println!("Init noise sigma: {}", init_noise_sigma);

    let latents = Tensor::randn(0.0f32, 1.0, (1, 4, latent_height, latent_width), &device)?;
    let latents = (latents * init_noise_sigma)?;
    println!("Latent shape: {:?}", latents.dims());

    // Get timesteps from scheduler (clone to avoid borrow issues)
    let timesteps = scheduler.timesteps().to_vec();
    println!("Timesteps: {:?}", timesteps);

    // Denoise
    println!("\nDenoising...");
    let mut current_latents = latents;

    for (i, &t) in timesteps.iter().enumerate() {
        println!("  Step {}/{} (t={})", i + 1, timesteps.len(), t);

        // Scale model input for this timestep
        let latent_input = scheduler.scale_model_input(current_latents.clone(), t)?;

        // Predict noise (timestep is f64)
        let noise_pred = unet.forward(&latent_input, t as f64, &text_embeddings)?;

        // Step scheduler
        current_latents = scheduler.step(&noise_pred, t, &current_latents)?;
    }

    println!("Denoising complete!");

    // Decode latents
    println!("\nDecoding to image...");
    let scale_factor = 0.18215;
    let latents_scaled = (current_latents / scale_factor)?;
    let image = vae.decode(&latents_scaled)?;
    println!("Output shape: {:?}", image.dims());

    // Convert to image
    println!("\nConverting to image...");
    let image = ((image + 1.0)? / 2.0)?;
    let image = image.clamp(0.0, 1.0)?;
    let image = (image * 255.0)?;

    let image = image.squeeze(0)?;  // Remove batch
    let image = image.permute((1, 2, 0))?;  // CHW -> HWC
    let image = image.flatten_all()?;

    let data: Vec<f32> = image.to_vec1()?;
    let bytes: Vec<u8> = data.iter().map(|&v| v.clamp(0.0, 255.0) as u8).collect();

    let img = image::RgbImage::from_raw(width as u32, height as u32, bytes)
        .ok_or("Failed to create image")?;

    let output_path = "/tmp/sd_turbo_output.png";
    img.save(output_path)?;
    println!("\nSaved to: {}", output_path);

    println!("\n=== Generation Complete ===");

    Ok(())
}
