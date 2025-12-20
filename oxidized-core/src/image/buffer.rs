//! Pure image buffer types without ECS dependencies.
//!
//! These types store raw pixel data and can be used with any framework.
//! Uses imbl::Vector for persistent/immutable data structures enabling
//! efficient structural sharing for undo/redo operations.

use imbl::Vector;

#[cfg(feature = "reflect")]
use bevy_reflect::Reflect;

/// Blend modes for compositing layers
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "reflect", derive(Reflect))]
pub enum BlendMode {
    Normal,
    Multiply,
    Screen,
    Overlay,
    SoftLight,
    HardLight,
    ColorDodge,
    ColorBurn,
    Darken,
    Lighten,
    Hue,
    Saturation,
    Color,
    Luminosity,
}

impl Default for BlendMode {
    fn default() -> Self {
        BlendMode::Normal
    }
}

/// A raw pixel buffer for image data.
///
/// This is a pure data structure with no ECS dependencies.
/// Uses imbl::Vector for efficient structural sharing (clone-on-write).
#[derive(Debug, Clone)]
pub struct ImageBuffer {
    pub width: u32,
    pub height: u32,
    pub channels: u8,
    pub data: Vector<u8>,
}

impl ImageBuffer {
    /// Create a new transparent buffer with the given dimensions
    pub fn new(width: u32, height: u32) -> Self {
        let size = (width * height * 4) as usize;
        Self {
            width,
            height,
            channels: 4,
            data: Vector::from(vec![0u8; size]),
        }
    }

    /// Create a buffer from raw data (Vec)
    pub fn from_raw(width: u32, height: u32, data: Vec<u8>) -> Self {
        Self {
            width,
            height,
            channels: 4,
            data: Vector::from(data),
        }
    }

    /// Create a buffer from an imbl::Vector directly
    pub fn from_vector(width: u32, height: u32, data: Vector<u8>) -> Self {
        Self {
            width,
            height,
            channels: 4,
            data,
        }
    }

    /// Create a buffer from an image::RgbaImage
    pub fn from_rgba_image(img: &image::RgbaImage) -> Self {
        let mut data = Vec::with_capacity((img.width() * img.height() * 4) as usize);
        for pixel in img.pixels() {
            data.extend_from_slice(&pixel.0);
        }
        Self {
            width: img.width(),
            height: img.height(),
            channels: 4,
            data: Vector::from(data),
        }
    }

    /// Convert to an image::RgbaImage
    pub fn to_rgba_image(&self) -> image::RgbaImage {
        let vec: Vec<u8> = self.data.iter().copied().collect();
        image::RgbaImage::from_raw(self.width, self.height, vec)
            .expect("Invalid buffer dimensions")
    }

    /// Get pixel at coordinates, returns None if out of bounds
    pub fn get_pixel(&self, x: u32, y: u32) -> Option<[u8; 4]> {
        if x >= self.width || y >= self.height {
            return None;
        }
        let idx = ((y * self.width + x) * 4) as usize;
        if idx + 3 >= self.data.len() {
            return None;
        }
        Some([
            self.data[idx],
            self.data[idx + 1],
            self.data[idx + 2],
            self.data[idx + 3],
        ])
    }

    /// Set pixel at coordinates, returns false if out of bounds
    ///
    /// Note: This mutates in place. For functional style, use `with_pixel`.
    pub fn set_pixel(&mut self, x: u32, y: u32, color: [u8; 4]) -> bool {
        if x >= self.width || y >= self.height {
            return false;
        }
        let idx = ((y * self.width + x) * 4) as usize;
        if idx + 3 >= self.data.len() {
            return false;
        }
        self.data.set(idx, color[0]);
        self.data.set(idx + 1, color[1]);
        self.data.set(idx + 2, color[2]);
        self.data.set(idx + 3, color[3]);
        true
    }

    /// Functional style: return new buffer with pixel changed
    pub fn with_pixel(mut self, x: u32, y: u32, color: [u8; 4]) -> Self {
        self.set_pixel(x, y, color);
        self
    }

    /// Get the linear index for a pixel position
    pub fn pixel_index(&self, x: u32, y: u32) -> Option<usize> {
        if x >= self.width || y >= self.height {
            return None;
        }
        Some(((y * self.width + x) * 4) as usize)
    }

    /// Check if coordinates are within bounds
    pub fn in_bounds(&self, x: u32, y: u32) -> bool {
        x < self.width && y < self.height
    }

    /// Get total pixel count
    pub fn pixel_count(&self) -> usize {
        (self.width * self.height) as usize
    }

    /// Get data length in bytes
    pub fn byte_len(&self) -> usize {
        self.data.len()
    }

    /// Fill with a solid color (mutating)
    pub fn fill(&mut self, color: [u8; 4]) {
        let size = self.data.len();
        let mut new_data = Vector::new();
        for _ in 0..(size / 4) {
            new_data.push_back(color[0]);
            new_data.push_back(color[1]);
            new_data.push_back(color[2]);
            new_data.push_back(color[3]);
        }
        self.data = new_data;
    }

