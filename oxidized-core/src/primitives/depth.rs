//! Depth - z-order for layering

/// Depth - z-order for layering
/// Higher values render on top of lower values.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Depth(pub i32);

impl Depth {
    pub const fn new(value: i32) -> Self {
        Self(value)
    }

    pub fn value(&self) -> i32 {
        self.0
    }

    pub fn above(&self) -> Self {
        Self(self.0 + 1)
    }

    pub fn below(&self) -> Self {
        Self(self.0 - 1)
    }
}

impl Default for Depth {
    fn default() -> Self {
        Self(0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn depth_ordering() {
        let d = Depth::new(10);
        assert_eq!(d.above().value(), 11);
        assert_eq!(d.below().value(), 9);
    }

    #[test]
    fn depth_comparison() {
        assert!(Depth::new(10) > Depth::new(5));
        assert!(Depth::new(-5) < Depth::new(0));
    }
}
