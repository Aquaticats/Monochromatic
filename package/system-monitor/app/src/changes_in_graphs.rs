//! What:
//!     Finds what is different between the page and the first start.
//! Why:
//!     Only that is kept,
//!     and undoing a change by hand is the same as never having made it.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export const changesIn = ({ graphs, before, known }: Args): Changes => ...;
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
/// What:
///     `HashMap` finds a value by its key and `HashSet` remembers which values it holds.
/// Why:
///     Every graph asks for what was written about it before.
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
///     A value worth keeping,
///     or `None` when it is the one of the first start.
///     Someone who wrote that one into the file on purpose keeps it there.
///     `T: Copy + PartialEq` stands for any type whose values can be copied and compared.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const worthKeeping = <T>({ value, atFirst, before }: Args<T>): T | undefined => ...;
/// ```
fn worth_keeping<T: Copy + PartialEq>(
    value: T,
    at_first: T,
    before: Option<T>,
) -> Option<T> {
    if value == at_first && before != Some(value) {
        return None;
    }
    return Some(value);
}

/// What:
///     What is different about one graph.
///     `before` is what was written about it until now.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const changesOf = ({ graph, found, before }: Args): GraphChanges => ...;
/// ```
fn changes_of(
    graph: &Graph,
    found: Option<Found>,
    before: &GraphChanges,
) -> GraphChanges {
    let starts_stacked: bool = match found {
        Some(known) => known.starts_stacked(),
        None => false,
    };
    let mut made_of: Vec<String> = Vec::new();
    for part in &graph.merged {
        made_of.push(part.name.clone());
    }
    return GraphChanges {
        made_of,
        is_split: false,
        width: worth_keeping(graph.width, FIRST_WIDTH, before.width),
        height: worth_keeping(graph.height, FIRST_HEIGHT, before.height),
        is_stacked: worth_keeping(graph.is_stacked, starts_stacked, before.is_stacked),
        is_total: worth_keeping(graph.is_total, false, before.is_total),
        span: graph.span,
    };
}

/// What:
///     The names that have to be in `order`,
///     as few as possible:
///     from some graph on,
///     all are in their usual order.
///     A list that a person wrote stays whole while the page follows it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const orderOf = ({ graphs, before, known }: Args): string[] => ...;
/// ```
fn order_of(
    graphs: &[Graph],
    before: &[String],
    known: &KnownGraphs,
) -> Vec<String> {
    let wished: HashSet<&String> = before.iter().collect();
    let mut count: usize = graphs.len();
    let mut next: Option<UsualPlace> = None;
    // From the last graph to the first.
    for (position, graph) in graphs.iter().enumerate().rev() {
        match known.usual_place(graph) {
            Some(place) => {
                if let Some(following) = next
                    && following < place
                {
                    break;
                }
                next = Some(place);
            }
            // Nothing says where a graph without lines belongs, except a person.
            None if wished.contains(&graph.name) => break,
            None => {}
        }
        count = position;
    }
    let mut names: Vec<String> = Vec::new();
    for graph in graphs {
        names.push(graph.name.clone());
    }
    let there: HashSet<&String> = names.iter().collect();
    let mut followed: usize = 0;
    for name in before {
        if !there.contains(name) {
            continue;
        }
        if names.get(followed) != Some(name) {
            followed = 0;
            break;
        }
        followed += 1;
    }
    names.truncate(count.max(followed));
    return names;
}

/// What:
///     Names of a list that were there before stay in their order,
///     and new ones follow.
fn in_the_same_order(
    before: &[String],
    mut now: HashSet<String>,
    found_in_order: Vec<String>,
) -> Vec<String> {
    let mut names: Vec<String> = Vec::new();
    for name in before.iter().chain(&found_in_order) {
        // `remove` says whether it was there, so no name comes twice.
        if now.remove(name) {
            names.push(name.clone());
        }
    }
    return names;
}

/// What the page has.
#[derive(Default)]
struct Seen {
    /// The names of all graphs with lines,
    /// also inside of merged ones.
    names: HashSet<String>,
    /// The keys of all lines.
    lines: HashSet<String>,
}

