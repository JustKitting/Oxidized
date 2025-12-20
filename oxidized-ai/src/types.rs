//! Core types for AI model configuration and results
//!
//! These types are backend-agnostic and can work with Burn, ONNX, or other inference engines.

use serde::{Deserialize, Serialize};

/// Configuration for image generation
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GenerationConfig {
    /// Number of inference steps
    pub steps: u32,
    /// Classifier-free guidance scale
    pub guidance_scale: f32,
    /// Output width (will be rounded to multiple of 8)
    pub width: u32,
    /// Output height (will be rounded to multiple of 8)
    pub height: u32,
    /// Random seed (None = random)
    pub seed: Option<u64>,
    /// Strength for img2img (0.0-1.0)
    pub strength: f32,
    /// Negative prompt
    pub negative_prompt: Option<String>,
    /// Scheduler type
    pub scheduler: SchedulerType,
    /// Batch size
    pub batch_size: u32,
    /// Enable tiled VAE for large images
    pub tiled_vae: bool,
    /// Enable attention slicing for memory efficiency
    pub attention_slicing: bool,
}

impl Default for GenerationConfig {
    fn default() -> Self {
        Self {
            steps: 20,
            guidance_scale: 7.5,
            width: 512,
            height: 512,
            seed: None,
            strength: 0.75,
            negative_prompt: None,
            scheduler: SchedulerType::Euler,
            batch_size: 1,
            tiled_vae: false,
            attention_slicing: false,
        }
    }
}

impl GenerationConfig {
    /// Fast preview settings
    pub fn preview() -> Self {
        Self {
            steps: 8,
            guidance_scale: 5.0,
            width: 256,
            height: 256,
            ..Default::default()
        }
    }

    /// High quality settings
    pub fn high_quality() -> Self {
        Self {
            steps: 50,
            guidance_scale: 7.5,
            width: 768,
            height: 768,
            scheduler: SchedulerType::DPMPlusPlus2M,
            ..Default::default()
        }
    }

    /// SDXL settings
    pub fn sdxl() -> Self {
        Self {
            steps: 30,
            guidance_scale: 7.0,
            width: 1024,
            height: 1024,
            scheduler: SchedulerType::Euler,
            ..Default::default()
        }
    }

    /// Validate and clamp values
    pub fn validated(mut self) -> Self {
        // Round to multiple of 8
        self.width = ((self.width + 7) / 8) * 8;
        self.height = ((self.height + 7) / 8) * 8;

        // Clamp values
        self.width = self.width.clamp(64, 2048);
        self.height = self.height.clamp(64, 2048);
        self.steps = self.steps.clamp(1, 150);
        self.guidance_scale = self.guidance_scale.clamp(1.0, 30.0);
        self.strength = self.strength.clamp(0.0, 1.0);
        self.batch_size = self.batch_size.clamp(1, 8);

        self
    }

    pub fn with_size(mut self, width: u32, height: u32) -> Self {
        self.width = width;
        self.height = height;
        self.validated()
    }

    pub fn with_seed(mut self, seed: u64) -> Self {
        self.seed = Some(seed);
        self
    }
}

/// Scheduler types for diffusion
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum SchedulerType {
    DDPM,
    DDIM,
    #[default]
    Euler,
    EulerA,
    DPMPlusPlus2M,
    DPMPlusPlus2MKarras,
    LCM,
    UniPC,
}

impl SchedulerType {
    /// Suggested steps for this scheduler
    pub fn suggested_steps(&self) -> u32 {
        match self {
            Self::DDPM => 50,
            Self::DDIM => 25,
            Self::Euler => 20,
            Self::EulerA => 20,
            Self::DPMPlusPlus2M => 20,
            Self::DPMPlusPlus2MKarras => 20,
            Self::LCM => 4,
            Self::UniPC => 15,
        }
    }
}

/// Model variant identifier
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum ModelVariant {
    /// Stable Diffusion 1.5
    SD15,
    /// Stable Diffusion 2.1
    SD21,
    /// Stable Diffusion XL
    SDXL,
    /// FLUX models
    Flux,
    /// Qwen-VL
    QwenVL,
    /// LLaVA
    LLaVA,
    /// Custom model with name
    Custom(String),
}

impl Default for ModelVariant {
    fn default() -> Self {
        Self::SD15
    }
}

/// Precision for model inference
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum Precision {
    /// 32-bit float
    F32,
    /// 16-bit float (recommended for GPU)
    #[default]
    F16,
    /// 16-bit bfloat
    BF16,
    /// 8-bit quantized
    INT8,
    /// 4-bit quantized
    INT4,
}

/// Backend for inference
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum Backend {
    /// Burn with WGPU (cross-platform GPU)
    #[default]
    Wgpu,
    /// Burn with Torch backend
    Torch,
    /// ONNX Runtime
    Onnx,
    /// TensorRT (NVIDIA)
    TensorRT,
    /// CPU only
    Cpu,
}

/// LoRA configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LoraConfig {
    pub path: String,
    pub weight: f32,
}

impl Default for LoraConfig {
    fn default() -> Self {
        Self {
            path: String::new(),
            weight: 1.0,
        }
    }
}

/// Controlnet configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ControlnetConfig {
    pub model_path: String,
    pub control_type: ControlType,
    pub weight: f32,
    pub guidance_start: f32,
    pub guidance_end: f32,
}

/// Types of controlnet conditioning
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ControlType {
    Canny,
    Depth,
    Pose,
    Scribble,
    Seg,
    Lineart,
    Softedge,
    Tile,
    Inpaint,
}

/// VLM (Vision-Language Model) specific config
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VLMConfig {
    pub max_tokens: u32,
    pub temperature: f32,
    pub top_p: f32,
    pub top_k: u32,
    pub system_prompt: Option<String>,
}

impl Default for VLMConfig {
    fn default() -> Self {
        Self {
            max_tokens: 512,
            temperature: 0.7,
            top_p: 0.9,
            top_k: 50,
            system_prompt: None,
        }
    }
}

/// Training configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TrainingConfig {
    pub learning_rate: f32,
    pub epochs: u32,
    pub batch_size: u32,
    pub gradient_accumulation_steps: u32,
    pub warmup_steps: u32,
    pub save_every_n_steps: u32,
    pub mixed_precision: bool,
    pub use_lora: bool,
    pub lora_rank: u32,
}

impl Default for TrainingConfig {
    fn default() -> Self {
        Self {
            learning_rate: 1e-5,
            epochs: 10,
            batch_size: 1,
            gradient_accumulation_steps: 4,
            warmup_steps: 100,
            save_every_n_steps: 500,
            mixed_precision: true,
            use_lora: true,
            lora_rank: 16,
        }
    }
}
