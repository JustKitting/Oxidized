//! Type-safe coordinate system for image editing.
//!
//! Coordinates flow: Screen -> Canvas -> Buffer
//! Each type prevents mixing coordinate spaces at compile time.
//! Built on primitives: Offset, Size
//!
//! Zoom is derived from the ratio of canvas_size to buffer_size.
//! No separate zoom primitive needed - it's implicit in the size relationship.

use crate::primitives::{Offset, Size};

/// Screen coordinates (window pixels, origin top-left)
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ScreenPos(pub Offset);

impl ScreenPos {
    pub fn new(x: f64, y: f64) -> Self {
        Self(Offset::new(x, y))
    }

    pub fn x(&self) -> f64 { self.0.x }
    pub fn y(&self) -> f64 { self.0.y }
}

/// Canvas coordinates (relative to canvas widget, origin top-left)
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CanvasPos(pub Offset);

impl CanvasPos {
    pub fn new(x: f64, y: f64) -> Self {
        Self(Offset::new(x, y))
    }

    pub fn x(&self) -> f64 { self.0.x }
    pub fn y(&self) -> f64 { self.0.y }
}

/// Buffer coordinates (image pixels, origin top-left)
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BufferPos {
    pub x: u32,
    pub y: u32,
}

impl BufferPos {
    pub fn new(x: u32, y: u32) -> Self {
        Self { x, y }
    }

    /// Convert to linear index for buffer access
    pub fn to_index(&self, width: u32) -> usize {
        (self.y * width + self.x) as usize
    }
}

/// Context needed for coordinate transformations.
/// Built from ECS queries, passed to pure functions.
/// Composed from: Offset + Size (zoom derived from size ratio)
#[derive(Debug, Clone)]
pub struct CoordContext {
    /// Canvas top-left corner in screen space
    pub canvas_origin: Offset,
    /// Canvas display size in screen pixels
    pub canvas_size: Size,
    /// Actual image dimensions (the buffer)
    pub buffer_size: Size,
    /// Pan offset in buffer pixels
    pub pan: Offset,
}

impl CoordContext {
    /// Create a new coordinate context
    pub fn new(
        canvas_origin: Offset,
        canvas_size: Size,
        buffer_size: Size,
        pan: Offset,
    ) -> Self {
        Self {
            canvas_origin,
            canvas_size,
            buffer_size,
            pan,
        }
    }

    /// Derive zoom factor from size ratio (canvas / buffer)
    /// A 800x600 canvas displaying a 400x300 buffer = 2x zoom
    pub fn zoom_factor(&self) -> f32 {
        if self.buffer_size.width == 0.0 {
            1.0
        } else {
            self.canvas_size.width / self.buffer_size.width
        }
    }

    /// Screen -> Canvas (returns None if outside canvas)
    pub fn screen_to_canvas(&self, pos: ScreenPos) -> Option<CanvasPos> {
        let x = pos.x() - self.canvas_origin.x;
        let y = pos.y() - self.canvas_origin.y;

        if x >= 0.0 && x < self.canvas_size.width as f64 && y >= 0.0 && y < self.canvas_size.height as f64 {
            Some(CanvasPos::new(x, y))
        } else {
            None
        }
    }

    /// Canvas -> Buffer (returns None if outside buffer)
    pub fn canvas_to_buffer(&self, pos: CanvasPos) -> Option<BufferPos> {
        let zoom = self.zoom_factor() as f64;
        let buffer_x = (pos.x() / zoom) + self.pan.x;
        let buffer_y = (pos.y() / zoom) + self.pan.y;

        if buffer_x >= 0.0
            && buffer_x < self.buffer_size.width as f64
            && buffer_y >= 0.0
            && buffer_y < self.buffer_size.height as f64
        {
            Some(BufferPos {
                x: buffer_x as u32,
                y: buffer_y as u32,
            })
        } else {
            None
        }
    }

    /// Screen -> Buffer (convenience, returns None if outside)
    pub fn screen_to_buffer(&self, pos: ScreenPos) -> Option<BufferPos> {
        self.screen_to_canvas(pos)
            .and_then(|c| self.canvas_to_buffer(c))
    }

    /// Check if a screen position is within the canvas bounds
    pub fn is_in_canvas(&self, pos: ScreenPos) -> bool {
        self.screen_to_canvas(pos).is_some()
    }