/// The methods of what was seen.
impl Seen {
    /// What:
    ///     Whether something that was written about a graph waits for it:
    ///     no line of the graph is on the page,
    ///     like that of a disk that is not plugged in.
    /// Why:
    ///     A person must not lose their settings by starting the program without the disk.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// isWaitedFor({ name, known }: Args): boolean
    /// ```
    fn is_waited_for(
        &self,
        name: &str,
        known: &KnownGraphs,
    ) -> bool {
        if self.names.contains(name) || is_merged(name) {
            return false;
        }
        let Some(found) = known.find(name) else {
            return true;
        };
        // What was written about a single line waits for the day its graph is split.
        if found.line.is_some() && found.copy == 1 {
            return true;
        }
        for key in found.keys() {
            if self.lines.contains(&key) {
                return false;
            }
        }
        return true;
    }
}

/// What:
///     Everything that is different from the first start.
///     `before` is what was kept until now.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const changesIn = ({ graphs, before, known }: Args): Changes => ...;
/// ```
pub fn changes_in(
    graphs: &[Graph],
    before: &Changes,
    known: &KnownLines,
) -> Changes {
    let at_first: KnownGraphs = KnownGraphs::of(known);
    let nothing: GraphChanges = GraphChanges::default();
    let mut written: HashMap<&str, &GraphChanges> = HashMap::new();
    for (name, changes) in &before.graphs {
        written.insert(name, changes);
    }
    let mut seen: Seen = Seen::default();
    let mut now: HashMap<String, GraphChanges> = HashMap::new();
    let mut names: Vec<String> = Vec::new();
    let (mut hidden, mut shown): (Vec<String>, Vec<String>) = (Vec::new(), Vec::new());
    let mut split: Vec<&str> = Vec::new();
    // Graphs that still have to be looked at, the next one last. The parts of a merged graph come right after it.
    let mut open: Vec<&Graph> = graphs.iter().rev().collect();
    while let Some(graph) = open.pop() {
        open.extend(graph.merged.iter().rev());
        if graph.lines.is_empty() && graph.merged.is_empty() {
            continue;
        }
        let name: &String = &graph.name;
        seen.names.insert(name.clone());
        seen.lines.extend(graph.lines.iter().cloned());
        let found: Option<Found> = at_first.find(name);
        let old: &GraphChanges = written.get(name.as_str()).copied().unwrap_or(&nothing);
        let changes: GraphChanges = changes_of(graph, found, old);
        let (is_a_copy, starts_hidden): (bool, bool) = match found {
            Some(known_graph) => (known_graph.copy > 1, known_graph.starts_hidden()),
            None => (false, false),
        };
        // Without being named, a copy would not exist.
        if changes != nothing || is_a_copy {
            now.insert(name.clone(), changes);
            names.push(name.clone());
        }
        if graph.is_hidden && !starts_hidden {
            hidden.push(name.clone());
        }
        if !graph.is_hidden && starts_hidden {
            shown.push(name.clone());
        }
        if let Some(piece) = found
            && piece.line.is_some()
            && piece.copy == 1
        {
            split.push(piece.graph.name);
        }
    }
    for name in split {
        if !seen.names.contains(name) && !now.contains_key(name) {
            now.insert(
                name.to_string(),
                GraphChanges {
                    is_split: true,
                    ..GraphChanges::default()
                },
            );
            names.push(name.to_string());
        }
    }
    for (name, changes) in &before.graphs {
        if !now.contains_key(name) && seen.is_waited_for(name, &at_first) {
            now.insert(name.clone(), changes.clone());
        }
    }
    let mut changes: Changes = Changes {
        order: order_of(graphs, &before.order, &at_first),
        ..Changes::default()
    };
    for (list, found_now, old) in [
        (&mut changes.hidden, hidden, &before.hidden),
        (&mut changes.shown, shown, &before.shown),
    ] {
        let mut all: HashSet<String> = found_now.iter().cloned().collect();
        for name in old {
            if seen.is_waited_for(name, &at_first) {
                all.insert(name.clone());
            }
        }
        *list = in_the_same_order(old, all, found_now);
    }
    let mut names_before: Vec<String> = Vec::new();
    for (name, _changes) in &before.graphs {
        names_before.push(name.clone());
    }
    let all_names: HashSet<String> = now.keys().cloned().collect();
    for name in in_the_same_order(&names_before, all_names, names) {
        if let Some(found) = now.remove(&name) {
            changes.graphs.push((name, found));
        }
    }
    return changes;
}

/// The controls of this file,
/// compiled only for a test run.
#[cfg(test)]
#[path = "changes_in_graphs_tests.rs"]
mod tests;
