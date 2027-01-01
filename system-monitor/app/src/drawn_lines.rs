//! What:
//!     The lines a graph draws:
//!     each of its own lines,
//!     or one that adds several up when a person asked for a total.
//! Why:
//!     Merging only puts lines together and never adds anything up.
//!     Adding up is a choice of its own,
//!     for one graph or for a merged one,
//!     and every part of the program has to follow it in the same way.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export type Drawn = { lines: Line[]; isTotal: boolean };
//! export const drawnLines = ({ graph, known }: Args): Drawn[] => ...;
//! ```

/// One graph.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type Graph } from './arrangement.ts';
/// ```
use crate::arrangement::Graph;
/// All lines.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type KnownLines } from './known_lines.ts';
/// ```
use crate::known_lines::KnownLines;
/// The description of a line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type Line } from '@monochromatic-dev/system-monitor';
/// ```
use monochromatic_system_monitor::Line;
/// What:
///     `HashSet` holds each value once,
///     like a `Set`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `new Set<string>()`.
/// ```
use std::collections::HashSet;

/// What:
///     One line as it is drawn.
///     `<'a>` says that the descriptions belong to someone else,
///     who keeps them for at least as long.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Drawn = { lines: Line[]; isTotal: boolean };
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Drawn<'a> {
    /// The line,
    /// or all lines that are added up.
    /// There is always at least one.
    pub lines: Vec<&'a Line>,
    /// Whether they are added up.
    pub is_total: bool,
}

/// The methods of a drawn line.
impl<'a> Drawn<'a> {
    /// A line as it is.
    pub fn single(line: &'a Line) -> Self {
        return Self {
            lines: vec![line],
            is_total: false,
        };
    }

    /// The first of its lines,
    /// which says what all of them count.
    pub fn first(&self) -> &'a Line {
        return self.lines[0];
    }
}

/// What:
///     Whether a line that would be added up is there more than once,
///     alone or inside a total.
/// Why:
///     A person can merge a graph with its own copy.
///     A sum would count that line twice and show a number that never was.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const haveALineTwice = (lines: Drawn[]): boolean => ...;
/// ```
pub fn have_a_line_twice(lines: &[Drawn]) -> bool {
    let mut seen: HashSet<&str> = HashSet::new();
    for drawn in lines {
        for line in &drawn.lines {
            // `insert` answers `false` for a value that is there already.
            if line.adds_up_to.is_some() && !seen.insert(&line.key) {
                return true;
            }
        }
    }
    return false;
}

/// What:
///     Whether these lines may be added up and drawn on top of each other:
///     several of them add up to something with a name,
///     and none is there twice.
///     A line that adds up to nothing,
///     like the time the processor waits,
///     does not stand in the way and stays a line of its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const addUp = (lines: Drawn[]): boolean => ...;
/// ```
pub fn add_up(lines: &[Drawn]) -> bool {
    let mut shared_sum: Option<&str> = None;
    let mut parts: usize = 0;
    for line in lines {
        let Some(sum) = line.first().adds_up_to else {
            continue;
        };
        // `get_or_insert` answers what is there, and puts the first name in where nothing is.
        if *shared_sum.get_or_insert(sum) != sum {
            return false;
        }
        parts += 1;
    }
    return parts > 1 && !have_a_line_twice(lines);
}

/// What:
///     The lines of a graph before they are added up,
///     whether a person asked for that or not.
///     The graphs in a merged one still show their own totals.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const linesBeforeATotal = ({ graph, known }: Args): Drawn[] => ...;
/// ```
pub fn lines_before_a_total<'a>(
    graph: &Graph,
    known: &'a KnownLines,
) -> Vec<Drawn<'a>> {
    // A graph has either lines or merged graphs, so only one of the two loops finds something.
    let mut lines: Vec<Drawn> = Vec::new();
    for key in &graph.lines {
        if let Some(line) = known.get(key) {
            lines.push(Drawn::single(line));
        }
    }
    for part in &graph.merged {
        lines.extend(drawn_lines(part, known));
    }
    return lines;
}

/// What:
///     The lines a graph draws.
///     A settings file can ask for a total of temperatures,
///     and one of two lines can be missing;
///     then the lines stay what they are.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const drawnLines = ({ graph, known }: Args): Drawn[] => ...;
/// ```
pub fn drawn_lines<'a>(
    graph: &Graph,
    known: &'a KnownLines,
) -> Vec<Drawn<'a>> {
    let lines: Vec<Drawn> = lines_before_a_total(graph, known);
    if !graph.is_total || !add_up(&lines) {
        return lines;
    }
    let mut added: Vec<&Line> = Vec::new();
    for drawn in &lines {
        for line in &drawn.lines {
            if line.adds_up_to.is_some() {
                added.push(line);
            }
        }
    }
    return vec![Drawn {
        lines: added,
        is_total: true,
    }];
}

/// The controls of this file,
/// compiled only for a test run.
#[cfg(test)]
#[path = "drawn_lines_tests.rs"]
mod tests;
