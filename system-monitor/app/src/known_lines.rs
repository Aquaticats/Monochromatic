//! What:
//!     Every line that was ever read,
//!     found by its key.
//! Why:
//!     Arranging,
//!     naming and drawing graphs all start from the keys a graph holds.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export class KnownLines { #all: Line[] = []; #positions = new Map<string, number>(); ... }
//! ```

/// The description of a line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type Line } from '@monochromatic-dev/system-monitor';
/// ```
use monochromatic_system_monitor::Line;
/// What:
///     `HashMap` finds a value by its key,
///     like a `Map`.
/// Why:
///     Each graph asks for its lines every time the graphs change.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `new Map<string, number>()`.
/// ```
use std::collections::HashMap;

/// The lines in the order they were found.
#[derive(Clone, Debug, Default)]
pub struct KnownLines {
    /// The descriptions.
    all: Vec<Line>,
    /// The position of each key.
    positions: HashMap<String, usize>,
    /// How many lines each first graph has.
    by_first_graph: HashMap<String, usize>,
}

/// The methods of the lines.
impl KnownLines {
    /// Adds a line behind the others.
    pub fn add(
        &mut self,
        line: Line,
    ) {
        let position: usize = self.all.len();
        self.positions.insert(line.key.clone(), position);
        // `entry` finds the place of a key, new or not; `or_default` puts a 0 into a new one.
        *self
            .by_first_graph
            .entry(line.first_graph.key.clone())
            .or_default() += 1;
        self.all.push(line);
    }

    /// All lines.
    pub fn all(&self) -> &[Line] {
        return &self.all;
    }

    /// Where a line stands in the list,
    /// and in every list of readings.
    pub fn position(
        &self,
        key: &str,
    ) -> Option<usize> {
        return self.positions.get(key).copied();
    }

    /// The line with this key,
    /// or `None` when it was never read.
    pub fn get(
        &self,
        key: &str,
    ) -> Option<&Line> {
        return Some(&self.all[self.position(key)?]);
    }

    /// How many lines start in a graph.
    pub fn count_in(
        &self,
        first_graph: &str,
    ) -> usize {
        return self
            .by_first_graph
            .get(first_graph)
            .copied()
            .unwrap_or_default();
    }
}

/// The controls of this file,
/// compiled only for a test run.
#[cfg(test)]
#[path = "known_lines_tests.rs"]
mod tests;
