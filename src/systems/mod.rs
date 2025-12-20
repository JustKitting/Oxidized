// Systems for the Oxidized image editing framework
// Organized into focused modules for maintainability

pub mod painting_system;
pub mod layer_systems;
pub mod brush_systems;
pub mod canvas_systems;
pub mod selection_systems;
pub mod file_systems;
pub mod history_systems;
pub mod ui_systems;
pub mod toast_systems;

// Re-export all public items
pub use painting_system::*;
pub use layer_systems::*;
pub use brush_systems::*;
pub use canvas_systems::*;
pub use selection_systems::*;
pub use file_systems::*;
pub use history_systems::*;
pub use ui_systems::*;
pub use toast_systems::*;
