//! oxidized-settings: User-configurable settings for the Oxidized ecosystem.
//!
//! This crate provides:
//! - Application settings (AI backend, UI preferences)
//! - Keybind configuration with conflict detection
//! - TOML-based configuration with fallback defaults
//!
//! Configuration files are loaded from:
//! 1. Project root (./settings.toml, ./keybinds.toml) - for per-project overrides
//! 2. User config dir (~/.config/oxidized/) - for user-wide defaults
//! 3. Built-in defaults - hardcoded fallbacks

mod error;
mod settings;
mod keybinds;
mod loader;

pub use error::{ConfigError, ConfigResult};
pub use settings::{Settings, GpuBackend, ResolvedBackend, AiSettings, UiSettings, detect_nvidia_gpu};
pub use keybinds::{Keybinds, KeybindConflict, Action};
pub use loader::{ConfigLoader, ConfigPaths};
