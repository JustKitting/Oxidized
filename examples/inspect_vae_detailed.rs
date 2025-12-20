//! Inspect VAE weight names in detail

use oxidized::functional::ai::{ModelLoader, SDModelPaths};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let loader = ModelLoader::new()?;
    let model_path = loader.model_path("sd-turbo");

    if !model_path.exists() {
        println!("SD Turbo not found");
        return Ok(());
    }

    let paths = SDModelPaths::from_directory(&model_path)?;

    if let Some(vae_path) = &paths.vae {
        println!("=== VAE Weight Names ===\n");

        let data = std::fs::read(vae_path)?;
        let tensors = safetensors::SafeTensors::deserialize(&data)?;

        let mut names: Vec<_> = tensors.names().into_iter().collect();
        names.sort();

        // Group by prefix
        let mut encoder_count = 0;
        let mut decoder_count = 0;

        println!("--- Encoder ---");
        for name in &names {
            if name.starts_with("encoder") {
                let tensor = tensors.tensor(name)?;
                println!("{}: {:?}", name, tensor.shape());
                encoder_count += 1;
            }
        }

        println!("\n--- Decoder ---");
        for name in &names {
            if name.starts_with("decoder") {
                let tensor = tensors.tensor(name)?;
                println!("{}: {:?}", name, tensor.shape());
                decoder_count += 1;
            }
        }

        println!("\n--- Quant/Post-Quant ---");
        for name in &names {
            if name.starts_with("quant") || name.starts_with("post") {
                let tensor = tensors.tensor(name)?;
                println!("{}: {:?}", name, tensor.shape());
            }
        }

        println!("\nEncoder tensors: {}", encoder_count);
        println!("Decoder tensors: {}", decoder_count);
    }

    Ok(())
}
