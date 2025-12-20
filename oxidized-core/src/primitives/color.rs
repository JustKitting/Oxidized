//! Color - RGBA representation

#[cfg(feature = "reflect")]
use bevy_reflect::Reflect;

/// Color - RGBA representation with values constrained to [0.0, 1.0]
#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "reflect", derive(Reflect))]
pub struct Color {
    r: f64,
    g: f64,
    b: f64,
    a: f64,
}

impl Color {
    pub const BLACK: Color = Color::rgba(0.0, 0.0, 0.0, 1.0);
    pub const WHITE: Color = Color::rgba(1.0, 1.0, 1.0, 1.0);
    pub const RED: Color = Color::rgba(1.0, 0.0, 0.0, 1.0);
    pub const GREEN: Color = Color::rgba(0.0, 1.0, 0.0, 1.0);
    pub const BLUE: Color = Color::rgba(0.0, 0.0, 1.0, 1.0);
    pub const TRANSPARENT: Color = Color::rgba(0.0, 0.0, 0.0, 0.0);

    /// Create a new Color (RGB, alpha = 1.0). Panics if any value outside [0.0, 1.0]
    #[track_caller]
    pub const fn new(r: f64, g: f64, b: f64) -> Self {
        Self::rgba(r, g, b, 1.0)
    }

    /// Create a new RGBA Color. Panics if any value outside [0.0, 1.0]
    #[track_caller]
    pub const fn rgba(r: f64, g: f64, b: f64, a: f64) -> Self {
        if r < 0.0 || r > 1.0 {
            panic!("Color red channel out of bounds [0.0, 1.0]");
        }
        if g < 0.0 || g > 1.0 {
            panic!("Color green channel out of bounds [0.0, 1.0]");
        }
        if b < 0.0 || b > 1.0 {
            panic!("Color blue channel out of bounds [0.0, 1.0]");
        }
        if a < 0.0 || a > 1.0 {
            panic!("Color alpha channel out of bounds [0.0, 1.0]");
        }
        Self { r, g, b, a }
    }

    pub const fn rgb(r: f64, g: f64, b: f64) -> Self {
        Self::new(r, g, b)
    }

    /// Convert from u8 values (0-255) to normalized (0.0-1.0)
    pub fn from_u8(r: u8, g: u8, b: u8) -> Self {
        Self {
            r: r as f64 / 255.0,
            g: g as f64 / 255.0,
            b: b as f64 / 255.0,
            a: 1.0,
        }
    }

    /// Convert from u8 RGBA values (0-255) to normalized (0.0-1.0)
    pub fn from_rgba(r: u8, g: u8, b: u8, a: u8) -> Self {
        Self {
            r: r as f64 / 255.0,
            g: g as f64 / 255.0,
            b: b as f64 / 255.0,
            a: a as f64 / 255.0,
        }
    }

    /// Convert to u8 array [r, g, b]
    pub fn to_u8(&self) -> [u8; 3] {
        [
            (self.r * 255.0) as u8,
            (self.g * 255.0) as u8,
            (self.b * 255.0) as u8,
        ]
    }

    /// Convert to u8 RGBA array [r, g, b, a]
    pub fn to_rgba(&self) -> [u8; 4] {
        [
            (self.r * 255.0) as u8,
            (self.g * 255.0) as u8,
            (self.b * 255.0) as u8,
            (self.a * 255.0) as u8,
        ]
    }

    /// Get red channel value
    pub const fn r(&self) -> f64 {
        self.r
    }

    /// Get green channel value
    pub const fn g(&self) -> f64 {
        self.g
    }

    /// Get blue channel value
    pub const fn b(&self) -> f64 {
        self.b
    }

    /// Get alpha channel value
    pub const fn a(&self) -> f64 {
        self.a
    }
}

impl Default for Color {
    fn default() -> Self {
        Self::BLACK
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // Compile-time validation
    const BLACK: Color = Color::new(0.0, 0.0, 0.0);
    const WHITE: Color = Color::new(1.0, 1.0, 1.0);
    const RED: Color = Color::new(1.0, 0.0, 0.0);

    #[test]
    fn color_const_valid() {
        assert_eq!(BLACK.r(), 0.0);
        assert_eq!(WHITE.r(), 1.0);
        assert_eq!(RED.r(), 1.0);
        assert_eq!(RED.g(), 0.0);
    }

    #[test]
    fn color_conversions() {
        let c = Color::from_u8(255, 128, 0);
        assert!((c.r() - 1.0).abs() < 0.01);
        assert!((c.g() - 0.502).abs() < 0.01);
        assert!((c.b() - 0.0).abs() < 0.01);

        let bytes = c.to_u8();
        assert_eq!(bytes[0], 255);
        assert!(bytes[1] >= 127 && bytes[1] <= 128);
        assert_eq!(bytes[2], 0);
    }

    #[test]
    #[should_panic(expected = "out of bounds")]
    fn color_invalid_negative() {
        let _ = Color::new(-0.1, 0.0, 0.0);
    }

    #[test]
    #[should_panic(expected = "out of bounds")]
    fn color_invalid_over() {
        let _ = Color::new(0.0, 1.1, 0.0);
    }
}
