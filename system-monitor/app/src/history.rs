//! What:
//!     The last readings of every line,
//!     one for each second.
//! Why:
//!     A graph shows the past,
//!     and the kernel only tells the present.
//!     Nothing is kept when the program ends.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export class History {
//!   push(values: (number | undefined)[]): void;
//!   at(line: number, moment: number): number | undefined;
//! }
//! ```

/// What:
///     `VecDeque` is a list that is cheap to add to at its end and to take from at its start.
/// Why:
///     Each second adds one reading and lets the oldest go;
///     a plain `Vec` would move all others each time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // An array with `push` and `shift`.
/// ```
use std::collections::VecDeque;

/// What:
///     The readings of each line and the number of the newest moment.
///     A missing reading is `NaN`,
///     the number that means "not a number".
///     `f32` is a number of half the size of TypeScript's,
///     exact to about seven digits.
/// Why:
///     Moments are counted from the start of the program,
///     so the same moment keeps its number while the window moves over it.
///     Seven digits are more than a graph can show,
///     and a day of 250 lines then needs 86 MB in place of 173.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class History { #limit: number; #moments = 0; #lines: Float32Array[] = []; }
/// ```
#[derive(Clone, Debug)]
pub struct History {
    /// How many moments are kept.
    limit: usize,
    /// How many moments there were since the start.
    /// `u64` cannot run out:
    /// one a second lasts longer than the sun.
    moments: u64,
    /// The readings,
    /// oldest first.
    /// All lists end at the newest moment,
    /// and a line found later has a shorter one.
    lines: Vec<VecDeque<f32>>,
}

/// The methods of the history.
impl History {
    /// An empty history that keeps `limit` moments.
    /// `Self` is the type this block belongs to.
    pub fn new(limit: usize) -> Self {
        return Self {
            limit,
            moments: 0,
            lines: Vec::new(),
        };
    }

    /// How many moments there were since the start,
    /// which is one more than the number of the newest.
    pub fn moments(&self) -> u64 {
        return self.moments;
    }

    /// What:
    ///     Changes how many moments are kept.
    ///     Fewer lets the oldest go at once.
    /// Why:
    ///     A person can ask for a longer span while the program runs.
    pub fn keep(
        &mut self,
        limit: usize,
    ) {
        self.limit = limit;
        for readings in &mut self.lines {
            // `saturating_sub` stops at zero, where a plain minus would stop the program.
            readings.drain(..readings.len().saturating_sub(limit));
        }
    }

    /// What:
    ///     Adds the readings of one moment,
    ///     each at the position of its line.
    ///     Positions past the known ones are new lines.
    ///     `impl IntoIterator<Item = Option<f64>>` takes anything that yields numbers or `undefined`.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// push(values: Iterable<number | undefined>): void
    /// ```
    pub fn push(
        &mut self,
        values: impl IntoIterator<Item = Option<f64>>,
    ) {
        self.moments += 1;
        let mut written: usize = 0;
        for value in values {
            if written == self.lines.len() {
                self.lines.push(VecDeque::new());
            }
            // `as f32` rounds to the nearest smaller number.
            let reading: f32 = value.unwrap_or(f64::NAN) as f32;
            Self::add(&mut self.lines[written], reading, self.limit);
            written += 1;
        }
        for readings in &mut self.lines[written..] {
            Self::add(readings, f32::NAN, self.limit);
        }
    }

    /// What:
    ///     Writes the readings of the newest moment once more,
    ///     in place of those it has.
    ///     Without any moment it is the first one.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// replaceTheNewest(values: Iterable<number | undefined>): void
    /// ```
    pub fn replace_the_newest(
        &mut self,
        values: impl IntoIterator<Item = Option<f64>>,
    ) {
        for readings in &mut self.lines {
            readings.pop_back();
        }
        self.moments = self.moments.saturating_sub(1);
        self.push(values);
    }

    /// Adds one reading and lets the oldest go when there are too many.
    fn add(
        readings: &mut VecDeque<f32>,
        reading: f32,
        limit: usize,
    ) {
        if readings.len() >= limit {
            readings.pop_front();
        }
        readings.push_back(reading);
    }

    /// What:
    ///     Adds moments without any reading,
    ///     at most as many as are kept.
    /// Why:
    ///     While the computer sleeps nobody reads,
    ///     and the graph has to show that time as a gap.
    pub fn skip(
        &mut self,
        moments: u64,
    ) {
        // `usize` and `u64` are the same size on the computers this runs on.
        for _ in 0..moments.min(self.limit as u64) {
            self.push(std::iter::empty());
        }
    }

    /// What:
    ///     The reading of a line at a moment,
    ///     or `NaN` when there is none.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// at(line: number, moment: number): number // NaN when missing
    /// ```
    pub fn at(
        &self,
        line: usize,
        moment: u64,
    ) -> f32 {
        let Some(readings) = self.lines.get(line) else {
            return f32::NAN;
        };
        // How far the moment lies before the end; `checked_sub` answers `None` for one that is still to come.
        let Some(back) = self.moments.checked_sub(moment) else {
            return f32::NAN;
        };
        let Some(position) = readings.len().checked_sub(back as usize) else {
            return f32::NAN;
        };
        // `copied` turns the borrowed number into a number; the newest moment plus one is past the end.
        return readings.get(position).copied().unwrap_or(f32::NAN);
    }
}

/// The controls of this file,
/// compiled only for a test run.
#[cfg(test)]
#[path = "history_tests.rs"]
mod tests;
