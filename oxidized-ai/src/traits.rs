//! Core traits for AI model integration
//!
//! These traits define the interfaces for different types of AI models,
//! enabling flexible integration of diffusion models, VLMs, and more.

use oxidized_core::ImageBuffer;
use std::path::Path;

/// Result type for AI operations
pub type AIResult<T> = Result<T, AIError>;

/// Error types for AI operations
#[derive(Debug, thiserror::Error)]
pub enum AIError {
    #[error("Model not loaded")]
    ModelNotLoaded,
    #[error("Model loading failed: {0}")]
    LoadingFailed(String),
    #[error("Inference failed: {0}")]
    InferenceFailed(String),
    #[error("Invalid input: {0}")]
    InvalidInput(String),
    #[error("Out of memory")]
    OutOfMemory,
    #[error("Backend error: {0}")]
    BackendError(String),
    #[error("Tokenization error: {0}")]
    TokenizationError(String),
    #[error("IO error: {0}")]
    IoError(#[from] std::io::Error),
}

/// Core trait for any image generation model
pub trait ImageGenerator: Send + Sync {
    /// Generate image from text prompt
    fn generate(&self, prompt: &str, config: &super::GenerationConfig) -> AIResult<GeneratedImage>;

    /// Generate with progress callback
    fn generate_with_progress(
        &self,
        prompt: &str,
        config: &super::GenerationConfig,
        on_progress: Box<dyn Fn(Progress) + Send>,
    ) -> AIResult<GeneratedImage>;

    /// Check if model is loaded and ready
    fn is_ready(&self) -> bool;

    /// Get model info
    fn model_info(&self) -> ModelInfo;
}

/// Trait for image-to-image transformation
pub trait ImageTransformer: Send + Sync {
    /// Transform image based on prompt
    fn transform(
        &self,
        image: &ImageBuffer,
        prompt: &str,
        config: &super::GenerationConfig,
    ) -> AIResult<GeneratedImage>;

    /// Inpaint masked region
    fn inpaint(
        &self,
        image: &ImageBuffer,
        mask: &ImageBuffer,
        prompt: &str,
        config: &super::GenerationConfig,
    ) -> AIResult<GeneratedImage>;

    /// Outpaint/extend image
    fn outpaint(
        &self,
        image: &ImageBuffer,
        direction: OutpaintDirection,
        prompt: &str,
        config: &super::GenerationConfig,
    ) -> AIResult<GeneratedImage>;
}

/// Trait for instruction-based image editing (Qwen, InstructPix2Pix, etc.)
/// These models take an image + text instruction and output an edited image
pub trait InstructionEditor: Send + Sync {
    /// Edit image based on natural language instruction
    fn edit(
        &self,
        image: &ImageBuffer,
        instruction: &str,
        config: &super::GenerationConfig,
    ) -> AIResult<GeneratedImage>;

    /// Edit with additional negative instruction
    fn edit_with_negative(
        &self,
        image: &ImageBuffer,
        instruction: &str,
        negative_instruction: Option<&str>,
        config: &super::GenerationConfig,
    ) -> AIResult<GeneratedImage>;

    /// Get supported instruction types
    fn supported_instructions(&self) -> Vec<&'static str> {
        vec![
            "style transfer",
            "object removal",
            "object addition",
            "color adjustment",
            "background change",
            "artistic effect",
        ]
    }
}

/// Trait for vision-language models (understanding, not editing)
pub trait VisionLanguageModel: Send + Sync {
    /// Generate text description of image
    fn describe(&self, image: &ImageBuffer, prompt: Option<&str>) -> AIResult<String>;

    /// Answer question about image
    fn visual_qa(&self, image: &ImageBuffer, question: &str) -> AIResult<String>;

    /// Segment image based on text description
    fn segment(&self, image: &ImageBuffer, target: &str) -> AIResult<ImageBuffer>;
}

