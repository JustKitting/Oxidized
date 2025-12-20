//! Shape - geometric form

/// Shape - geometric form
/// Circle and Rect are built-in; Custom allows bitmap masks.
#[derive(Debug, Clone, PartialEq)]
pub enum Shape {
    Circle,
    Rect,
    /// Custom shape defined by a bitmap mask
    Custom(Vec<u8>),
}

impl Default for Shape {
    fn default() -> Self {
        Self::Rect
    }
}

impl Shape {
    pub fn is_circle(&self) -> bool {
        matches!(self, Self::Circle)
    }

    pub fn is_rect(&self) -> bool {
        matches!(self, Self::Rect)
    }

    pub fn is_custom(&self) -> bool {
        matches!(self, Self::Custom(_))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shape_predicates() {
        assert!(Shape::Circle.is_circle());
        assert!(!Shape::Circle.is_rect());

        assert!(Shape::Rect.is_rect());
        assert!(!Shape::Rect.is_circle());

        assert!(Shape::Custom(vec![0, 255]).is_custom());
    }
}
