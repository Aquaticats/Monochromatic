//! What:
//!     Builds the page from what a person changed and from the lines that were found.
//! Why:
//!     A graph is only named where it is different from the first start,
//!     so everything else comes from the readings,
//!     also a disk that is plugged in later.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export const graphsFrom = ({ changes, known }: Args): Graph[] => ...;
//! ```

/// One graph of the page and its first size.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { FIRST_HEIGHT, FIRST_WIDTH, type Graph } from './graph.ts';
/// ```
use crate::graph::{
    FIRST_HEIGHT,
    FIRST_WIDTH,
    Graph,
};
/// The graphs of the first start.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type Found, KnownGraphs, type UsualPlace } from './known_graphs.ts';
/// ```
use crate::known_graphs::{
    Found,
    KnownGraphs,
    UsualPlace,
};
/// All lines.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type KnownLines } from './known_lines.ts';
/// ```
use crate::known_lines::KnownLines;
/// Whether a name is that of a merged graph.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { isMerged } from './names_of_graphs.ts';
/// ```
use crate::names_of_graphs::is_merged;
/// What a person changed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type Changes, type GraphChanges } from './what_was_changed.ts';
/// ```
use crate::what_was_changed::{
    Changes,
    GraphChanges,
};
/// What a number counts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type Unit } from '@monochromatic-dev/system-monitor';
/// ```
use monochromatic_system_monitor::Unit;
/// What:
///     The answer of a comparison.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: the number that `sort` wants from its function.
/// ```
use std::cmp::Ordering;
/// What:
///     `HashMap` finds a value by its key and `HashSet` remembers which values it holds.
/// Why:
///     Every graph asks for its changes by its name.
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
///     The changes,
///     ready to be looked up by the name of a graph.
///     `'a` says that they are borrowed.
struct Wishes<'a> {
    /// What was changed about single graphs.
    graphs: HashMap<&'a str, &'a GraphChanges>,
    /// The graphs that were put away.
    hidden: HashSet<&'a str>,
    /// The graphs that were brought back.
    shown: HashSet<&'a str>,
}

/// The methods of the wishes.
impl<'a> Wishes<'a> {
    /// Makes the changes ready.
    fn of(changes: &'a Changes) -> Self {
        let mut graphs: HashMap<&str, &GraphChanges> = HashMap::new();
        for (name, wished) in &changes.graphs {
            graphs.insert(name, wished);
        }
        return Self {
            graphs,
            // `String::as_str` lends each text, and `collect` puts them into the set.
            hidden: changes.hidden.iter().map(String::as_str).collect(),
            shown: changes.shown.iter().map(String::as_str).collect(),
        };
    }

    /// Whether the lines of a graph have graphs of their own.
    fn is_split(
        &self,
        name: &str,
    ) -> bool {
        return match self.graphs.get(name) {
            Some(wished) => wished.is_split,
            None => false,
        };
    }

    /// What:
    ///     The graph with this name,
    ///     as at the first start and with every change.
    ///     `found` is `None` for a merged graph and for one whose lines were not found.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// graph({ name, found, merged }: Args): Graph
    /// ```
    fn graph(
        &self,
        name: &str,
        found: Option<Found>,
        merged: Vec<Graph>,
    ) -> Graph {
        let mut graph: Graph = Graph {
            id: 0,
            name: name.to_string(),
            lines: Vec::new(),
            merged,
            is_total: false,
            is_stacked: false,
            width: FIRST_WIDTH,
            height: FIRST_HEIGHT,
            is_hidden: false,
            span: None,
        };
        if let Some(known) = found {
            graph.lines = known.keys();
            graph.is_stacked = known.starts_stacked();
            graph.is_hidden = known.starts_hidden();
        }
        if let Some(wished) = self.graphs.get(name) {
            graph.is_total = wished.is_total.unwrap_or(graph.is_total);
            graph.is_stacked = wished.is_stacked.unwrap_or(graph.is_stacked);
            graph.width = wished.width.unwrap_or(graph.width);
            graph.height = wished.height.unwrap_or(graph.height);
            graph.span = wished.span;
        }
        graph.is_hidden =
            (graph.is_hidden && !self.shown.contains(name)) || self.hidden.contains(name);
        return graph;
    }
}

/// What:
///     Every graph that holds lines itself,
///     by its name:
///     the ones of the first start,
///     single lines in the place of a graph that was split,
///     and the copies.
///     A copy exists as soon as the changes name it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const singleGraphs = ({ changes, wishes, known }: Args): Map<string, Graph> => ...;
/// ```
fn single_graphs(
    changes: &Changes,
    wishes: &Wishes,
    known: &KnownGraphs,
) -> HashMap<String, Graph> {
    let mut names: Vec<&str> = Vec::new();
    for graph in &known.all {
        if wishes.is_split(graph.name) {
            for line in &graph.lines {
                names.push(&line.key);
            }
        } else {
            names.push(graph.name);
        }
    }
    let mut named: Vec<&String> = changes.order.iter().collect();
    for (name, wished) in &changes.graphs {
        named.push(name);
        named.extend(&wished.made_of);
    }
    for name in named {
        if let Some(found) = known.find(name)
            && found.copy > 1
        {
            names.push(name);
        }
    }
    let mut graphs: HashMap<String, Graph> = HashMap::new();
    for name in names {
        let mut found: Option<Found> = known.find(name);
        // The line of a split graph can have the name of the whole graph.
        if let Some(whole) = found.as_mut()
            && whole.line.is_none()
            && whole.copy == 1
            && wishes.is_split(name)
        {
            for (position, line) in whole.graph.lines.iter().enumerate() {
                if line.key == name {
                    whole.line = Some(position);
                }
            }
        }
        graphs.insert(name.to_string(), wishes.graph(name, found, Vec::new()));
    }
    return graphs;
}

