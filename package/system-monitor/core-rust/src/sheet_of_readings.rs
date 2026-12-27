//! What:
//!     The numbers of one moment beside the lines they belong to.
//! Why:
//!     Readers write into one sheet,
//!     so a program asks one place for the newest value of everything
//!     and learns about a new disk or sensor from the same place.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export class Sheet {
//!   lines: Line[] = [];
//!   values: (number | undefined)[] = [];
//!   put({ line, value, top }: { line: Line; value: number; top?: number }): void;
//! }
//! ```

/// The description of a line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type Line } from './a_line.ts';
/// ```
use crate::a_line::Line;
/// What:
///     `HashMap` finds a value by its key in the same time however many it holds,
///     like a `Map`.
/// Why:
///     Each value written looks for its line by name.
///     The standard library's sorted sibling `BTreeMap` would keep an order nobody reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `new Map<string, number>()`.
/// ```
use std::collections::HashMap;

/// What:
///     The newest value of one line and the number its scale ends at.
/// Why:
///     Some scales have a natural end,
///     like the size of the memory,
///     which can change while the computer runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Reading = { value: number; top?: number };
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Reading {
    /// The number itself.
    /// `f64` is what TypeScript calls `number`.
    pub value: f64,
    /// The largest value there can be,
    /// or `None` when nothing limits it.
    pub top: Option<f64>,
}

/// A number that nothing limits.
pub fn without_an_end(value: f64) -> Reading {
    return Reading {
        value,
        top: None,
    };
}

/// What:
///     Every line seen so far,
///     and for each the reading of this moment or `None`.
///     `Vec<T>` is a growable list,
///     like `T[]`.
///     `Default` lets `Sheet::default()` make an empty one.
/// Why:
///     A line keeps its position for as long as the program runs,
///     so a history can be kept beside it by position.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Sheet { #positions = new Map<string, number>(); lines: Line[] = []; readings: (Reading | undefined)[] = []; }
/// ```
#[derive(Debug, Default)]
pub struct Sheet {
    /// Where each key stands in the two lists.
    /// `usize` is the whole number type of list positions.
    positions: HashMap<String, usize>,
    /// Every line,
    /// in the order it was first seen.
    lines: Vec<Line>,
    /// The readings of this moment,
    /// at the same positions.
    readings: Vec<Option<Reading>>,
}

/// The methods of a sheet.
impl Sheet {
    /// What:
    ///     Forgets the readings and keeps the lines.
    ///     `&mut self` is a method that may change the object it is called on.
    /// Why:
    ///     A disk that was taken away has to leave a gap,
    ///     not repeat its last value.
    pub fn start_a_new_moment(&mut self) {
        // `fill` writes the same value at every position, like `Array.fill`.
        self.readings.fill(None);
    }

    /// What:
    ///     Writes one reading,
    ///     and adds its line when it is new.
    ///     A number that is not finite is left out.
    /// Why:
    ///     A division by zero in a driver's file must not end up in a picture.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// put(line: Line, reading: Reading): void
    /// ```
    pub fn put(
        &mut self,
        line: Line,
        reading: Reading,
    ) {
        if !reading.value.is_finite() {
            return;
        }
        // `get` answers `Option<&usize>`; `copied` turns the borrowed number into a number.
        // `Some(position)` in `if let` runs the block only when there is one.
        if let Some(position) = self.positions.get(&line.key).copied() {
            self.readings[position] = Some(reading);
            return;
        }
        // `clone` copies the text, because the map and the line each own theirs.
        self.positions.insert(line.key.clone(), self.lines.len());
        self.lines.push(line);
        self.readings.push(Some(reading));
    }

    /// What:
    ///     Writes a reading when there is one,
    ///     and only adds the line when there is none yet.
    /// Why:
    ///     A speed needs two looks.
    ///     Its graph can take its place at the first one,
    ///     so nothing moves when the number arrives.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// putWhenKnown({ line, reading }: { line: Line; reading?: Reading }): void
    /// ```
    pub fn put_when_known(
        &mut self,
        line: Line,
        reading: Option<Reading>,
    ) {
        if let Some(known) = reading {
            self.put(line, known);
            return;
        }
        if self.knows(&line.key) {
            return;
        }
        self.positions.insert(line.key.clone(), self.lines.len());
        self.lines.push(line);
        self.readings.push(None);
    }

    /// Whether a line with this key was ever written.
    pub fn knows(
        &self,
        key: &str,
    ) -> bool {
        return self.positions.contains_key(key);
    }

    /// Every line seen so far.
    /// `&[Line]` lends the list for reading.
    pub fn lines(&self) -> &[Line] {
        return &self.lines;
    }

    /// The readings of this moment,
    /// at the positions of their lines.
    pub fn readings(&self) -> &[Option<Reading>] {
        return &self.readings;
    }
}

/// The controls of this file,
/// compiled only for a test run.
#[cfg(test)]
#[path = "sheet_of_readings_tests.rs"]
mod tests;
