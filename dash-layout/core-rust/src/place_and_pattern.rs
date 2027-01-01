//! What:
//!     The points a line goes through,
//!     and what its dashes look like.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export type Place = { x: number; y: number };
//! export type Pattern = { ink: number; gap: number; dot?: number };
//! ```

/// What:
///     A point of a line.
///     `f64` is TypeScript's `number` and `f32` one of half its size.
/// Why:
///     `x` goes on growing while a graph runs for days,
///     and half a number would lose the parts of a dot.
///     `y` never leaves the graph.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Place = { x: number; y: number };
/// ```
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Place {
    /// Dots from the left,
    /// larger for each point than for the one before it.
    pub x: f64,
    /// Dots from the top.
    pub y: f32,
}

/// What:
///     One repetition of a dashed line,
///     in dots:
///     ink,
///     a gap,
///     and between two gaps a short mark when there is one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const dashDot: Pattern = { ink: 7, gap: 2.5, dot: 2 };
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pattern {
    /// The length of the ink,
    /// which gets a little longer or shorter to make repetitions fit.
    pub ink: f32,
    /// The length of a gap,
    /// which always stays the same.
    pub gap: f32,
    /// The length of the short mark,
    /// or `None` for a line that has none.
    pub dot: Option<f32>,
}

/// The methods of a pattern.
impl Pattern {
    /// What stands between the ink of one repetition and the ink of the next.
    pub(crate) fn between(&self) -> f64 {
        let gap: f64 = f64::from(self.gap);
        return match self.dot {
            Some(dot) => gap + f64::from(dot) + gap,
            None => gap,
        };
    }

    /// The length of one repetition.
    pub(crate) fn whole(&self) -> f64 {
        return f64::from(self.ink) + self.between();
    }

    /// What:
    ///     The shortest ink that still looks like this pattern.
    pub(crate) fn least_ink(&self) -> f64 {
        /// Shorter than this,
        /// a mark is only a smudge.
        const SHORTEST: f64 = 1.5;
        /// Ink shorter than this share of its usual length looks like another pattern.
        const SHARE: f64 = 0.6;
        return (f64::from(self.ink) * SHARE).max(SHORTEST);
    }
}