/// What the first line of a graph counts,
/// or `None` for a graph without any.
fn unit_of(
    graph: &Graph,
    known: &KnownLines,
) -> Option<Unit> {
    // `first` is `None` for an empty list, and `?` ends the function with it.
    return Some(known.get(graph.keys().first()?)?.unit);
}

/// What:
///     The graphs a merged one is made of,
///     taken out of the ones that are still free.
///     A graph that counts something else than the first one stays free.
///     A graph whose lines were not found yet keeps its place without any.
/// Why:
///     The window never merges degrees with bytes,
///     but a person can write that into the file,
///     and one scale cannot show both.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const partsOf = ({ madeOf, free, wishes, graphs, known }: Args): Graph[] => ...;
/// ```
fn parts_of(
    made_of: &[String],
    free: &mut HashMap<String, Graph>,
    wishes: &Wishes,
    graphs: &KnownGraphs,
    known: &KnownLines,
) -> Vec<Graph> {
    let mut parts: Vec<Graph> = Vec::new();
    let mut unit: Option<Unit> = None;
    for name in made_of {
        let Some(part) = free.remove(name) else {
            if !is_merged(name) && graphs.find(name).is_none() {
                parts.push(wishes.graph(name, None, Vec::new()));
            }
            continue;
        };
        let unit_of_the_part: Option<Unit> = unit_of(&part, known);
        if unit.is_some() && unit_of_the_part.is_some() && unit != unit_of_the_part {
            free.insert(name.clone(), part);
            continue;
        }
        unit = unit.or(unit_of_the_part);
        parts.push(part);
    }
    return parts;
}

/// What:
///     Puts merged graphs in the place of the ones they are made of.
///     A merged graph can be part of another one,
///     so each one is built once everything in it is.
/// Why:
///     Going from the inside out needs no function that calls itself,
///     however often a person merged.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const mergeAll = ({ changes, free, wishes, graphs, known }: Args): void => ...;
/// ```
fn merge_all(
    changes: &Changes,
    free: &mut HashMap<String, Graph>,
    wishes: &Wishes,
    graphs: &KnownGraphs,
    known: &KnownLines,
) {
    // For each merged graph, how many merged graphs in it are not built yet, and which one it is part of.
    let mut missing: HashMap<&str, usize> = HashMap::new();
    let mut whole_of: HashMap<&str, &str> = HashMap::new();
    let mut ready: Vec<&str> = Vec::new();
    for (name, wished) in &changes.graphs {
        if !is_merged(name) {
            continue;
        }
        let mut count: usize = 0;
        for part in &wished.made_of {
            if is_merged(part) && wishes.graphs.contains_key(part.as_str()) {
                count += 1;
                whole_of.insert(part, name);
            }
        }
        missing.insert(name, count);
        if count == 0 {
            ready.push(name);
        }
    }
    // The list grows while it is read, which a `for` loop over it does not allow.
    let mut position: usize = 0;
    while let Some(name) = ready.get(position).copied() {
        position += 1;
        let made_of: &[String] = &wishes.graphs[name].made_of;
        let parts: Vec<Graph> = parts_of(made_of, free, wishes, graphs, known);
        if !parts.is_empty() {
            free.insert(name.to_string(), wishes.graph(name, None, parts));
        }
        if let Some(whole) = whole_of.get(name)
            && let Some(count) = missing.get_mut(whole)
        {
            *count -= 1;
            if *count == 0 {
                ready.push(whole);
            }
        }
    }
}

/// A graph with its usual place,
/// or `None` when none of its lines was found.
type PlacedGraph = (Option<UsualPlace>, Graph);

/// What:
///     Which of two graphs comes first.
///     `Ordering` is the answer of a comparison:
///     less,
///     equal or greater.
///     Graphs without any line are last,
///     because `false` comes before `true`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const comparePlaces = (one: PlacedGraph, other: PlacedGraph): number => ...;
/// ```
fn compare_places(
    one: &PlacedGraph,
    other: &PlacedGraph,
) -> Ordering {
    let key_of_one: (bool, &Option<UsualPlace>, &String) = (one.0.is_none(), &one.0, &one.1.name);
    return key_of_one.cmp(&(other.0.is_none(), &other.0, &other.1.name));
}

/// What:
///     All graphs of the page in their order,
///     without numbers for the running program:
///     first the ones the changes name,
///     then all others in their usual order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const graphsFrom = ({ changes, known }: Args): Graph[] => ...;
/// ```
pub fn graphs_from(
    changes: &Changes,
    known: &KnownLines,
) -> Vec<Graph> {
    let graphs: KnownGraphs = KnownGraphs::of(known);
    let wishes: Wishes = Wishes::of(changes);
    let mut free: HashMap<String, Graph> = single_graphs(changes, &wishes, &graphs);
    merge_all(changes, &mut free, &wishes, &graphs, known);
    let mut page: Vec<Graph> = Vec::new();
    for name in &changes.order {
        if let Some(graph) = free.remove(name) {
            page.push(graph);
        } else if !is_merged(name) && graphs.find(name).is_none() {
            // A disk that is not plugged in comes back to where it was.
            page.push(wishes.graph(name, None, Vec::new()));
        }
    }
    let mut others: Vec<PlacedGraph> = Vec::new();
    for graph in free.into_values() {
        others.push((graphs.usual_place(&graph), graph));
    }
    others.sort_by(compare_places);
    for (_place, graph) in others {
        page.push(graph);
    }
    return page;
}

/// The controls of this file,
/// compiled only for a test run.
#[cfg(test)]
#[path = "graphs_from_changes_tests.rs"]
mod tests;
