//! oxidized-io: File I/O operations for the Oxidized ecosystem.
//!
//! This crate handles all file operations including:
//! - Project save/load
//! - Image export/import
//! - File selector state
//! - Recent files tracking
//! - Auto-save functionality

mod error;
mod buffer;
pub mod project;
pub mod export;
pub mod import;
pub mod selector;
pub mod recent;
pub mod autosave;
pub mod paths;
mod image_ops;
mod current_file;
mod settings;

pub use error::{IoError, IoResult};
pub use buffer::ImageBuffer;
pub use image_ops::{resize, crop, composite};
pub use current_file::CurrentFile;
pub use settings::Settings;

// Re-export commonly used types
pub use project::{ProjectData, CanvasData, LayerData, BrushData, PROJECT_EXTENSION};
pub use selector::{State as SelectorState, Mode as SelectorMode, Filter as SelectorFilter, Entry as SelectorEntry};
