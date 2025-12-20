//! Map VAE weight names between our model and safetensors

use oxidized::functional::ai::{ModelLoader, SDModelPaths, WeightLoader};
use std::collections::HashSet;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("=== VAE Weight Mapping ===\n");

    let loader = ModelLoader::new()?;
    let model_path = loader.model_path("sd-turbo");

    if !model_path.exists() {
        println!("SD Turbo not found");
        return Ok(());
    }

    let paths = SDModelPaths::from_directory(&model_path)?;
    let vae_path = paths.vae.ok_or("No VAE found")?;

    // Load weights
    let weights = WeightLoader::from_safetensors(&vae_path)?;
    println!("Loaded {} weights from safetensors\n", weights.len());

    // Define our module structure
    // Our VAE structure maps to these paths:
    let mut our_structure: Vec<String> = vec![];

    // Encoder
    our_structure.push("encoder.conv_in".to_string());

    // Encoder down_blocks (4 blocks, 2 resnets each except last which has no downsample)
    for block in 0..4 {
        for resnet in 0..2 {
            our_structure.push(format!("encoder.down_blocks.{}.resnets.{}", block, resnet));
        }
        if block < 3 {
            our_structure.push(format!("encoder.down_blocks.{}.downsamplers.0.conv", block));
        }
    }

    // Encoder mid_block
    our_structure.push("encoder.mid_block.resnets.0".to_string());
    our_structure.push("encoder.mid_block.attentions.0".to_string());
    our_structure.push("encoder.mid_block.resnets.1".to_string());

    our_structure.push("encoder.conv_norm_out".to_string());
    our_structure.push("encoder.conv_out".to_string());

    // Decoder
    our_structure.push("decoder.conv_in".to_string());

    // Decoder mid_block
    our_structure.push("decoder.mid_block.resnets.0".to_string());
    our_structure.push("decoder.mid_block.attentions.0".to_string());
    our_structure.push("decoder.mid_block.resnets.1".to_string());

    // Decoder up_blocks (4 blocks, 3 resnets each)
    for block in 0..4 {
        for resnet in 0..3 {
            our_structure.push(format!("decoder.up_blocks.{}.resnets.{}", block, resnet));
        }
        if block < 3 {
            our_structure.push(format!("decoder.up_blocks.{}.upsamplers.0.conv", block));
        }
    }

    our_structure.push("decoder.conv_norm_out".to_string());
    our_structure.push("decoder.conv_out".to_string());

    // quant_conv and post_quant_conv
    our_structure.push("quant_conv".to_string());
    our_structure.push("post_quant_conv".to_string());

    // Use this to avoid unused warning
    let _ = our_structure.len();

    // Check which prefixes exist in safetensors
    let st_names: HashSet<_> = weights.tensor_names().into_iter().collect();

    println!("=== Safetensors prefixes found ===");
    let mut prefixes: HashSet<String> = HashSet::new();
    for name in &st_names {
        // Get prefix up to last '.'
        if let Some(pos) = name.rfind('.') {
            let prefix = &name[..pos];
            // Get parent prefix (remove .weight/.bias)
            if let Some(pos2) = prefix.rfind('.') {
                let parent = &prefix[..pos2];
                prefixes.insert(parent.to_string());
            }
        }
    }

    let mut sorted: Vec<_> = prefixes.iter().collect();
    sorted.sort();
    for p in &sorted[..20.min(sorted.len())] {
        println!("  {}", p);
    }
    println!("  ... ({} total prefixes)", sorted.len());

    // Now map specific weights
    println!("\n=== Weight name mapping ===\n");

    // Show a few key mappings
    let mappings = [
        ("encoder.conv_in.weight", "[128, 3, 3, 3]"),
        ("encoder.down_blocks.0.resnets.0.norm1.weight", "[128]"),
        ("encoder.down_blocks.0.resnets.0.conv1.weight", "[128, 128, 3, 3]"),
        ("encoder.mid_block.attentions.0.to_q.weight", "[512, 512]"),
        ("decoder.conv_in.weight", "[512, 4, 3, 3]"),
        ("quant_conv.weight", "[8, 8, 1, 1]"),
        ("post_quant_conv.weight", "[4, 4, 1, 1]"),
    ];

    for (name, expected) in mappings {
        let exists = st_names.contains(name);
        let actual = if exists {
            format!("{:?}", weights.tensor_shape(name).unwrap())
        } else {
            "NOT FOUND".to_string()
        };
        let status = if exists && actual.contains(expected) { "✓" } else if exists { "~" } else { "✗" };
        println!("{} {}: expected {}, got {}", status, name, expected, actual);
    }

    // Key difference: Attention uses Linear (to_q, to_k, to_v, to_out.0)
    // Our impl uses Conv2d 1x1 (query, key, value, proj_attn)
    println!("\n=== Attention weight mapping ===");
    println!("Safetensors uses Linear: to_q, to_k, to_v, to_out.0 with shape [C, C]");
    println!("Our impl uses Conv2d 1x1: query, key, value, proj_attn with shape [C, C, 1, 1]");
    println!("Solution: Reshape [C, C] -> [C, C, 1, 1] when loading");

    // Show total tensor count
    let encoder_count = st_names.iter().filter(|n| n.starts_with("encoder")).count();
    let decoder_count = st_names.iter().filter(|n| n.starts_with("decoder")).count();
    let quant_count = st_names.iter().filter(|n| n.contains("quant_conv")).count();

    println!("\n=== Tensor counts ===");
    println!("Encoder: {}", encoder_count);
    println!("Decoder: {}", decoder_count);
    println!("Quant: {}", quant_count);
    println!("Total: {}", st_names.len());

    Ok(())
}
