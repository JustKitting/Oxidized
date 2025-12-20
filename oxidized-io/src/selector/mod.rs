//! File selector state.

use std::path::{Path, PathBuf};
use std::fs;

#[derive(Clone, Copy, PartialEq, Eq, Default, Debug)]
pub enum Mode {
    #[default]
    Open,
    Save,
}

#[derive(Clone, Copy, PartialEq, Eq, Default, Debug)]
pub enum Filter {
    #[default]
    Images,
    Projects,
    All,
}

impl Filter {
    pub fn matches(&self, path: &Path) -> bool {
        if path.is_dir() { return true; }
        let ext = path.extension().and_then(|e| e.to_str()).map(|e| e.to_lowercase());
        match self {
            Filter::Images => matches!(ext.as_deref(), Some("png" | "jpg" | "jpeg" | "bmp" | "gif" | "webp" | "tiff" | "tif")),
            Filter::Projects => matches!(ext.as_deref(), Some("oxd" | "json" | "oxidized")),
            Filter::All => true,
        }
    }
}

#[derive(Clone, Debug)]
pub struct Entry {
    pub name: String,
    pub path: PathBuf,
    pub is_dir: bool,
    pub size: u64,
}

#[derive(Clone, Debug)]
pub struct State {
    pub is_open: bool,
    pub current_path: PathBuf,
    pub selected: Option<PathBuf>,
    pub entries: Vec<Entry>,
    pub mode: Mode,
    pub filter: Filter,
    pub needs_rebuild: bool,
}

impl Default for State {
    fn default() -> Self {
        Self {
            is_open: false,
            current_path: dirs::home_dir().unwrap_or_else(|| PathBuf::from("/")),
            selected: None,
            entries: Vec::new(),
            mode: Mode::Open,
            filter: Filter::Images,
            needs_rebuild: false,
        }
    }
}

impl State {
    pub fn open(&mut self, mode: Mode, filter: Filter) {
        self.is_open = true;
        self.mode = mode;
        self.filter = filter;
        self.selected = None;
        self.refresh();
    }

    pub fn close(&mut self) {
        self.is_open = false;
        self.selected = None;
    }

    pub fn navigate(&mut self, path: PathBuf) {
        if path.is_dir() {
            self.current_path = path;
            self.selected = None;
            self.refresh();
        }
    }

    pub fn navigate_up(&mut self) {
        if let Some(parent) = self.current_path.parent() {
            self.current_path = parent.to_path_buf();
            self.selected = None;
            self.refresh();
        }
    }

    pub fn navigate_home(&mut self) {
        self.navigate(dirs::home_dir().unwrap_or_else(|| PathBuf::from("/")));
    }

    pub fn select(&mut self, entry: &Entry) {
        if entry.is_dir {
            self.navigate(entry.path.clone());
        } else {
            self.selected = Some(entry.path.clone());
        }
    }

    pub fn refresh(&mut self) {
        self.entries.clear();
        self.needs_rebuild = true;

        let Ok(read_dir) = fs::read_dir(&self.current_path) else { return };

        let mut dirs = Vec::new();
        let mut files = Vec::new();

        for entry in read_dir.flatten() {
            let path = entry.path();
            let name = entry.file_name().to_string_lossy().to_string();
            if name.starts_with('.') { continue; }
            if !self.filter.matches(&path) { continue; }

            let is_dir = path.is_dir();
            let size = entry.metadata().map(|m| m.len()).unwrap_or(0);
            let e = Entry { name, path, is_dir, size };

            if is_dir { dirs.push(e); } else { files.push(e); }
        }

        dirs.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
        files.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));

        self.entries.extend(dirs);
        self.entries.extend(files);
    }

    pub fn get(&self, index: usize) -> Option<&Entry> {
        self.entries.get(index)
    }
}
