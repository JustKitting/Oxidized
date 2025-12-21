//! File selector for Oxidized - uses native rfd dialogs
//!
//! This module provides the FileSelectedEvent message for communicating
//! file selections from native dialogs to the rest of the application.

use bevy::prelude::*;
use std::path::PathBuf;

/// File selector mode
#[derive(Clone, Copy, PartialEq, Eq, Default)]
pub enum FileSelectorMode {
    #[default]
    Open,
    Save,
}

/// Event for file selection (used with native rfd dialogs)
#[derive(Clone, bevy::ecs::message::Message)]
pub struct FileSelectedEvent {
    pub path: PathBuf,
    pub mode: FileSelectorMode,
}

/// Plugin for file selector
pub struct FileSelectorPlugin;

impl Plugin for FileSelectorPlugin {
    fn build(&self, app: &mut App) {
        app.add_message::<FileSelectedEvent>();
    }
}
