//! Inspect SD model weights and architecture
//!
//! This example loads safetensors files and shows their structure,
//! which helps understand what's needed to build a compatible model.

use oxidized::functional::ai::{ModelLoader, SDModelPaths};
use std::collections::HashMap;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("=== SD Model Weight Inspector ===\n");

    let loader = ModelLoader::new()?;
    let model_path = loader.model_path("sd-turbo");

    if !model_path.exists() {
        println!("SD Turbo not found at {:?}", model_path);
        println!("Download with: huggingface-cli download stabilityai/sd-turbo --local-dir {:?}", model_path);
        return Ok(());
    }

    let paths = SDModelPaths::from_directory(&model_path)?;
    println!("Model path: {:?}\n", model_path);

    // Inspect VAE
    if let Some(vae_path) = &paths.vae {
        println!("=== VAE Weights ===");
        let weights = ModelLoader::inspect_safetensors(vae_path)?;
        println!("Size: {:.2} MB", weights.total_size_bytes as f64 / 1_000_000.0);
        println!("Total tensors: {}", weights.tensor_names.len());

        // Group by prefix to show architecture
        let mut groups: HashMap<String, Vec<String>> = HashMap::new();
        for name in &weights.tensor_names {
            let prefix = name.split('.').take(2).collect::<Vec<_>>().join(".");
            groups.entry(prefix).or_default().push(name.clone());
        }

        println!("\nArchitecture groups:");
        let mut sorted_groups: Vec<_> = groups.iter().collect();
        sorted_groups.sort_by_key(|(k, _)| *k);
        for (prefix, names) in sorted_groups {
            println!("  {} ({} tensors)", prefix, names.len());
        }

        // Show a few sample tensors with shapes
        println!("\nSample tensor shapes:");
        for name in weights.tensor_names.iter().take(5) {
            if let Ok((shape, _)) = ModelLoader::load_tensor_f32(vae_path, name) {
                println!("  {}: {:?}", name, shape);
            }
        }
    }

    // Inspect UNet
    if let Some(unet_path) = &paths.unet {
        println!("\n=== UNet Weights ===");
        let weights = ModelLoader::inspect_safetensors(unet_path)?;
        println!("Size: {:.2} MB", weights.total_size_bytes as f64 / 1_000_000.0);
        println!("Total tensors: {}", weights.tensor_names.len());

        // Group by prefix
        let mut groups: HashMap<String, Vec<String>> = HashMap::new();
        for name in &weights.tensor_names {
            let prefix = name.split('.').take(2).collect::<Vec<_>>().join(".");
            groups.entry(prefix).or_default().push(name.clone());
        }

        println!("\nArchitecture groups:");
        let mut sorted_groups: Vec<_> = groups.iter().collect();
        sorted_groups.sort_by_key(|(k, _)| *k);
        for (prefix, names) in sorted_groups {
            println!("  {} ({} tensors)", prefix, names.len());
        }

        // Show time embedding structure
        println!("\nTime embedding tensors:");
        for name in &weights.tensor_names {
            if name.starts_with("time_") {
                if let Ok((shape, _)) = ModelLoader::load_tensor_f32(unet_path, name) {
                    println!("  {}: {:?}", name, shape);
                }
            }
        }
    }

    // Inspect Text Encoder
    if let Some(te_path) = &paths.text_encoder {
        println!("\n=== Text Encoder Weights ===");
        let weights = ModelLoader::inspect_safetensors(te_path)?;
        println!("Size: {:.2} MB", weights.total_size_bytes as f64 / 1_000_000.0);
        println!("Total tensors: {}", weights.tensor_names.len());
    }

    // Check scheduler config
    let scheduler_config = model_path.join("scheduler/scheduler_config.json");
    if scheduler_config.exists() {
        println!("\n=== Scheduler Config ===");
        let config_str = std::fs::read_to_string(&scheduler_config)?;
        println!("{}", config_str);
    }

    println!("\n=== Summary ===");
    println!("SD Turbo is a distilled model optimized for 1-4 step generation.");
    println!("To use these weights, you need to:");
    println!("1. Build a UNet matching the diffusers architecture (686 tensors)");
    println!("2. Build a VAE matching the SD VAE architecture");
    println!("3. Implement CLIP text encoder or use tokenizer only");
    println!("4. Use the LCM/Turbo scheduler (1-4 steps)");

    Ok(())
}
