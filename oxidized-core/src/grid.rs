//! Grid and guides for canvas alignment.

/// Guide orientation
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GuideOrientation {
    Horizontal,
    Vertical,
}

/// A guide line
#[derive(Clone, Debug)]
pub struct Guide {
    pub position: f32,
    pub orientation: GuideOrientation,
    pub color: [u8; 4],
}

/// Grid and guides state
#[derive(Clone, Debug)]
pub struct GridAndGuidesState {
    pub grid_enabled: bool,
    pub grid_size: f32,
    pub grid_color: [u8; 4],
    pub guides: Vec<Guide>,
    pub snap_to_grid: bool,
    pub snap_to_guides: bool,
}

impl Default for GridAndGuidesState {
    fn default() -> Self {
        GridAndGuidesState {
            grid_enabled: true,
            grid_size: 50.0,
            grid_color: [255, 255, 255, 255],
            guides: Vec::new(),
            snap_to_grid: false,
            snap_to_guides: false,
        }
    }
}

impl GridAndGuidesState {
    pub fn toggle_grid(&mut self) {
        self.grid_enabled = !self.grid_enabled;
    }

    pub fn add_guide(&mut self, position: f32, orientation: GuideOrientation) {
        self.guides.push(Guide {
            position,
            orientation,
            color: [0, 255, 255, 255], // Cyan
        });
    }

    pub fn remove_guide(&mut self, index: usize) {
        if index < self.guides.len() {
            self.guides.remove(index);
        }
    }

    pub fn clear_guides(&mut self) {
        self.guides.clear();
    }
}
