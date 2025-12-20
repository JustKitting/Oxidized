//! Size - dimensions (width and height)

/// Size - dimensions (width and height)
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Size {
    pub width: f32,
    pub height: f32,
}

impl Size {
    pub const fn new(width: f32, height: f32) -> Self {
        Self { width, height }
    }

    pub const fn square(side: f32) -> Self {
        Self { width: side, height: side }
    }

    pub fn area(&self) -> f32 {
        self.width * self.height
    }

    pub fn aspect_ratio(&self) -> f32 {
        if self.height == 0.0 {
            0.0
        } else {
            self.width / self.height
        }
    }

    pub fn scale(&self, factor: f32) -> Self {
        Self {
            width: self.width * factor,
            height: self.height * factor,
        }
    }
}

impl Default for Size {
    fn default() -> Self {
        Self::new(0.0, 0.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn size_calculations() {
        let s = Size::new(100.0, 50.0);
        assert_eq!(s.area(), 5000.0);
        assert_eq!(s.aspect_ratio(), 2.0);
    }

    #[test]
    fn size_scaling() {
        let s = Size::new(10.0, 20.0).scale(2.0);
        assert_eq!(s.width, 20.0);
        assert_eq!(s.height, 40.0);
    }
}
