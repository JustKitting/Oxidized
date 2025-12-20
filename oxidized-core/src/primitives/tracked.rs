//! Tracked - marker for undo history participation
//!
//! `Tracked` is a boolean primitive that marks state as participating in undo.
//! Composed into actions/state that should be recorded in history.

/// Marker for undo history participation.
///
/// Composed into actions that should be tracked:
/// ```ignore
/// pub struct BrushStroke {
///     pub buffer: ImageBuffer,
///     pub stroke: Stroke,
///     pub tracked: Tracked,  // if true, record in history
/// }
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct Tracked(pub bool);

impl Tracked {
    pub const TRUE: Self = Self(true);
    pub const FALSE: Self = Self(false);

    pub const fn new(value: bool) -> Self {
        Self(value)
    }

    pub const fn is_tracked(&self) -> bool {
        self.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tracked_bool() {
        let t = Tracked::TRUE;
        assert!(t.is_tracked());

        let f = Tracked::FALSE;
        assert!(!f.is_tracked());
    }
}
