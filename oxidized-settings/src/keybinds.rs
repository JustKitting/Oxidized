//! Keyboard shortcut bindings.

use std::collections::HashMap;
use serde::{Deserialize, Serialize};

/// Keybind conflict warning.
#[derive(Debug, Clone)]
pub struct KeybindConflict {
    pub key_combo: String,
    pub actions: Vec<String>,
}

/// Named actions that can be bound to keys.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Action {
    // File operations
    NewProject,
    OpenProject,
    OpenImage,
    Save,
    SaveAs,
    Export,
    ExportAs,
    Quit,

    // Edit operations
    Undo,
    Redo,
    Cut,
    Copy,
    Paste,
    SelectAll,
    Deselect,

    // View operations (implemented via ScaleBy action)
    ViewScaleUp,
    ViewScaleDown,
    ViewFit,
    ViewActual,
    ToggleGrid,
    ResetView,

    // Tools
    Brush,
    Eraser,
    Fill,
    Eyedropper,
    SelectionRect,
    SelectionFree,

    // Brush adjustments
    BrushSizeUp,
    BrushSizeDown,
    BrushOpacityUp,
    BrushOpacityDown,

    // Layer operations
    ToggleLayerVisibility,
    AddLayer,
    DeleteLayer,
    MergeDown,

    // AI operations
    GenerateImage,
}

impl Action {
    pub fn as_str(&self) -> &'static str {
        match self {
            Action::NewProject => "new_project",
            Action::OpenProject => "open_project",
            Action::OpenImage => "open_image",
            Action::Save => "save",
            Action::SaveAs => "save_as",
            Action::Export => "export",
            Action::ExportAs => "export_as",
            Action::Quit => "quit",
            Action::Undo => "undo",
            Action::Redo => "redo",
            Action::Cut => "cut",
            Action::Copy => "copy",
            Action::Paste => "paste",
            Action::SelectAll => "select_all",
            Action::Deselect => "deselect",
            Action::ViewScaleUp => "view_scale_up",
            Action::ViewScaleDown => "view_scale_down",
            Action::ViewFit => "view_fit",
            Action::ViewActual => "view_actual",
            Action::ToggleGrid => "toggle_grid",
            Action::ResetView => "reset_view",
            Action::Brush => "brush",
            Action::Eraser => "eraser",
            Action::Fill => "fill",
            Action::Eyedropper => "eyedropper",
            Action::SelectionRect => "selection_rect",
            Action::SelectionFree => "selection_free",
            Action::BrushSizeUp => "brush_size_up",
            Action::BrushSizeDown => "brush_size_down",
            Action::BrushOpacityUp => "brush_opacity_up",
            Action::BrushOpacityDown => "brush_opacity_down",
            Action::ToggleLayerVisibility => "toggle_layer_visibility",
            Action::AddLayer => "add_layer",
            Action::DeleteLayer => "delete_layer",
            Action::MergeDown => "merge_down",
            Action::GenerateImage => "generate_image",
        }
    }
}

/// Keybinds configuration.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Keybinds {
    #[serde(default)]
    pub shortcuts: HashMap<String, String>,
}

impl Keybinds {
    /// Detect keybind conflicts.
    pub fn detect_conflicts(&self) -> Vec<KeybindConflict> {
        let mut key_to_actions: HashMap<String, Vec<String>> = HashMap::new();

        for (action, key_combo) in &self.shortcuts {
            let normalized = Self::normalize_key_combo(key_combo);
            key_to_actions
                .entry(normalized)
                .or_default()
                .push(action.clone());
        }

        key_to_actions
            .into_iter()
            .filter(|(_, actions)| actions.len() > 1)
            .map(|(key_combo, actions)| KeybindConflict { key_combo, actions })
            .collect()
    }

    /// Normalize a key combo for consistent comparison.
    pub fn normalize_key_combo(combo: &str) -> String {
        let mut parts: Vec<&str> = combo.split('+').collect();
        let main_key = parts.pop().unwrap_or("");

        let mut modifiers: Vec<String> = parts
            .iter()
            .map(|m| match m.to_lowercase().as_str() {
                "controlleft" | "controlright" | "control" | "ctrl" => "Ctrl".to_string(),
                "altleft" | "altright" | "alt" => "Alt".to_string(),
                "shiftleft" | "shiftright" | "shift" => "Shift".to_string(),
                "superleft" | "superright" | "super" | "meta" | "win" => "Super".to_string(),
                other => other.to_string(),
            })
            .collect();

        modifiers.sort();

        if modifiers.is_empty() {
            main_key.to_uppercase()
        } else {
            format!("{}+{}", modifiers.join("+"), main_key.to_uppercase())
        }
    }

    /// Get the key combo for an action.
    pub fn get(&self, action: &str) -> Option<&String> {
        self.shortcuts.get(action)
    }

    /// Get the key combo for an action (alias for compatibility).
    pub fn get_key_combo(&self, action: &str) -> Option<&String> {
        self.shortcuts.get(action)
    }

    /// Set a keybind (alias for compatibility).
    pub fn set_keybind(&mut self, action: &str, key_combo: &str) {
        self.set(action, key_combo);
    }

    /// Remove a keybind (alias for compatibility).
    pub fn remove_keybind(&mut self, action: &str) {
        self.remove(action);
    }

    /// Set a keybind.
    pub fn set(&mut self, action: &str, key_combo: &str) {
        self.shortcuts.insert(action.to_string(), key_combo.to_string());
    }

