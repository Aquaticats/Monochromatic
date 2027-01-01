//! What:
//!     The graphs of the first start,
//!     made from the lines that were found:
//!     which lines each one has and where it stands.
//! Why:
//!     The settings file only says what is different from them,
//!     so both reading and writing it begin here.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export class KnownGraphs { constructor(known: KnownLines); find(name: string): Found | undefined }
//! ```

/// One graph of the page.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type Graph } from './graph.ts';
/// ```
use crate::graph::Graph;
/// All lines.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type KnownLines } from './known_lines.ts';
/// ```
use crate::known_lines::KnownLines;
/// The name of a copy.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { originalAndNumber } from './names_of_graphs.ts';
/// ```
use crate::names_of_graphs::original_and_number;
/// The description of a line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type FirstPlace, type Line } from '@monochromatic-dev/system-monitor';
/// ```
use monochromatic_system_monitor::{
    FirstPlace,
    Line,
};
/// What:
///     `HashMap` finds a value by its key,
///     like a `Map`.
/// Why:
///     Every graph is looked up by its name,
///     and a computer with many threads has hundreds of them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `new Map<string, number>()`.
/// ```
use std::collections::HashMap;

/// What:
///     A graph of the first start.
///     `'a` says that names and lines are borrowed from the known lines and cannot outlive them.
#[derive(Debug)]
pub struct KnownGraph<'a> {
    /// Its name.
    pub name: &'a str,
    /// Its lines in the order they were found,
    /// at least one.
    pub lines: Vec<&'a Line>,
    /// How many graphs stand before it at the first start.
    rank: usize,
}

/// What:
///     What a name in the settings file stands for.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Found = { graph: KnownGraph; line?: number; copy: number };
/// ```
#[derive(Clone, Copy, Debug)]
pub struct Found<'k> {
    /// The graph of the first start.
    pub graph: &'k KnownGraph<'k>,
    /// The position of the only line it shows,
    /// or `None` for the whole graph.
    pub line: Option<usize>,
    /// 1 for the original,
    /// and a higher number for a copy.
    pub copy: u32,
}

/// The methods of what was found.
impl Found<'_> {
    /// The keys of its lines.
    pub fn keys(&self) -> Vec<String> {
        let mut keys: Vec<String> = Vec::new();
        for (position, line) in self.graph.lines.iter().enumerate() {
            if self.line.unwrap_or(position) == position {
                keys.push(line.key.clone());
            }
        }
        return keys;
    }

    /// Whether its lines start on top of each other.
    /// A single line has nothing to stand on.
    pub fn starts_stacked(&self) -> bool {
        return self.line.is_none() && self.graph.lines[0].first_graph.stacked;
    }

    /// Whether it starts hidden.
    pub fn starts_hidden(&self) -> bool {
        return self.line.is_none() && self.graph.lines[0].first_graph.starts_hidden;
    }
}

/// What:
///     Where a graph stands at the first start:
///     the rank of its graph,
///     0 for the whole graph or the number of its only line,
///     and the number of the copy.
///     Places are compared number by number,
///     so a copy stands behind its original.
/// Why:
///     No two graphs have the same place.
///     If they had,
///     nobody could tell that a person swapped them.
pub type UsualPlace = (usize, usize, u32);

/// The graphs of the first start.
#[derive(Debug, Default)]
pub struct KnownGraphs<'a> {
    /// The graphs in the order they were found.
    pub all: Vec<KnownGraph<'a>>,
    /// The position of each graph by its name.
    by_name: HashMap<&'a str, usize>,
    /// The position of the graph and of the line in it,
    /// by the key of the line.
    by_line: HashMap<&'a str, (usize, usize)>,
}

/// The methods of these graphs.
impl<'a> KnownGraphs<'a> {
    /// What:
    ///     Puts the lines into their first graphs.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// constructor(known: KnownLines)
    /// ```
    pub fn of(known: &'a KnownLines) -> Self {
        let mut graphs: Self = Self::default();
        for line in known.all() {
            let next: usize = graphs.all.len();
            // `entry` finds the place of a name, new or not. The `*` copies the number out of it.
            let position: usize = *graphs.by_name.entry(&line.first_graph.key).or_insert(next);
            if position == next {
                graphs.all.push(KnownGraph {
                    name: &line.first_graph.key,
                    lines: Vec::new(),
                    rank: 0,
                });
            }
            let lines: &mut Vec<&Line> = &mut graphs.all[position].lines;
            graphs.by_line.insert(&line.key, (position, lines.len()));
            lines.push(line);
        }
        let mut order: Vec<(&FirstPlace, usize)> = Vec::new();
        for (position, graph) in graphs.all.iter().enumerate() {
            order.push((&graph.lines[0].first_graph.place, position));
        }
        // Graphs with the same place keep the order in which they were found.
        order.sort();
        for (rank, (_place, position)) in order.into_iter().enumerate() {
            graphs.all[position].rank = rank;
        }
        return graphs;
    }

    /// A graph or a line with exactly this name.
    fn original(
        &self,
        name: &str,
    ) -> Option<(usize, Option<usize>)> {
        if let Some(position) = self.by_name.get(name) {
            return Some((*position, None));
        }
        let (position, line) = self.by_line.get(name)?;
        return Some((*position, Some(*line)));
    }

    /// What:
    ///     What a name stands for,
    ///     or `None` when no line of it was found yet.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// find(name: string): Found | undefined
    /// ```
    pub fn find(
        &self,
        name: &str,
    ) -> Option<Found<'_>> {
        let mut copy: u32 = 1;
        let mut original: Option<(usize, Option<usize>)> = self.original(name);
        if original.is_none() {
            let (name_of_the_original, number) = original_and_number(name)?;
            copy = number;
            original = self.original(name_of_the_original);
        }
        let (position, line) = original?;
        return Some(Found {
            graph: &self.all[position],
            line,
            copy,
        });
    }

    /// What:
    ///     Where a graph stands when nobody moved it.
    ///     A merged one stands where the first of its graphs would.
    ///     `None` is the answer for a graph without any line that was found.
    /// Why:
    ///     A graph on the page can wait for lines that were found just now.
    ///     It was put where it stands without them,
    ///     so they say nothing about whether a person moved it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// usualPlace(graph: Graph): UsualPlace | undefined
    /// ```
    pub fn usual_place(
        &self,
        graph: &Graph,
    ) -> Option<UsualPlace> {
        let mut first: Option<UsualPlace> = None;
        for leaf in graph.leaves() {
            if leaf.lines.is_empty() {
                continue;
            }
            let Some(found) = self.find(&leaf.name) else {
                continue;
            };
            let number_of_the_line: usize = match found.line {
                Some(position) => position + 1,
                None => 0,
            };
            let place: UsualPlace = (found.graph.rank, number_of_the_line, found.copy);
            first = Some(first.unwrap_or(place).min(place));
        }
        return first;
    }
}

/// The controls of this file,
/// compiled only for a test run.
#[cfg(test)]
#[path = "known_graphs_tests.rs"]
mod tests;
