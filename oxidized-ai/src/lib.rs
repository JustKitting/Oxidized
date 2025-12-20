//! oxidized-ai: AI/ML functionality for Oxidized image editor
//!
//! This crate provides AI-powered image generation and manipulation,
//! including Stable Diffusion integration using Candle.
//!
//! # Architecture
//!
//! The AI crate is separate from oxidized-core to:
//! - Keep core dependencies minimal
//! - Allow optional AI features
//! - Isolate heavy ML dependencies
//!
//! # Features
//!
//! - `cuda`: Enable CUDA acceleration for both Burn and Candle
//! - `libtorch`: Enable LibTorch backend for Burn

pub mod types;
pub mod traits;
pub mod scheduler;

// Re-export commonly used types
pub use types::*;
pub use traits::*;
pub use scheduler::{
    SchedulerConfig, SchedulerState,
    BetaSchedule, PredictionType, TimestepSpacing,
    default_config,
};

// TODO: Migrate and enable these modules from oxidized/src/functional/ai:
// pub mod loader;
// pub mod vae;
// pub mod sd_vae;
// pub mod unet;
// pub mod pipeline;
// pub mod weight_loader;
// pub mod vae_loader;
// pub mod candle_sd;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_config_defaults() {
        let config = GenerationConfig::default();
        assert_eq!(config.steps, 20);
        assert!((config.guidance_scale - 7.5).abs() < 0.01);
    }
}