    /// Functional style: return new buffer filled with color
    pub fn filled(mut self, color: [u8; 4]) -> Self {
        self.fill(color);
        self
    }

    /// Get a reference to the underlying data as a slice (for interop)
    /// Note: This may involve allocation if the Vector is fragmented
    pub fn as_slice(&self) -> Vec<u8> {
        self.data.iter().copied().collect()
    }
}

/// A layer containing an image buffer with blend properties.
///
/// Pure data structure without ECS dependencies.
#[derive(Debug, Clone)]
pub struct ImageLayer {
    pub buffer: ImageBuffer,
    pub opacity: f32,
    pub blend_mode: BlendMode,
}

impl ImageLayer {
    /// Create a new layer with the given dimensions
    pub fn new(width: u32, height: u32) -> Self {
        Self {
            buffer: ImageBuffer::new(width, height),
            opacity: 1.0,
            blend_mode: BlendMode::Normal,
        }
    }

    /// Create a layer from an existing buffer
    pub fn from_buffer(buffer: ImageBuffer) -> Self {
        Self {
            buffer,
            opacity: 1.0,
            blend_mode: BlendMode::Normal,
        }
    }

    /// Set opacity (0.0 to 1.0)
    pub fn with_opacity(mut self, opacity: f32) -> Self {
        self.opacity = opacity.clamp(0.0, 1.0);
        self
    }

    /// Set blend mode
    pub fn with_blend_mode(mut self, blend_mode: BlendMode) -> Self {
        self.blend_mode = blend_mode;
        self
    }
}

impl Default for ImageLayer {
    fn default() -> Self {
        Self::new(1024, 1024)
    }
}

/// An item in a group - either a layer or a nested group
#[derive(Debug, Clone)]
pub enum GroupItem {
    Layer(ImageLayer),
    Group(Group),
}

/// A group (folder) that can contain layers or nested groups.
///
/// Groups enable hierarchical layer organization like Photoshop layer folders.
/// A group has its own opacity and blend mode that affect all children.
#[derive(Debug, Clone)]
pub struct Group {
    pub name: String,
    pub items: Vector<GroupItem>,
    pub opacity: f32,
    pub blend_mode: BlendMode,
    pub visible: bool,
    pub expanded: bool,
}

impl Group {
    /// Create a new empty group
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            items: Vector::new(),
            opacity: 1.0,
            blend_mode: BlendMode::Normal,
            visible: true,
            expanded: true,
        }
    }

    /// Create the root group for a canvas
    pub fn root() -> Self {
        Self::new("Root")
    }

    /// Add a layer to this group
    pub fn with_layer(mut self, layer: ImageLayer) -> Self {
        self.items.push_back(GroupItem::Layer(layer));
        self
    }

    /// Add a nested group
    pub fn with_group(mut self, group: Group) -> Self {
        self.items.push_back(GroupItem::Group(group));
        self
    }

    /// Count total layers (including nested groups)
    pub fn layer_count(&self) -> usize {
        self.items.iter().map(|item| match item {
            GroupItem::Layer(_) => 1,
            GroupItem::Group(g) => g.layer_count(),
        }).sum()
    }

    /// Iterate over all layers (flattened, depth-first)
    pub fn layers(&self) -> impl Iterator<Item = &ImageLayer> {
        self.items.iter().flat_map(|item| match item {
            GroupItem::Layer(l) => Box::new(std::iter::once(l)) as Box<dyn Iterator<Item = &ImageLayer>>,
            GroupItem::Group(g) => Box::new(g.layers()),
        })
    }
}

impl Default for Group {
    fn default() -> Self {
        Self::root()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_buffer_creation() {
        let buffer = ImageBuffer::new(100, 100);
        assert_eq!(buffer.width, 100);
        assert_eq!(buffer.height, 100);
        assert_eq!(buffer.data.len(), 100 * 100 * 4);
    }

    #[test]
    fn test_pixel_access() {
        let mut buffer = ImageBuffer::new(10, 10);

        // Set and get pixel
        assert!(buffer.set_pixel(5, 5, [255, 0, 0, 255]));
        assert_eq!(buffer.get_pixel(5, 5), Some([255, 0, 0, 255]));

        // Out of bounds
        assert_eq!(buffer.get_pixel(100, 100), None);
        assert!(!buffer.set_pixel(100, 100, [0, 0, 0, 0]));
    }

    #[test]
    fn test_fill() {
        let mut buffer = ImageBuffer::new(10, 10);
        buffer.fill([255, 128, 64, 255]);

        assert_eq!(buffer.get_pixel(0, 0), Some([255, 128, 64, 255]));
        assert_eq!(buffer.get_pixel(9, 9), Some([255, 128, 64, 255]));
    }

    #[test]
    fn test_layer_default() {
        let layer = ImageLayer::default();
        assert_eq!(layer.opacity, 1.0);
        assert_eq!(layer.blend_mode, BlendMode::Normal);
    }
}
