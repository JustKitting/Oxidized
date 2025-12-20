//! File operation settings.

#[derive(Clone, Debug)]
pub struct Settings {
    pub auto_save_interval_secs: u64,
    pub max_auto_saves: usize,
    pub backup_on_save: bool,
    pub show_save_dialogs: bool,
    pub max_recent_files: usize,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            auto_save_interval_secs: 300,
            max_auto_saves: 5,
            backup_on_save: true,
            show_save_dialogs: true,
            max_recent_files: 10,
        }
    }
}
