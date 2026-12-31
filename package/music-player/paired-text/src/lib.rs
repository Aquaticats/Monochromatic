//! Fit two names around a separator without assuming that the visible edges coincide with glyph advances,
//! and break a headline into lines of about equal length.
//! The host measures and draws the same font.
//! Positions,
//! widths and tracking are physical pixels,
//! independent of DPI.

/// Gives this test binary an empty home before main.
#[cfg(test)]
use monochromatic_empty_home as _;

/// Find safe cut positions in both names for wrapping and middle shortening.
mod breaks;
/// Break a headline into lines of about equal length.
mod even_line_break;
/// Measure shaped lines,
/// their tracking limits and middle cuts.
mod fitting;
/// Place both columns around the slash with equal visible gaps.
mod layout;

/// Break a headline into lines of about equal length,
/// or hand it back unchanged,
/// using the widths the caller measures.
pub use even_line_break::{
    LineMeasure,
    break_evenly_or_leave_unchanged,
};
/// Fit a folder name and a title around the slash in the caller's available width.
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

/// Horizontal visible bounds relative to the text origin.
/// A negative left bearing is valid.
/// The right edge is exclusive.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct Ink {
    /// First painted pixel column right of the origin;
    /// negative when a glyph's left bearing hangs left.
    pub left: i32,
    /// First pixel column past the painted ink,
    /// exclusive so width needs no off-by-one adjustment.
    pub right: i32,
}

/// Turn the two visible edges into the width the layout compares and centers on.
impl Ink {
    /// Width of the occupied pixels,
    /// excluding either side bearing.
    pub fn width(self) -> i32 {
        return self.right.saturating_sub(self.left).max(0);
    }
}

/// Font operations for one layout pass.
/// All strings are single lines.
/// The caller may cache a layout until either name,
/// width or typeface changes.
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
    /// Unadjusted advance of each UTF-16 code unit in logical order.
    /// Attribute a cluster's width to its first unit,
    /// leaving continuations at zero.
    fn advances(
        &mut self,
        face: Face,
        text: &str,
    ) -> Result<Vec<f32>, Self::Error>;
}

/// The original names remain with the caller for accessibility and actions.
#[derive(Debug, Clone)]
pub struct Line {
    /// Visible content,
    /// possibly shortened in the middle of a name.
    pub text: String,
    /// Origin to draw at,
    /// relative to the available content area.
    pub x: i32,
    /// Extra spacing per character in the drawing engine's units.
    pub tracking: f32,
    /// Actual painted range,
    /// relative to the origin.
    pub ink: Ink,
}

/// Each nonempty column has at most two lines.
/// Center single lines on the slash baseline and place wrapped lines half a line above and below it.
#[derive(Debug, Default)]
pub struct Pair {
    /// Lines for the name before the slash,
    /// top to bottom.
    pub first: Vec<Line>,
    /// Slash between both visible columns;
    /// absent when an empty or invisible name would leave nothing beside it.
    pub separator: Option<Line>,
    /// Lines for the name after the slash,
    /// top to bottom.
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

/// Deterministic layout checks over fixed advances and asymmetric side bearings.
#[cfg(test)]
mod tests;
