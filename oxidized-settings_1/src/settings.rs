//! Application settings.

use serde::{Deserialize, Serialize};

/// GPU backend selection for AI operations.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum GpuBackend {
    #[default]
    Auto,
    Cuda,
    Cpu,
}

impl GpuBackend {
    /// Resolve Auto to the best available backend.
    pub fn resolve_with<F: Fn() -> bool>(&self, detect_nvidia: F) -> ResolvedBackend {
        match self {
            GpuBackend::Auto => {
                if detect_nvidia() {
                    ResolvedBackend::Cuda
                } else {
                    ResolvedBackend::Cpu
                }
            }
            GpuBackend::Cuda => ResolvedBackend::Cuda,
            GpuBackend::Cpu => ResolvedBackend::Cpu,
        }
    }

    pub fn resolve(&self) -> ResolvedBackend {
        self.resolve_with(detect_nvidia_gpu)
    }
}

/// Resolved GPU backend after auto-detection.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ResolvedBackend {
    Cuda,
    Cpu,
}

/// Detect if an NVIDIA GPU is available.
pub fn detect_nvidia_gpu() -> bool {
    if let Ok(output) = std::process::Command::new("nvidia-smi")
        .arg("--query-gpu=name")
        .arg("--format=csv,noheader")
        .output()
    {
        if output.status.success() && !output.stdout.is_empty() {
            return true;
        }
    }

    if std::path::Path::new("/proc/driver/nvidia").exists() {
        return true;
    }

    if let Ok(entries) = std::fs::read_dir("/dev") {
        for entry in entries.flatten() {
            if let Some(name) = entry.file_name().to_str() {
                if name.starts_with("nvidia") {
                    return true;
                }
            }
        }
    }

    false
}

/// AI generation settings.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AiSettings {
    pub gpu_backend: GpuBackend,
    pub default_steps: usize,
    pub default_width: usize,
    pub default_height: usize,
}

impl Default for AiSettings {
    fn default() -> Self {
        Self {
            gpu_backend: GpuBackend::Auto,
            default_steps: 4,
            default_width: 512,
            default_height: 512,
        }
    }
}

/// UI-related settings.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UiSettings {
    pub theme: String,
    pub show_grid_by_default: bool,
    pub grid_size: f32,
    pub grid_color: [u8; 4],
    pub auto_save_interval_secs: u64,
    pub max_auto_saves: usize,
    pub max_recent_files: usize,
    pub show_layer_thumbnails: bool,
}

impl Default for UiSettings {
    fn default() -> Self {
        Self {
            theme: "dark".to_string(),
            show_grid_by_default: false,
            grid_size: 32.0,
            grid_color: [128, 128, 128, 64],
            auto_save_interval_secs: 300,
            max_auto_saves: 5,
            max_recent_files: 10,
            show_layer_thumbnails: true,
        }
    }
}

/// Complete application settings.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Settings {
    #[serde(default)]
    pub ai: AiSettings,
    #[serde(default)]
    pub ui: UiSettings,
}

impl Settings {
    /// Get the config file path in user config directory.
    pub fn config_path() -> Option<std::path::PathBuf> {
        dirs::config_dir().map(|p| p.join("oxidized").join("settings.toml"))
    }

    /// Load settings from config file or return defaults.
    pub fn load() -> Self {
        if let Some(path) = Self::config_path() {
            if path.exists() {
                if let Ok(content) = std::fs::read_to_string(&path) {
                    if let Ok(settings) = toml::from_str(&content) {
                        return settings;
                    }
                }
            }
        }
        Self::default()
    }

    /// Save settings to config file.
    pub fn save(&self) -> Result<(), std::io::Error> {
        if let Some(path) = Self::config_path() {
            if let Some(parent) = path.parent() {
                std::fs::create_dir_all(parent)?;
            }
            let content = toml::to_string_pretty(self)
                .map_err(|e| std::io::Error::new(std::io::ErrorKind::Other, e))?;
            std::fs::write(&path, content)?;
        }
        Ok(())
    }

    /// Default TOML content for settings file.
    pub fn default_toml() -> &'static str {
        r#"# Oxidized Settings
# Edit this file to customize application behavior.

[ai]
# GPU backend: "auto", "cuda", or "cpu"
gpu_backend = "auto"
# Default AI generation parameters
default_steps = 4
default_width = 512
default_height = 512

[ui]
# Theme: "dark" or "light"
theme = "dark"
# Grid settings
show_grid_by_default = false
grid_size = 32.0
grid_color = [128, 128, 128, 64]
# Auto-save interval in seconds (0 to disable)
auto_save_interval_secs = 300
max_auto_saves = 5
max_recent_files = 10
show_layer_thumbnails = true
"#
    }

    /// Merge with defaults for any missing fields.
    pub fn with_defaults(self) -> Self {
        // Settings uses serde defaults, so this is mainly for documentation.
        // In the future, individual field validation could happen here.
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_settings_default() {
        let settings = Settings::default();
        assert_eq!(settings.ai.default_steps, 4);
        assert_eq!(settings.ai.gpu_backend, GpuBackend::Auto);
    }

    #[test]
    fn test_gpu_backend_resolve() {
        assert_eq!(GpuBackend::Cuda.resolve(), ResolvedBackend::Cuda);
        assert_eq!(GpuBackend::Cpu.resolve(), ResolvedBackend::Cpu);
    }

    #[test]
    fn test_settings_toml_roundtrip() {
        let settings = Settings::default();
        let toml_str = toml::to_string_pretty(&settings).unwrap();
        let parsed: Settings = toml::from_str(&toml_str).unwrap();
        assert_eq!(parsed.ai.default_steps, settings.ai.default_steps);
    }
}