    /// Remove a keybind.
    pub fn remove(&mut self, action: &str) {
        self.shortcuts.remove(action);
    }

    /// Load default keybinds.
    pub fn load_defaults(&mut self) {
        self.shortcuts.clear();
        // File operations
        self.set("new_project", "Ctrl+N");
        self.set("open_project", "Ctrl+O");
        self.set("open_image", "Ctrl+Shift+O");
        self.set("save", "Ctrl+S");
        self.set("save_as", "Ctrl+Shift+S");
        self.set("export", "Ctrl+E");
        self.set("export_as", "Ctrl+Shift+E");
        self.set("quit", "Ctrl+Q");

        // Edit operations
        self.set("undo", "Ctrl+Z");
        self.set("redo", "Ctrl+Shift+Z");
        self.set("cut", "Ctrl+X");
        self.set("copy", "Ctrl+C");
        self.set("paste", "Ctrl+V");
        self.set("select_all", "Ctrl+A");
        self.set("deselect", "Ctrl+D");

        // View operations (scale canvas view)
        self.set("view_scale_up", "Ctrl+Equal");
        self.set("view_scale_down", "Ctrl+Minus");
        self.set("view_fit", "Ctrl+0");
        self.set("view_actual", "Ctrl+1");
        self.set("toggle_grid", "Ctrl+Quote");
        self.set("reset_view", "Home");

        // Tools
        self.set("brush", "B");
        self.set("eraser", "E");
        self.set("fill", "G");
        self.set("eyedropper", "I");
        self.set("selection_rect", "M");
        self.set("selection_free", "L");

        // Brush adjustments
        self.set("brush_size_up", "BracketRight");
        self.set("brush_size_down", "BracketLeft");
        self.set("brush_opacity_up", "Shift+BracketRight");
        self.set("brush_opacity_down", "Shift+BracketLeft");

        // Layer operations
        self.set("toggle_layer_visibility", "V");
        self.set("add_layer", "Ctrl+Shift+N");
        self.set("delete_layer", "Delete");
        self.set("merge_down", "Ctrl+M");

        // AI operations
        self.set("generate_image", "Ctrl+G");
    }

    /// Create with default keybinds.
    pub fn with_defaults() -> Self {
        let mut keybinds = Self::default();
        keybinds.load_defaults();
        keybinds
    }

    /// Default TOML content for keybinds file.
    pub fn default_toml() -> &'static str {
        r#"# Oxidized Keybinds Configuration
# Format: action = "Modifier+Key"
# Modifiers: Ctrl, Alt, Shift, Super
# Keys: A-Z, 0-9, F1-F12, Space, Enter, Tab, Escape, Delete, etc.

[shortcuts]
# File operations
new_project = "Ctrl+N"
open_project = "Ctrl+O"
open_image = "Ctrl+Shift+O"
save = "Ctrl+S"
save_as = "Ctrl+Shift+S"
export = "Ctrl+E"
export_as = "Ctrl+Shift+E"
quit = "Ctrl+Q"

# Edit operations
undo = "Ctrl+Z"
redo = "Ctrl+Shift+Z"
cut = "Ctrl+X"
copy = "Ctrl+C"
paste = "Ctrl+V"
select_all = "Ctrl+A"
deselect = "Ctrl+D"

# View operations (scale canvas view)
view_scale_up = "Ctrl+Equal"
view_scale_down = "Ctrl+Minus"
view_fit = "Ctrl+0"
view_actual = "Ctrl+1"
toggle_grid = "Ctrl+Quote"
reset_view = "Home"

# Tools
brush = "B"
eraser = "E"
fill = "G"
eyedropper = "I"
selection_rect = "M"
selection_free = "L"

# Brush adjustments
brush_size_up = "BracketRight"
brush_size_down = "BracketLeft"
brush_opacity_up = "Shift+BracketRight"
brush_opacity_down = "Shift+BracketLeft"

# Layer operations
toggle_layer_visibility = "V"
add_layer = "Ctrl+Shift+N"
delete_layer = "Delete"
merge_down = "Ctrl+M"

# AI operations
generate_image = "Ctrl+G"
"#
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_keybinds_conflict_detection() {
        let mut keybinds = Keybinds::default();
        keybinds.set("save", "Ctrl+S");
        keybinds.set("special_save", "Ctrl+S");

        let conflicts = keybinds.detect_conflicts();
        assert_eq!(conflicts.len(), 1);
        assert!(conflicts[0].actions.contains(&"save".to_string()));
        assert!(conflicts[0].actions.contains(&"special_save".to_string()));
    }

    #[test]
    fn test_normalize_key_combo() {
        assert_eq!(Keybinds::normalize_key_combo("Ctrl+S"), "Ctrl+S");
        assert_eq!(Keybinds::normalize_key_combo("ControlLeft+S"), "Ctrl+S");
        assert_eq!(Keybinds::normalize_key_combo("Control+s"), "Ctrl+S");
        assert_eq!(Keybinds::normalize_key_combo("Shift+Ctrl+S"), "Ctrl+Shift+S");
        assert_eq!(Keybinds::normalize_key_combo("Ctrl+Shift+S"), "Ctrl+Shift+S");
    }

    #[test]
    fn test_keybinds_toml_roundtrip() {
        let keybinds = Keybinds::with_defaults();
        let toml_str = toml::to_string_pretty(&keybinds).unwrap();
        let parsed: Keybinds = toml::from_str(&toml_str).unwrap();
        assert_eq!(parsed.get("save"), keybinds.get("save"));
    }
}
