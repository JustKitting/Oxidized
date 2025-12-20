//! Quantity - count/amount

/// Quantity - count/amount
/// 0 = not rendered/deleted, also used for "how many"
/// Can represent flow rate, instance count, etc.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Quantity(pub u32);

impl Quantity {
    pub const fn new(value: u32) -> Self {
        Self(value)
    }

    pub fn value(&self) -> u32 {
        self.0
    }

    pub fn is_zero(&self) -> bool {
        self.0 == 0
    }

    pub fn is_rendered(&self) -> bool {
        self.0 > 0
    }
}

impl Default for Quantity {
    fn default() -> Self {
        Self(1)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quantity_rendering() {
        assert!(!Quantity::new(0).is_rendered());
        assert!(Quantity::new(1).is_rendered());
        assert!(Quantity::new(100).is_rendered());
    }
}
