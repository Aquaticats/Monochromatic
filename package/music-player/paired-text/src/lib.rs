//! Fit two names around a separator without assuming that the visible edges
//! coincide with glyph advances. The host measures and draws the same font.
//! Positions, widths and tracking are physical pixels, independent of DPI.

mod breaks;
mod fitting;
mod layout;

pub use layout::layout;

/// Which host style to use for a shaped run.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Face {
    /// The name before the separator.
    First,
    /// A single slash in the separator style.
    Separator,
    /// The name after the separator.
    Second,
}

/// Horizontal visible bounds relative to the text origin. A negative left
/// bearing is valid. The right edge is exclusive.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct Ink {
    pub left: i32,
    pub right: i32,
}

impl Ink {
    /// Width of the occupied pixels, excluding either side bearing.
    pub fn width(self) -> i32 {
        return self.right.saturating_sub(self.left).max(0);
    }
}

/// Font operations for one layout pass. All strings are single lines.
/// The caller may cache a layout until either name, width or typeface changes.
pub trait Metrics {
    /// A shaping or host error must abort the plan instead of hiding a name.
    type Error;
    /// Shape with the supplied additional inter-letter spacing.
    fn ink(
        &mut self,
        face: Face,
        text: &str,
        tracking: f32,
    ) -> Result<Ink, Self::Error>;
    /// Unadjusted advance of each UTF-16 code unit in logical order. Attribute
    /// a cluster's width to its first unit, leaving continuations at zero.
    fn advances(
        &mut self,
        face: Face,
        text: &str,
    ) -> Result<Vec<f32>, Self::Error>;
}

/// The original names remain with the caller for accessibility and actions.
#[derive(Debug, Clone)]
pub struct Line {
    /// Visible content, possibly shortened in the middle of a name.
    pub text: String,
    /// Origin to draw at, relative to the available content area.
    pub x: i32,
    /// Extra spacing per character in the drawing engine's units.
    pub tracking: f32,
    /// Actual painted range, relative to the origin.
    pub ink: Ink,
}

/// Each nonempty column has at most two lines. Center single lines on the
/// slash baseline and place wrapped lines half a line above and below it.
#[derive(Debug, Default)]
pub struct Pair {
    pub first: Vec<Line>,
    pub separator: Option<Line>,
    pub second: Vec<Line>,
}

/// Input dimensions supplied by the surrounding layout.
#[derive(Clone, Copy)]
pub struct Space {
    /// Width between the outer control edges.
    pub width: i32,
    /// Distance from either edge of the slash to the nearest column ink.
    pub gap: i32,
    /// Actual text size after font and display scaling.
    pub em: f32,
}

#[cfg(test)]
mod tests;
