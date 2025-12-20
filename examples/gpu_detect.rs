//! GPU Detection Test
//!
//! Tests the automatic GPU detection and settings system.

use oxidized::settings::{Settings, GpuBackend, detect_nvidia_gpu, get_gpu_info};

fn main() {
    println!("=== GPU Detection Test ===\n");

    // Check for NVIDIA GPU
    let nvidia_detected = detect_nvidia_gpu();
    println!("NVIDIA GPU detected: {}", nvidia_detected);

    // Get GPU info
    println!("\nGPU Information:");
    for gpu in get_gpu_info() {
        println!("  - {}", gpu);
    }

    // Load/create settings
    let settings = Settings::load();
    println!("\nSettings:");
    println!("  GPU Backend: {:?}", settings.ai.gpu_backend);
    println!("  Resolved: {}", settings.gpu_backend_description());
    println!("  Should use CUDA: {}", settings.should_use_cuda());
    println!("  Default steps: {}", settings.ai.default_steps);
    println!("  Default size: {}x{}", settings.ai.default_width, settings.ai.default_height);

    // Test different backend configurations
    println!("\n=== Backend Resolution Tests ===");

    let auto_resolved = GpuBackend::Auto.resolve();
    println!("Auto -> {:?}", auto_resolved);

    let cuda_resolved = GpuBackend::Cuda.resolve();
    println!("Cuda -> {:?}", cuda_resolved);

    let cpu_resolved = GpuBackend::Cpu.resolve();
    println!("Cpu  -> {:?}", cpu_resolved);

    // Save default settings if they don't exist
    if settings.save().is_ok() {
        println!("\nSettings saved to ~/.config/oxidized/settings.toml");
    }

    // Show compiled features
    println!("\n=== Compiled Features ===");
    #[cfg(feature = "cuda")]
    println!("CUDA feature: ENABLED");
    #[cfg(not(feature = "cuda"))]
    println!("CUDA feature: DISABLED");

    println!("\n=== Test Complete ===");
}
