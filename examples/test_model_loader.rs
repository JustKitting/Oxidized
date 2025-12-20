//! Test the model loader functionality (offline/local only)
//!
//! Run with: cargo run --example test_model_loader
//!
//! To test with actual models, first download them:
//! ```bash
//! pip install huggingface-hub
//! huggingface-cli download stabilityai/sd-turbo --local-dir ~/.local/share/oxidized/models/sd-turbo
//! ```

use oxidized::functional::ai::{ModelLoader, ModelVariant, SDModelPaths};
use std::path::Path;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("=== Oxidized Model Loader Test (Offline) ===\n");

    // Create loader
    let loader = ModelLoader::new()?;
    println!("Models directory: {:?}", loader.models_dir());

    // List available models
    println!("\nAvailable local models:");
    match loader.list_models() {
        Ok(models) if models.is_empty() => {
            println!("  (none found)");
            println!("\n  To download models, run:");
            println!("    pip install huggingface-hub");
            println!("    huggingface-cli download stabilityai/sd-turbo --local-dir {:?}",
                loader.model_path("sd-turbo"));
        }
        Ok(models) => {
            for model in &models {
                println!("  - {}", model);
            }
        }
        Err(e) => println!("  Error listing: {}", e),
    }

    // Show suggested repos for documentation
    println!("\nSuggested HuggingFace repos (for manual download):");
    for variant in [ModelVariant::SD15, ModelVariant::SD21, ModelVariant::SDXL] {
        if let Some(repo) = ModelLoader::suggested_repo(&variant) {
            println!("  {:?} -> {}", variant, repo);
        }
    }

    // Check for local model directories
    let local_paths = [
        loader.model_path("sd-turbo"),
        loader.model_path("sd-v1-5"),
        Path::new("./models/sd-v1-5").to_path_buf(),
        Path::new("./models/stable-diffusion").to_path_buf(),
    ];

    println!("\nChecking for local model directories...");
    for path in &local_paths {
        if path.exists() {
            println!("Found: {:?}", path);
            match SDModelPaths::from_directory(path) {
                Ok(paths) => {
                    println!("  UNet: {:?}", paths.unet);
                    println!("  VAE: {:?}", paths.vae);
                    println!("  Text Encoder: {:?}", paths.text_encoder);
                    println!("  Valid: {}", paths.is_valid());

                    // Try to inspect a safetensors file if found
                    if let Some(unet_path) = &paths.unet {
                        println!("\n  Inspecting UNet weights...");
                        match ModelLoader::inspect_safetensors(unet_path) {
                            Ok(weights) => {
                                println!("    Size: {:.2} MB", weights.total_size_bytes as f64 / 1_000_000.0);
                                println!("    Tensors: {} total", weights.tensor_names.len());
                                if !weights.tensor_names.is_empty() {
                                    println!("    First 5 tensors:");
                                    for name in weights.tensor_names.iter().take(5) {
                                        println!("      - {}", name);
                                    }
                                }
                            }
                            Err(e) => println!("    Error: {}", e),
                        }
                    }
                }
                Err(e) => println!("  Error: {}", e),
            }
        }
    }

    println!("\n=== Test Complete ===");
    Ok(())
}
