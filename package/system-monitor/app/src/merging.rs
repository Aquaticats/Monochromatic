//! What:
//!     Makes one graph of several,
//!     and takes graphs apart again.
//! Why:
//!     A person decides which lines are worth comparing on one scale.
//!     Merging only puts lines together:
//!     none is dropped,
//!     and nothing is added up unless the person asks for a total.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export const merge = ({ arrangement, ids, known }: Args): void => ...;
//! export const takeApart = ({ arrangement, ids }: Args): number[] => ...;
//! ```

/// The graphs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type Arrangement, FIRST_HEIGHT, FIRST_WIDTH, type Graph } from './arrangement.ts';
/// ```
use crate::arrangement::{
    Arrangement,
    FIRST_HEIGHT,
    FIRST_WIDTH,
    Graph,
};
/// The lines a graph draws.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { addUp, type Drawn, drawnLines } from './drawn_lines.ts';
/// ```
use crate::drawn_lines::{
    Drawn,
    add_up,
    drawn_lines,
};
/// All lines.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type KnownLines } from './known_lines.ts';
/// ```
use crate::known_lines::KnownLines;
/// How the names of copies and merged graphs are made.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { nextCopy, nextMerged, originalOf } from './names_of_graphs.ts';
/// ```
use crate::names_of_graphs::{
    next_copy,
    next_merged,
    original_of,
};
/// What:
///     `HashSet` holds each value once,
///     like a `Set`.
/// Why:
///     The name of a new graph is one that nothing has yet.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `new Set<string>()`.
/// ```
use std::collections::HashSet;

/// What:
///     Whether a merged graph starts with its lines on top of each other:
///     all of the graphs in it had them that way,
///     and no number changes by it.
/// Why:
///     Threads on top of each other count as shares of the whole processor,
///     so 60% of one of 32 threads would turn into 2%.
///     A person who wants that asks for it.
fn starts_stacked(
    graphs: &[Graph],
    known: &KnownLines,
) -> bool {
    let mut lines: Vec<Drawn> = Vec::new();
    for graph in graphs {
        if !graph.is_stacked {
            return false;
        }
        lines.extend(drawn_lines(graph, known));
    }
    for line in &lines {
        if line.first().shares_of_the_whole > 1 {
            return false;
        }
    }
    return add_up(&lines);
}

/// What:
///     Makes one graph of several.
///     It stands where the first of them stood,
///     and has its size and its span.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const merge = ({ arrangement, ids, known }: Args): void => ...;
/// ```
pub fn merge(
    arrangement: &mut Arrangement,
    ids: &[i32],
    known: &KnownLines,
) {
    let mut chosen: Vec<Graph> = Vec::new();
    let mut rest: Vec<Graph> = Vec::new();
    let mut place_of_the_first: usize = 0;
    for graph in &arrangement.graphs {
        if ids.contains(&graph.id) {
            if chosen.is_empty() {
                place_of_the_first = rest.len();
            }
            chosen.push(graph.clone());
        } else {
            rest.push(graph.clone());
        }
    }
    if chosen.len() < 2 {
        return;
    }
    let first: &Graph = &chosen[0];
    let merged: Graph = Graph {
        id: first.id,
        // `&mut` lends the set of names, which the new name is added to.
        name: next_merged(&mut arrangement.names()),
        lines: Vec::new(),
        is_total: false,
        is_stacked: starts_stacked(&chosen, known),
        width: first.width,
        height: first.height,
        is_hidden: false,
        span: first.span,
        merged: chosen,
    };
    // Its place is behind the graphs that stood before the first one.
    rest.insert(place_of_the_first, merged);
    arrangement.graphs = rest;
}

/// What:
///     How many graphs a graph falls into:
///     the ones it was made of,
///     or its single lines when it was never merged.
///     0 means that it cannot be taken apart.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const piecesIn = ({ graph, known }: Args): number => ...;
/// ```
pub fn pieces_in(
    graph: &Graph,
    known: &KnownLines,
) -> usize {
    // Of a disk that is not plugged in, nothing would come back onto the page.
    let mut count: usize = graph.merged.len();
    if graph.merged.is_empty() {
        for key in &graph.lines {
            if known.get(key).is_some() {
                count += 1;
            }
        }
    }
    return if count > 1 { count } else { 0 };
}

/// What:
///     Takes these graphs apart.
///     The pieces stand in the place of the old graph.
///     A merged graph gives back the graphs it was made of as they were.
///     Single lines are never larger than a new graph,
///     because eight graphs of the size of the page would bury everything else.
///     The lines of an original are called by their own names,
///     and those of a copy are copies of them.
///     The answer is the numbers of all pieces.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const takeApart = ({ arrangement, ids, known }: Args): number[] => ...;
/// ```
pub fn take_apart(
    arrangement: &mut Arrangement,
    ids: &[i32],
    known: &KnownLines,
) -> Vec<i32> {
    let mut numbers: Vec<i32> = Vec::new();
    let mut used: HashSet<String> = arrangement.names();
    // `take` leaves an empty list behind, so the old graphs can be moved into the new one.
    for graph in std::mem::take(&mut arrangement.graphs) {
        let is_single: bool = graph.merged.is_empty() && graph.lines.len() < 2;
        if !ids.contains(&graph.id) || is_single {
            arrangement.graphs.push(graph);
            continue;
        }
        let mut pieces: Vec<Graph> = Vec::new();
        if graph.merged.is_empty() {
            let is_an_original: bool = original_of(&graph.name, known) == graph.name;
            for key in &graph.lines {
                let mut name: String = key.clone();
                if !is_an_original {
                    name = next_copy(key, &mut used);
                }
                pieces.push(Graph {
                    name,
                    lines: vec![key.clone()],
                    is_total: false,
                    is_stacked: false,
                    width: graph.width.min(FIRST_WIDTH),
                    height: graph.height.min(FIRST_HEIGHT),
                    ..graph.clone()
                });
            }
        } else {
            pieces = graph.merged;
        }
        for piece in pieces {
            let id: i32 = arrangement.new_id();
            numbers.push(id);
            arrangement.graphs.push(Graph {
                id,
                is_hidden: false,
                ..piece
            });
        }
    }
    return numbers;
}

/// The controls of this file,
/// compiled only for a test run.
#[cfg(test)]
#[path = "merging_tests.rs"]
mod tests;