/// Trait for model loading/management
pub trait ModelLoaderTrait: Send + Sync {
    type Model;

    /// Load model from path
    fn load(path: &Path) -> AIResult<Self::Model>;

    /// Load model from HuggingFace
    fn from_huggingface(repo_id: &str, revision: Option<&str>) -> AIResult<Self::Model>;

    /// Unload model from memory
    fn unload(&mut self);

    /// Get memory usage
    fn memory_usage(&self) -> MemoryUsage;
}

/// Trait for training/fine-tuning support
pub trait Trainable: Send + Sync {
    type TrainingConfig;

    /// Start training
    fn train(
        &mut self,
        dataset: &dyn TrainingDataset,
        config: Self::TrainingConfig,
        on_progress: Box<dyn Fn(TrainingProgress) + Send>,
    ) -> AIResult<()>;

    /// Save checkpoint
    fn save_checkpoint(&self, path: &Path) -> AIResult<()>;

    /// Load checkpoint
    fn load_checkpoint(&mut self, path: &Path) -> AIResult<()>;
}

/// Training dataset trait
pub trait TrainingDataset: Send + Sync {
    fn len(&self) -> usize;
    fn is_empty(&self) -> bool { self.len() == 0 }
    fn get_sample(&self, index: usize) -> Option<TrainingSample>;
}

/// A training sample
#[derive(Debug, Clone)]
pub struct TrainingSample {
    pub image: ImageBuffer,
    pub prompt: String,
    pub metadata: Option<serde_json::Value>,
}

/// Generated image result
#[derive(Debug, Clone)]
pub struct GeneratedImage {
    pub buffer: ImageBuffer,
    pub seed: u64,
    pub generation_time_ms: u64,
    pub metadata: GenerationMetadata,
}

impl GeneratedImage {
    pub fn new(buffer: ImageBuffer, seed: u64, time_ms: u64) -> Self {
        Self {
            buffer,
            seed,
            generation_time_ms: time_ms,
            metadata: GenerationMetadata::default(),
        }
    }
}

/// Metadata about the generation
#[derive(Debug, Clone, Default)]
pub struct GenerationMetadata {
    pub prompt: String,
    pub negative_prompt: Option<String>,
    pub model_name: String,
    pub steps: u32,
    pub guidance_scale: f32,
}

/// Progress information
#[derive(Debug, Clone)]
pub struct Progress {
    pub current_step: u32,
    pub total_steps: u32,
    pub stage: ProgressStage,
    pub preview: Option<ImageBuffer>,
}

impl Progress {
    pub fn percent(&self) -> f32 {
        if self.total_steps == 0 { return 0.0; }
        (self.current_step as f32 / self.total_steps as f32) * 100.0
    }
}

/// Current stage of generation
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProgressStage {
    Loading,
    Preprocessing,
    Encoding,
    Denoising,
    Decoding,
    Postprocessing,
    Complete,
}

/// Training progress
#[derive(Debug, Clone)]
pub struct TrainingProgress {
    pub epoch: u32,
    pub total_epochs: u32,
    pub step: u64,
    pub loss: f32,
    pub learning_rate: f32,
}

/// Model information
#[derive(Debug, Clone)]
pub struct ModelInfo {
    pub name: String,
    pub version: String,
    pub model_type: ModelType,
    pub native_resolution: (u32, u32),
    pub supported_features: Vec<String>,
}

/// Type of model
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ModelType {
    Diffusion,
    VisionLanguage,
    ImageEncoder,
    TextEncoder,
    Upscaler,
    Custom,
}

/// Memory usage info
#[derive(Debug, Clone, Default)]
pub struct MemoryUsage {
    pub model_bytes: u64,
    pub cache_bytes: u64,
    pub peak_bytes: u64,
}

/// Direction for outpainting
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OutpaintDirection {
    Top,
    Bottom,
    Left,
    Right,
    All,
}
