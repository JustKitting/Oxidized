//! Project file operations.

mod types;
mod validation;
mod io;

pub use types::{ProjectData, CanvasData, LayerData, BrushData};
pub use validation::validate_project;
pub use io::{serialize, deserialize, save, load, backup};

pub const PROJECT_EXTENSION: &str = "oxidized";
