//! What:
//!     Gives a copy the name of its original when the original is gone.
//! Why:
//!     A person can remove either of two graphs with the same lines.
//!     The settings file only names copies,
//!     so a removed original would be back at the next start.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export const takeOverNames = ({ arrangement, known }: Args): void => ...;
//! ```

/// The graphs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type Arrangement } from './arrangement.ts';
/// ```
use crate::arrangement::Arrangement;
/// One graph of the page.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type Graph } from './graph.ts';
/// ```
use crate::graph::Graph;
/// The graphs of the first start.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { KnownGraphs } from './known_graphs.ts';
/// ```
use crate::known_graphs::KnownGraphs;
/// All lines.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type KnownLines } from './known_lines.ts';
/// ```
use crate::known_lines::KnownLines;
/// The name of the original of a copy.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { originalOf } from './names_of_graphs.ts';
/// ```
use crate::names_of_graphs::original_of;
/// What:
///     `HashMap` finds a value by its key and `HashSet` remembers which values it holds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `Map` and `Set`.
/// ```
use std::collections::{
    HashMap,
    HashSet,
};

/// What:
///     The names of all graphs,
///     also inside of merged ones,
///     without the graphs with these numbers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const namesWithout = ({ graphs, gone }: Args): Set<string> => ...;
/// ```
pub fn names_without(
    graphs: &[Graph],
    gone: &[i32],
) -> HashSet<String> {
    let mut open: Vec<&Graph> = Vec::new();
    for graph in graphs {
        if !gone.contains(&graph.id) {
            open.push(graph);
        }
    }
    let mut names: HashSet<String> = HashSet::new();
    while let Some(graph) = open.pop() {
        names.insert(graph.name.clone());
        open.extend(&graph.merged);
    }
    return names;
}

/// What:
///     The new name of each copy that has to stand in for an original,
///     when these are the names of all graphs.
///     A whole graph is replaced by a whole copy,
///     or else each of its lines by a copy of that line.
///     `None` is the answer when some line has no graph that could take its name.
/// Why:
///     A line without a graph would get one at the next start,
///     and the person who removed it would see it again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const newNames = ({ names, known }: Args): Map<string, string> | undefined => ...;
/// ```
pub fn new_names(
    names: &HashSet<String>,
    known: &KnownLines,
) -> Option<HashMap<String, String>> {
    // One copy of each original that has any. The smallest name wins, so the answer never depends on chance.
    let mut copies: HashMap<&str, &String> = HashMap::new();
    for name in names {
        let original: &str = original_of(name, known);
        if original != name {
            let copy: &mut &String = copies.entry(original).or_insert(name);
            *copy = (*copy).min(name);
        }
    }
    let mut new: HashMap<String, String> = HashMap::new();
    for graph in KnownGraphs::of(known).all {
        if names.contains(graph.name) {
            continue;
        }
        let mut gone: Vec<&str> = Vec::new();
        for line in &graph.lines {
            if !names.contains(&line.key) {
                gone.push(&line.key);
            }
        }
        if gone.len() == graph.lines.len() && copies.contains_key(graph.name) {
            gone = vec![graph.name];
        }
        for original in gone {
            // `?` ends the function with `None` when there is no copy.
            new.insert(copies.get(original)?.to_string(), original.to_string());
        }
    }
    return Some(new);
}

/// What:
///     Gives the names of originals that are gone to copies.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const takeOverNames = ({ arrangement, known }: Args): void => ...;
/// ```
pub fn take_over_names(
    arrangement: &mut Arrangement,
    known: &KnownLines,
) {
    let mut new: HashMap<String, String> =
        new_names(&names_without(&arrangement.graphs, &[]), known).unwrap_or_default();
    let mut open: Vec<&mut Graph> = arrangement.graphs.iter_mut().collect();
    while let Some(graph) = open.pop() {
        if let Some(name) = new.remove(&graph.name) {
            graph.name = name;
        }
        open.extend(&mut graph.merged);
    }
}

/// The controls of this file,
/// compiled only for a test run.
#[cfg(test)]
#[path = "taking_over_names_tests.rs"]
mod tests;
