//! What:
//!     Makes copies of graphs,
//!     and puts graphs away without letting copies pile up.
//! Why:
//!     A person can look at the same lines twice:
//!     the last minute beside the last hour,
//!     or each thread beside the total.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export const duplicate = ({ arrangement, ids }: Args): number[] => ...;
//! export const putAway = ({ arrangement, ids }: Args): void => ...;
//! ```

/// The graphs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type Arrangement, type Graph } from './arrangement.ts';
/// ```
use crate::arrangement::{
    Arrangement,
    Graph,
};
/// Hiding graphs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { hide } from './arranging.ts';
/// ```
use crate::arranging::hide;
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
///     Puts a copy of each of these graphs right behind it,
///     with everything a person had set.
///     The answer is the names of the copies.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const duplicate = ({ arrangement, ids }: Args): number[] => ...;
/// ```
pub fn duplicate(
    arrangement: &mut Arrangement,
    ids: &[i32],
) -> Vec<i32> {
    let mut names: Vec<i32> = Vec::new();
    // `take` leaves an empty list behind, so the graphs can be moved into the new one.
    for graph in std::mem::take(&mut arrangement.graphs) {
        let mut copy: Option<Graph> = None;
        if ids.contains(&graph.id) {
            let id: i32 = arrangement.new_id();
            names.push(id);
            // `..` takes everything that is not named from another value.
            copy = Some(Graph {
                id,
                ..graph.clone()
            });
        }
        arrangement.graphs.push(graph);
        // `extend` adds what is inside a `Some` and nothing for a `None`.
        arrangement.graphs.extend(copy);
    }
    return names;
}

/// What:
///     The keys of all lines of a graph,
///     each one once.
fn lines_in(graph: &Graph) -> HashSet<&String> {
    return graph.keys().into_iter().collect();
}

/// What:
///     Which of these graphs are not needed,
///     because another graph with exactly the same lines remains,
///     on the page or hidden.
///     When all graphs with the same lines are in the list,
///     the last of them is needed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const spare = ({ arrangement, ids }: Args): number[] => ...;
/// ```
pub fn spare(
    arrangement: &Arrangement,
    ids: &[i32],
) -> Vec<i32> {
    let mut gone: Vec<i32> = Vec::new();
    for graph in &arrangement.graphs {
        if !ids.contains(&graph.id) {
            continue;
        }
        let lines: HashSet<&String> = lines_in(graph);
        for other in &arrangement.graphs {
            if other.id != graph.id && !gone.contains(&other.id) && lines_in(other) == lines {
                gone.push(graph.id);
                break;
            }
        }
    }
    return gone;
}

/// What:
///     Takes these graphs off the page.
///     A graph whose lines another graph has too is gone,
///     and any other one is hidden.
/// Why:
///     Hidden copies would pile up,
///     and a line without any graph could not be brought back.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const putAway = ({ arrangement, ids }: Args): void => ...;
/// ```
pub fn put_away(
    arrangement: &mut Arrangement,
    ids: &[i32],
) {
    let gone: Vec<i32> = spare(arrangement, ids);
    let mut staying: Vec<Graph> = Vec::new();
    for graph in std::mem::take(&mut arrangement.graphs) {
        if !gone.contains(&graph.id) {
            staying.push(graph);
        }
    }
    arrangement.graphs = staying;
    hide(arrangement, ids, true);
}

/// The controls of this file,
/// compiled only for a test run.
#[cfg(test)]
#[path = "duplicating_tests.rs"]
mod tests;
