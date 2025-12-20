//! Offset - 2D position offset for panning

/// Offset - 2D position offset
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Offset {
    pub x: f64,
    pub y: f64,
}

impl Offset {
    pub const ZERO: Self = Self { x: 0.0, y: 0.0 };

    pub const fn new(x: f64, y: f64) -> Self {
        Self { x, y }
    }

    pub fn translate(&self, dx: f64, dy: f64) -> Self {
        Self {
            x: self.x + dx,
            y: self.y + dy,
        }
    }

    pub fn reset(&self) -> Self {
        Self::ZERO
    }

    pub fn distance(&self, other: &Self) -> f64 {
        let dx = self.x - other.x;
        let dy = self.y - other.y;
        (dx * dx + dy * dy).sqrt()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn offset_translate() {
        let o = Offset::new(10.0, 20.0);
        let translated = o.translate(5.0, -5.0);
        assert_eq!(translated.x, 15.0);
        assert_eq!(translated.y, 15.0);
    }

    #[test]
    fn offset_distance() {
        let a = Offset::ZERO;
        let b = Offset::new(3.0, 4.0);
        assert!((a.distance(&b) - 5.0).abs() < 0.0001);
    }
}
