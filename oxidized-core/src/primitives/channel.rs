//! Channel - a single color channel value (0-255)
//!
//! Used for pixel RGBA values with type-safe bounds.

/// A single color channel value, bounded to [0, 255].
///
/// Unlike using raw u8, this type provides explicit construction
/// from f32/i32 intermediate values with proper saturation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Default)]
pub struct Channel(u8);

impl Channel {
    pub const MIN: u8 = 0;
    pub const MAX: u8 = 255;

    /// Create from a u8 value (always valid)
    pub const fn new(value: u8) -> Self {
        Self(value)
    }

    /// Create from f32, saturating to valid range
    /// This is the proper way to convert intermediate calculations back to channel values
    pub fn from_f32(value: f32) -> Self {
        if value <= 0.0 {
            Self(0)
        } else if value >= 255.0 {
            Self(255)
        } else {
            Self(value.round() as u8)
        }
    }

    /// Create from i32, saturating to valid range
    pub fn from_i32(value: i32) -> Self {
        if value <= 0 {
            Self(0)
        } else if value >= 255 {
            Self(255)
        } else {
            Self(value as u8)
        }
    }

    /// Get the raw u8 value
    pub const fn value(&self) -> u8 {
        self.0
    }

    /// Convert to f32 for calculations
    pub const fn as_f32(&self) -> f32 {
        self.0 as f32
    }

    /// Convert to normalized f32 [0.0, 1.0]
    pub fn normalized(&self) -> f32 {
        self.0 as f32 / 255.0
    }

    /// Create from normalized f32 [0.0, 1.0]
    pub fn from_normalized(value: f32) -> Self {
        Self::from_f32(value * 255.0)
    }
}

impl From<u8> for Channel {
    fn from(value: u8) -> Self {
        Self::new(value)
    }
}

impl From<Channel> for u8 {
    fn from(channel: Channel) -> Self {
        channel.0
    }
}

/// A complete RGBA pixel with type-safe channel values
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Pixel {
    pub r: Channel,
    pub g: Channel,
    pub b: Channel,
    pub a: Channel,
}

impl Pixel {
    /// Create a new pixel from raw u8 values
    pub const fn new(r: u8, g: u8, b: u8, a: u8) -> Self {
        Self {
            r: Channel::new(r),
            g: Channel::new(g),
            b: Channel::new(b),
            a: Channel::new(a),
        }
    }

    /// Create from a [u8; 4] array
    pub const fn from_array(rgba: [u8; 4]) -> Self {
        Self::new(rgba[0], rgba[1], rgba[2], rgba[3])
    }

    /// Convert to [u8; 4] array
    pub const fn to_array(&self) -> [u8; 4] {
        [self.r.0, self.g.0, self.b.0, self.a.0]
    }

    /// Create from f32 values (saturating)
    pub fn from_f32(r: f32, g: f32, b: f32, a: f32) -> Self {
        Self {
            r: Channel::from_f32(r),
            g: Channel::from_f32(g),
            b: Channel::from_f32(b),
            a: Channel::from_f32(a),
        }
    }

    /// Create opaque black
    pub const fn black() -> Self {
        Self::new(0, 0, 0, 255)
    }

    /// Create opaque white
    pub const fn white() -> Self {
        Self::new(255, 255, 255, 255)
    }

    /// Create transparent
    pub const fn transparent() -> Self {
        Self::new(0, 0, 0, 0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn channel_from_f32_saturates() {
        assert_eq!(Channel::from_f32(-10.0).value(), 0);
        assert_eq!(Channel::from_f32(0.0).value(), 0);
        assert_eq!(Channel::from_f32(127.5).value(), 128); // rounds
        assert_eq!(Channel::from_f32(255.0).value(), 255);
        assert_eq!(Channel::from_f32(300.0).value(), 255);
    }

    #[test]
    fn channel_from_i32_saturates() {
        assert_eq!(Channel::from_i32(-10).value(), 0);
        assert_eq!(Channel::from_i32(128).value(), 128);
        assert_eq!(Channel::from_i32(300).value(), 255);
    }

    #[test]
    fn pixel_from_array() {
        let p = Pixel::from_array([100, 150, 200, 255]);
        assert_eq!(p.to_array(), [100, 150, 200, 255]);
    }

    #[test]
    fn pixel_from_f32_saturates() {
        let p = Pixel::from_f32(-10.0, 127.5, 300.0, 255.0);
        assert_eq!(p.to_array(), [0, 128, 255, 255]);
    }
}