    /// Check if a buffer position is valid for this context
    pub fn is_valid_buffer_pos(&self, pos: BufferPos) -> bool {
        (pos.x as f32) < self.buffer_size.width && (pos.y as f32) < self.buffer_size.height
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_screen_to_canvas() {
        let ctx = CoordContext {
            canvas_origin: Offset::new(300.0, 0.0), // sidebar width
            canvas_size: Size::new(800.0, 600.0),
            buffer_size: Size::new(800.0, 600.0),   // 1:1 zoom
            pan: Offset::ZERO,
        };

        // Click at screen (400, 100) should be canvas (100, 100)
        let screen = ScreenPos::new(400.0, 100.0);
        let canvas = ctx.screen_to_canvas(screen).unwrap();
        assert_eq!(canvas.x(), 100.0);
        assert_eq!(canvas.y(), 100.0);

        // Click in sidebar should return None
        let sidebar = ScreenPos::new(100.0, 100.0);
        assert!(ctx.screen_to_canvas(sidebar).is_none());
    }

    #[test]
    fn test_canvas_to_buffer_no_zoom() {
        let ctx = CoordContext {
            canvas_origin: Offset::new(300.0, 0.0),
            canvas_size: Size::new(800.0, 600.0),
            buffer_size: Size::new(800.0, 600.0),   // 1:1 zoom
            pan: Offset::ZERO,
        };

        assert_eq!(ctx.zoom_factor(), 1.0);

        // At 1:1 zoom, canvas position equals buffer position
        let canvas = CanvasPos::new(200.0, 100.0);
        let buffer = ctx.canvas_to_buffer(canvas).unwrap();
        assert_eq!(buffer.x, 200);
        assert_eq!(buffer.y, 100);
    }

    #[test]
    fn test_canvas_to_buffer_with_zoom() {
        let ctx = CoordContext {
            canvas_origin: Offset::new(300.0, 0.0),
            canvas_size: Size::new(800.0, 600.0),   // display size
            buffer_size: Size::new(400.0, 300.0),   // half size = 2x zoom
            pan: Offset::ZERO,
        };

        assert_eq!(ctx.zoom_factor(), 2.0);

        // Canvas (200, 100) at 2x zoom should be buffer (100, 50)
        let canvas = CanvasPos::new(200.0, 100.0);
        let buffer = ctx.canvas_to_buffer(canvas).unwrap();
        assert_eq!(buffer.x, 100);
        assert_eq!(buffer.y, 50);
    }

    #[test]
    fn test_canvas_to_buffer_with_pan() {
        let ctx = CoordContext {
            canvas_origin: Offset::new(300.0, 0.0),
            canvas_size: Size::new(800.0, 600.0),
            buffer_size: Size::new(800.0, 600.0),
            pan: Offset::new(50.0, 25.0), // panned right and down
        };

        // Canvas (0, 0) with pan should be buffer (50, 25)
        let canvas = CanvasPos::new(0.0, 0.0);
        let buffer = ctx.canvas_to_buffer(canvas).unwrap();
        assert_eq!(buffer.x, 50);
        assert_eq!(buffer.y, 25);
    }

    #[test]
    fn test_screen_to_buffer() {
        let ctx = CoordContext {
            canvas_origin: Offset::new(300.0, 0.0),
            canvas_size: Size::new(800.0, 600.0),
            buffer_size: Size::new(800.0, 600.0),
            pan: Offset::ZERO,
        };

        // Screen (400, 100) -> canvas (100, 100) -> buffer (100, 100)
        let screen = ScreenPos::new(400.0, 100.0);
        let buffer = ctx.screen_to_buffer(screen).unwrap();
        assert_eq!(buffer.x, 100);
        assert_eq!(buffer.y, 100);

        // Click in sidebar should return None
        let sidebar = ScreenPos::new(100.0, 100.0);
        assert!(ctx.screen_to_buffer(sidebar).is_none());
    }

    #[test]
    fn test_buffer_pos_to_index() {
        let pos = BufferPos::new(10, 5);
        let index = pos.to_index(100); // 100 pixel wide image
        assert_eq!(index, 510); // 5 * 100 + 10
    }
}
