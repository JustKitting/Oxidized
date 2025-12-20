//! Gradient - color interpolation primitives
//!
//! Gradients define how colors blend across a shape. They are atoms that can
//! be composed with shapes to create gradient-filled elements.

#[cfg(feature = "reflect")]
use bevy_reflect::Reflect;

use super::Color;

/// A color stop in a gradient
#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "reflect", derive(Reflect))]
pub struct ColorStop {
    /// Position along the gradient (0.0 to 1.0)
    pub position: f32,
    /// Color at this position
    pub color: Color,
}

impl ColorStop {
    pub fn new(position: f32, color: Color) -> Self {
        Self {
            position: position.clamp(0.0, 1.0),
            color,
        }
    }
}

/// Gradient direction for linear gradients
#[derive(Debug, Clone, Copy, PartialEq, Default)]
#[cfg_attr(feature = "reflect", derive(Reflect))]
pub enum GradientDirection {
    #[default]
    Horizontal,
    Vertical,
    /// Angle in degrees (0 = right, 90 = up)
    Angle(f32),
}

/// Types of gradients
#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "reflect", derive(Reflect))]
pub enum Gradient {
    /// Solid color (degenerate case)
    Solid(Color),

    /// Linear gradient between two or more colors
    Linear {
        stops: Vec<ColorStop>,
        direction: GradientDirection,
    },

    /// Radial gradient from center outward
    Radial {
        stops: Vec<ColorStop>,
        /// Center offset from shape center (0,0 = centered)
        center: (f32, f32),
    },

    /// Angular/conic gradient around a center point
    Angular {
        stops: Vec<ColorStop>,
        /// Starting angle in degrees
        start_angle: f32,
    },

    /// HSV hue wheel (special case for color pickers)
    HueWheel {
        /// Saturation (0.0 to 1.0)
        saturation: f32,
        /// Value/brightness (0.0 to 1.0)
        value: f32,
    },

    /// Saturation-Value rectangle/triangle for color picker
    /// Given a fixed hue, interpolates S and V
    SaturationValue {
        /// Hue angle in degrees (0-360)
        hue: f32,
    },
}

impl Default for Gradient {
    fn default() -> Self {
        Self::Solid(Color::WHITE)
    }
}

impl Gradient {
    /// Create a solid color "gradient"
    pub fn solid(color: Color) -> Self {
        Self::Solid(color)
    }

    /// Create a simple two-color linear gradient
    pub fn linear(start: Color, end: Color, direction: GradientDirection) -> Self {
        Self::Linear {
            stops: vec![
                ColorStop::new(0.0, start),
                ColorStop::new(1.0, end),
            ],
            direction,
        }
    }

    /// Create a horizontal linear gradient
    pub fn horizontal(start: Color, end: Color) -> Self {
        Self::linear(start, end, GradientDirection::Horizontal)
    }

    /// Create a vertical linear gradient
    pub fn vertical(start: Color, end: Color) -> Self {
        Self::linear(start, end, GradientDirection::Vertical)
    }

    /// Create a radial gradient
    pub fn radial(inner: Color, outer: Color) -> Self {
        Self::Radial {
            stops: vec![
                ColorStop::new(0.0, inner),
                ColorStop::new(1.0, outer),
            ],
            center: (0.0, 0.0),
        }
    }

    /// Create a hue wheel gradient for color pickers
    pub fn hue_wheel() -> Self {
        Self::HueWheel {
            saturation: 1.0,
            value: 1.0,
        }
    }

    /// Create a saturation-value picker for a given hue
    pub fn sv_picker(hue: f32) -> Self {
        Self::SaturationValue { hue }
    }

    /// Sample the gradient at a normalized position (0.0 to 1.0)
    /// For linear gradients, this is along the gradient axis
    /// For radial, this is distance from center
    /// For angular/hue wheel, this is angle as fraction of full rotation
    pub fn sample(&self, t: f32) -> Color {
        match self {
            Self::Solid(c) => *c,
            Self::Linear { stops, .. } | Self::Radial { stops, .. } | Self::Angular { stops, .. } => {
                sample_stops(stops, t)
            }
            Self::HueWheel { saturation, value } => {
                let (r, g, b) = hsv_to_rgb(t * 360.0, *saturation, *value);
                Color::rgb(r, g, b)
            }
            Self::SaturationValue { hue } => {
                // t represents saturation (0=white, 1=full hue)
                // For a full SV picker, we'd need 2D sampling
                // This 1D sample goes from white to full saturation at given hue
                let (r, g, b) = hsv_to_rgb(*hue, t, 1.0);
                Color::rgb(r, g, b)
            }
        }
    }

    /// Sample a 2D gradient (for SV picker)
    /// s: saturation (0-1), v: value (0-1)
    pub fn sample_2d(&self, s: f32, v: f32) -> Color {
        match self {
            Self::SaturationValue { hue } => {
                let (r, g, b) = hsv_to_rgb(*hue, s, v);
                Color::rgb(r, g, b)
            }
            // For other gradients, fall back to 1D sample using s
            _ => self.sample(s),
        }
    }

    /// Check if this is a solid color
    pub fn is_solid(&self) -> bool {
        matches!(self, Self::Solid(_))
    }

    /// Get solid color if this is a solid gradient
    pub fn as_solid(&self) -> Option<Color> {
        match self {
            Self::Solid(c) => Some(*c),
            _ => None,
        }
    }
}

