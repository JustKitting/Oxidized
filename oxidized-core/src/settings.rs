//! Application settings - re-exports from oxidized-settings.
//!
//! Settings types are defined in oxidized-settings for reuse across the ecosystem.
//! This module re-exports them for backward compatibility.

pub use oxidized_settings::{
    Settings as SettingsState,
    GpuBackend,
    ResolvedBackend,
    AiSettings,
    UiSettings,
    detect_nvidia_gpu,
};
