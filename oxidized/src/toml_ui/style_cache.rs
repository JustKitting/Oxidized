//! Style Cache Resource - Currently unused, kept for future style caching

use std::collections::HashMap;
use bevy::prelude::*;

/// Cache of loaded styles (for future use)
#[derive(Resource, Default)]
pub struct StyleCache {
    #[allow(dead_code)]
    styles: HashMap<String, String>,
}