/// Sample a gradient at position t using color stops
fn sample_stops(stops: &[ColorStop], t: f32) -> Color {
    if stops.is_empty() {
        return Color::WHITE;
    }
    if stops.len() == 1 {
        return stops[0].color;
    }

    let t = t.clamp(0.0, 1.0);

    // Find the two stops to interpolate between
    let mut prev = &stops[0];
    for stop in stops.iter().skip(1) {
        if stop.position >= t {
            // Interpolate between prev and stop
            let range = stop.position - prev.position;
            if range <= 0.0 {
                return stop.color;
            }
            let local_t = (t - prev.position) / range;
            return lerp_color(prev.color, stop.color, local_t);
        }
        prev = stop;
    }

    stops.last().unwrap().color
}

/// Linearly interpolate between two colors
fn lerp_color(a: Color, b: Color, t: f32) -> Color {
    let t = t as f64;
    Color::rgba(
        a.r() + (b.r() - a.r()) * t,
        a.g() + (b.g() - a.g()) * t,
        a.b() + (b.b() - a.b()) * t,
        a.a() + (b.a() - a.a()) * t,
    )
}

// =============================================================================
// HSV <-> RGB Conversion
// =============================================================================

/// Convert HSV to RGB
/// h: 0-360, s: 0-1, v: 0-1
/// Returns (r, g, b) each in 0-1 range
pub fn hsv_to_rgb(h: f32, s: f32, v: f32) -> (f64, f64, f64) {
    let s = s as f64;
    let v = v as f64;

    if s == 0.0 {
        return (v, v, v);
    }

    let h = (h % 360.0) as f64;
    let h = h / 60.0;
    let i = h.floor() as i32;
    let f = h - i as f64;
    let p = v * (1.0 - s);
    let q = v * (1.0 - s * f);
    let t = v * (1.0 - s * (1.0 - f));

    match i % 6 {
        0 => (v, t, p),
        1 => (q, v, p),
        2 => (p, v, t),
        3 => (p, q, v),
        4 => (t, p, v),
        _ => (v, p, q),
    }
}

/// Convert RGB to HSV
/// r, g, b: each in 0-1 range
/// Returns (h: 0-360, s: 0-1, v: 0-1)
pub fn rgb_to_hsv(r: f64, g: f64, b: f64) -> (f32, f32, f32) {
    let max = r.max(g).max(b);
    let min = r.min(g).min(b);
    let delta = max - min;

    let v = max as f32;

    if max == 0.0 {
        return (0.0, 0.0, v);
    }

    let s = (delta / max) as f32;

    if delta == 0.0 {
        return (0.0, s, v);
    }

    let h = if r == max {
        (g - b) / delta
    } else if g == max {
        2.0 + (b - r) / delta
    } else {
        4.0 + (r - g) / delta
    };

    let h = (h * 60.0) as f32;
    let h = if h < 0.0 { h + 360.0 } else { h };

    (h, s, v)
}

// =============================================================================
// Tests
// =============================================================================

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn solid_gradient() {
        let g = Gradient::solid(Color::RED);
        assert!(g.is_solid());
        assert_eq!(g.sample(0.5), Color::RED);
    }

    #[test]
    fn linear_gradient_sample() {
        let g = Gradient::horizontal(Color::BLACK, Color::WHITE);

        // At 0, should be black
        let start = g.sample(0.0);
        assert!(start.r() < 0.01);

        // At 1, should be white
        let end = g.sample(1.0);
        assert!(end.r() > 0.99);

        // At 0.5, should be gray
        let mid = g.sample(0.5);
        assert!((mid.r() - 0.5).abs() < 0.01);
    }

    #[test]
    fn hsv_red() {
        let (r, g, b) = hsv_to_rgb(0.0, 1.0, 1.0);
        assert!((r - 1.0).abs() < 0.01);
        assert!(g.abs() < 0.01);
        assert!(b.abs() < 0.01);
    }

    #[test]
    fn hsv_green() {
        let (r, g, b) = hsv_to_rgb(120.0, 1.0, 1.0);
        assert!(r.abs() < 0.01);
        assert!((g - 1.0).abs() < 0.01);
        assert!(b.abs() < 0.01);
    }

    #[test]
    fn hsv_blue() {
        let (r, g, b) = hsv_to_rgb(240.0, 1.0, 1.0);
        assert!(r.abs() < 0.01);
        assert!(g.abs() < 0.01);
        assert!((b - 1.0).abs() < 0.01);
    }

    #[test]
    fn hsv_roundtrip() {
        // Red
        let (h, s, v) = rgb_to_hsv(1.0, 0.0, 0.0);
        assert!((h - 0.0).abs() < 1.0 || (h - 360.0).abs() < 1.0);
        assert!((s - 1.0).abs() < 0.01);
        assert!((v - 1.0).abs() < 0.01);

        // Green
        let (h, s, v) = rgb_to_hsv(0.0, 1.0, 0.0);
        assert!((h - 120.0).abs() < 1.0);
        assert!((s - 1.0).abs() < 0.01);
        assert!((v - 1.0).abs() < 0.01);
    }

    #[test]
    fn hue_wheel_samples() {
        let g = Gradient::hue_wheel();

        // At 0 (red)
        let red = g.sample(0.0);
        assert!(red.r() > 0.99);

        // At 1/3 (green)
        let green = g.sample(1.0 / 3.0);
        assert!(green.g() > 0.99);

        // At 2/3 (blue)
        let blue = g.sample(2.0 / 3.0);
        assert!(blue.b() > 0.99);
    }
}
