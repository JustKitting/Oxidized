//! Noise schedulers for diffusion models
//!
//! This module provides scheduler configuration and traits.
//! Actual implementations will depend on the chosen backend (Burn, ONNX, etc.)

use crate::SchedulerType;

/// Scheduler configuration
#[derive(Debug, Clone)]
pub struct SchedulerConfig {
    /// Number of training timesteps
    pub num_train_timesteps: u32,
    /// Beta schedule start
    pub beta_start: f32,
    /// Beta schedule end
    pub beta_end: f32,
    /// Beta schedule type
    pub beta_schedule: BetaSchedule,
    /// Prediction type
    pub prediction_type: PredictionType,
    /// Timestep spacing
    pub timestep_spacing: TimestepSpacing,
}

impl Default for SchedulerConfig {
    fn default() -> Self {
        Self {
            num_train_timesteps: 1000,
            beta_start: 0.00085,
            beta_end: 0.012,
            beta_schedule: BetaSchedule::ScaledLinear,
            prediction_type: PredictionType::Epsilon,
            timestep_spacing: TimestepSpacing::Leading,
        }
    }
}

/// Beta schedule types
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum BetaSchedule {
    Linear,
    #[default]
    ScaledLinear,
    SquaredCosCapV2,
}

/// What the model predicts
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum PredictionType {
    /// Model predicts noise
    #[default]
    Epsilon,
    /// Model predicts sample directly
    Sample,
    /// Model predicts velocity
    VPrediction,
}

/// How timesteps are spaced
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum TimestepSpacing {
    #[default]
    Leading,
    Trailing,
    Linspace,
}

/// Get default config for a scheduler type
pub fn default_config(scheduler_type: SchedulerType) -> SchedulerConfig {
    match scheduler_type {
        SchedulerType::DDPM => SchedulerConfig {
            prediction_type: PredictionType::Epsilon,
            ..Default::default()
        },
        SchedulerType::DDIM => SchedulerConfig {
            prediction_type: PredictionType::Epsilon,
            timestep_spacing: TimestepSpacing::Leading,
            ..Default::default()
        },
        SchedulerType::Euler | SchedulerType::EulerA => SchedulerConfig {
            prediction_type: PredictionType::Epsilon,
            timestep_spacing: TimestepSpacing::Trailing,
            ..Default::default()
        },
        SchedulerType::DPMPlusPlus2M | SchedulerType::DPMPlusPlus2MKarras => SchedulerConfig {
            prediction_type: PredictionType::Epsilon,
            timestep_spacing: TimestepSpacing::Linspace,
            ..Default::default()
        },
        SchedulerType::LCM => SchedulerConfig {
            num_train_timesteps: 1000,
            prediction_type: PredictionType::Epsilon,
            ..Default::default()
        },
        SchedulerType::UniPC => SchedulerConfig {
            prediction_type: PredictionType::Epsilon,
            timestep_spacing: TimestepSpacing::Linspace,
            ..Default::default()
        },
    }
}

/// Precomputed scheduler values (alphas_cumprod, sigmas, etc.)
#[derive(Debug, Clone)]
pub struct SchedulerState {
    pub timesteps: Vec<f32>,
    pub alphas_cumprod: Vec<f32>,
    pub sigmas: Vec<f32>,
    pub init_noise_sigma: f32,
}

impl SchedulerState {
    /// Compute scheduler state from config
    pub fn from_config(config: &SchedulerConfig, num_inference_steps: u32) -> Self {
        let num_train = config.num_train_timesteps as usize;

        // Compute betas
        let betas: Vec<f32> = match config.beta_schedule {
            BetaSchedule::Linear => {
                (0..num_train)
                    .map(|i| {
                        config.beta_start
                            + (config.beta_end - config.beta_start) * (i as f32 / (num_train - 1) as f32)
                    })
                    .collect()
            }
            BetaSchedule::ScaledLinear => {
                (0..num_train)
                    .map(|i| {
                        let t = i as f32 / (num_train - 1) as f32;
                        (config.beta_start.sqrt() + t * (config.beta_end.sqrt() - config.beta_start.sqrt()))
                            .powi(2)
                    })
                    .collect()
            }
            BetaSchedule::SquaredCosCapV2 => {
                (0..num_train)
                    .map(|i| {
                        let t = i as f32 / num_train as f32;
                        let alpha_cumprod = ((t + 0.008) / 1.008 * std::f32::consts::FRAC_PI_2).cos().powi(2);
                        let prev = if i == 0 {
                            1.0
                        } else {
                            let t_prev = (i - 1) as f32 / num_train as f32;
                            ((t_prev + 0.008) / 1.008 * std::f32::consts::FRAC_PI_2).cos().powi(2)
                        };
                        (1.0 - alpha_cumprod / prev).clamp(0.0, 0.999)
                    })
                    .collect()
            }
        };

        // Compute alphas and cumulative product
        let alphas: Vec<f32> = betas.iter().map(|b| 1.0 - b).collect();
        let mut alphas_cumprod = Vec::with_capacity(num_train);
        let mut cumprod = 1.0f32;
        for &alpha in &alphas {
            cumprod *= alpha;
            alphas_cumprod.push(cumprod);
        }

        // Compute sigmas
        let sigmas: Vec<f32> = alphas_cumprod
            .iter()
            .map(|&a| ((1.0 - a) / a).sqrt())
            .collect();

        // Compute timesteps based on spacing
        let timesteps = Self::compute_timesteps(
            config.num_train_timesteps,
            num_inference_steps,
            config.timestep_spacing,
        );

        let init_noise_sigma = sigmas.last().copied().unwrap_or(1.0);

        Self {
            timesteps,
            alphas_cumprod,
            sigmas,
            init_noise_sigma,
        }
    }

    fn compute_timesteps(
        num_train: u32,
        num_inference: u32,
        spacing: TimestepSpacing,
    ) -> Vec<f32> {
        match spacing {
            TimestepSpacing::Leading => {
                let step = num_train as f32 / num_inference as f32;
                (0..num_inference)
                    .rev()
                    .map(|i| (i as f32 * step).round())
                    .collect()
            }
            TimestepSpacing::Trailing => {
                let step = num_train as f32 / num_inference as f32;
                (0..num_inference)
                    .rev()
                    .map(|i| ((i as f32 + 1.0) * step - 1.0).round())
                    .collect()
            }
            TimestepSpacing::Linspace => {
                (0..num_inference)
                    .rev()
                    .map(|i| {
                        let t = i as f32 / (num_inference - 1).max(1) as f32;
                        (t * (num_train - 1) as f32).round()
                    })
                    .collect()
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_scheduler_config_default() {
        let config = SchedulerConfig::default();
        assert_eq!(config.num_train_timesteps, 1000);
        assert!((config.beta_start - 0.00085).abs() < 0.0001);
    }

    #[test]
    fn test_scheduler_state() {
        let config = SchedulerConfig::default();
        let state = SchedulerState::from_config(&config, 20);
        assert_eq!(state.timesteps.len(), 20);
        assert_eq!(state.alphas_cumprod.len(), 1000);
    }
}
