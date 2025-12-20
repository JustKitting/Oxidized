//! Configuration file loading with fallback chain.

use std::path::PathBuf;
use crate::{ConfigError, ConfigResult, Settings, Keybinds};

/// Configuration file paths.
#[derive(Debug, Clone)]
pub struct ConfigPaths {
    /// Project root directory (current working directory or explicit)
    pub project_root: Option<PathBuf>,
    /// User config directory (~/.config/oxidized/)
    pub user_config: PathBuf,
}

impl Default for ConfigPaths {
    fn default() -> Self {
        Self {
            project_root: std::env::current_dir().ok(),
            user_config: dirs::config_dir()
                .unwrap_or_else(|| PathBuf::from("."))
                .join("oxidized"),
        }
    }
}

impl ConfigPaths {
    /// Get all possible paths for a config file, in priority order.
    pub fn settings_paths(&self) -> Vec<PathBuf> {
        let mut paths = Vec::new();

        // 1. Project root (highest priority)
        if let Some(ref root) = self.project_root {
            paths.push(root.join("settings.toml"));
        }

        // 2. User config directory
        paths.push(self.user_config.join("settings.toml"));

        paths
    }

    /// Get all possible paths for keybinds file, in priority order.
    pub fn keybinds_paths(&self) -> Vec<PathBuf> {
        let mut paths = Vec::new();

        // 1. Project root (highest priority)
        if let Some(ref root) = self.project_root {
            paths.push(root.join("keybinds.toml"));
        }

        // 2. User config directory
        paths.push(self.user_config.join("keybinds.toml"));

        paths
    }
}

/// Result of loading configuration.
#[derive(Debug)]
pub struct LoadResult<T> {
    pub config: T,
    pub loaded_from: Option<PathBuf>,
    pub warnings: Vec<String>,
}

/// Configuration loader with fallback chain support.
#[derive(Debug, Default)]
pub struct ConfigLoader {
    pub paths: ConfigPaths,
}

impl ConfigLoader {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_project_root(mut self, root: PathBuf) -> Self {
        self.paths.project_root = Some(root);
        self
    }

    /// Load settings from the first available file, or return defaults.
    pub fn load_settings(&self) -> LoadResult<Settings> {
        let mut warnings = Vec::new();

        for path in self.paths.settings_paths() {
            if !path.exists() {
                continue;
            }

            match std::fs::read_to_string(&path) {
                Ok(content) => {
                    match toml::from_str::<Settings>(&content) {
                        Ok(settings) => {
                            return LoadResult {
                                config: settings,
                                loaded_from: Some(path),
                                warnings,
                            };
                        }
                        Err(e) => {
                            warnings.push(format!(
                                "Error parsing {:?}: {}. Trying next source.",
                                path, e
                            ));
                        }
                    }
                }
                Err(e) => {
                    warnings.push(format!(
                        "Error reading {:?}: {}. Trying next source.",
                        path, e
                    ));
                }
            }
        }

        // No valid file found, use defaults
        LoadResult {
            config: Settings::default(),
            loaded_from: None,
            warnings,
        }
    }

    /// Load keybinds from the first available file, or return defaults.
    pub fn load_keybinds(&self) -> LoadResult<Keybinds> {
        let mut warnings = Vec::new();

        for path in self.paths.keybinds_paths() {
            if !path.exists() {
                continue;
            }

            match std::fs::read_to_string(&path) {
                Ok(content) => {
                    match toml::from_str::<Keybinds>(&content) {
                        Ok(keybinds) => {
                            // Check for conflicts
                            let conflicts = keybinds.detect_conflicts();
                            for conflict in &conflicts {
                                warnings.push(format!(
                                    "Keybind conflict: {} -> {}",
                                    conflict.key_combo,
                                    conflict.actions.join(", ")
                                ));
                            }

                            return LoadResult {
                                config: keybinds,
                                loaded_from: Some(path),
                                warnings,
                            };
                        }
                        Err(e) => {
                            warnings.push(format!(
                                "Error parsing {:?}: {}. Trying next source.",
                                path, e
                            ));
                        }
                    }
                }
                Err(e) => {
                    warnings.push(format!(
                        "Error reading {:?}: {}. Trying next source.",
                        path, e
                    ));
                }
            }
        }

        // No valid file found, use defaults
        LoadResult {
            config: Keybinds::with_defaults(),
            loaded_from: None,
            warnings,
        }
    }

    /// Save settings to the user config directory.
    pub fn save_settings(&self, settings: &Settings) -> ConfigResult<PathBuf> {
        let path = self.paths.user_config.join("settings.toml");
        self.save_to_path(settings, &path)?;
        Ok(path)
    }

    /// Save keybinds to the user config directory.
    pub fn save_keybinds(&self, keybinds: &Keybinds) -> ConfigResult<PathBuf> {
        let path = self.paths.user_config.join("keybinds.toml");
        self.save_to_path(keybinds, &path)?;
        Ok(path)
    }

    /// Create default config files in project root (for per-project overrides).
    pub fn create_project_configs(&self) -> ConfigResult<()> {
        let Some(ref root) = self.paths.project_root else {
            return Err(ConfigError::ValidationError(
                "No project root set".to_string()
            ));
        };

        let settings_path = root.join("settings.toml");
        if !settings_path.exists() {
            std::fs::write(&settings_path, Settings::default_toml())?;
        }

        let keybinds_path = root.join("keybinds.toml");
        if !keybinds_path.exists() {
            std::fs::write(&keybinds_path, Keybinds::default_toml())?;
        }

        Ok(())
    }

    /// Create default config files in user config directory.
    pub fn create_user_configs(&self) -> ConfigResult<()> {
        std::fs::create_dir_all(&self.paths.user_config)?;

        let settings_path = self.paths.user_config.join("settings.toml");
        if !settings_path.exists() {
            std::fs::write(&settings_path, Settings::default_toml())?;
        }

        let keybinds_path = self.paths.user_config.join("keybinds.toml");
        if !keybinds_path.exists() {
            std::fs::write(&keybinds_path, Keybinds::default_toml())?;
        }

        Ok(())
    }

    fn save_to_path<T: serde::Serialize>(&self, config: &T, path: &PathBuf) -> ConfigResult<()> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let content = toml::to_string_pretty(config)?;
        std::fs::write(path, content)?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::env::temp_dir;

    #[test]
    fn test_config_paths_default() {
        let paths = ConfigPaths::default();
        assert!(paths.user_config.ends_with("oxidized"));
    }

    #[test]
    fn test_loader_returns_defaults_when_no_files() {
        let loader = ConfigLoader {
            paths: ConfigPaths {
                project_root: None,
                user_config: temp_dir().join("nonexistent_oxidized_test"),
            },
        };

        let result = loader.load_settings();
        assert!(result.loaded_from.is_none());
        assert_eq!(result.config.ai.default_steps, 4);

        let result = loader.load_keybinds();
        assert!(result.loaded_from.is_none());
        assert!(result.config.get("save").is_some());
    }
}
