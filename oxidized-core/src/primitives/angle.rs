//! Angle - rotation in radians

use std::f64::consts::PI;

/// Angle in radians, normalized to [-PI, PI]
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd, Default)]
pub struct Angle(f64);

impl Angle {
    pub const ZERO: Self = Self(0.0);
    pub const HALF_PI: Self = Self(PI / 2.0);
    pub const PI: Self = Self(PI);
    pub const TAU: Self = Self(0.0); // 2*PI normalizes to 0

    pub fn new(radians: f64) -> Self {
        Self(Self::normalize(radians))
    }

    pub fn from_degrees(degrees: f64) -> Self {
        Self::new(degrees * PI / 180.0)
    }

    pub const fn radians(&self) -> f64 {
        self.0
    }

    pub fn degrees(&self) -> f64 {
        self.0 * 180.0 / PI
    }

    fn normalize(radians: f64) -> f64 {
        let mut r = radians % (2.0 * PI);
        if r > PI {
            r -= 2.0 * PI;
        } else if r < -PI {
            r += 2.0 * PI;
        }
        r
    }

    pub fn rotate(&self, by: Self) -> Self {
        Self::new(self.0 + by.0)
    }

    /// Flip/reflect (add 180 degrees and negate)
    pub fn reflect(&self) -> Self {
        Self::new(PI - self.0)
    }

    /// Create angle from mouse drag delta (pixels to radians)
    /// Sensitivity: 1 pixel = 0.5 degrees
    pub fn from_drag_delta(pixels: f64) -> Self {
        Self::new(pixels * 0.00872665) // 0.5 degrees in radians
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn angle_normalization() {
        let a = Angle::from_degrees(360.0);
        assert!((a.degrees()).abs() < 0.0001);

        let b = Angle::from_degrees(-180.0);
        assert!((b.degrees() - (-180.0)).abs() < 0.0001 || (b.degrees() - 180.0).abs() < 0.0001);
    }

    #[test]
    fn angle_rotation() {
        let a = Angle::from_degrees(45.0);
        let b = a.rotate(Angle::from_degrees(45.0));
        assert!((b.degrees() - 90.0).abs() < 0.0001);
    }
}
