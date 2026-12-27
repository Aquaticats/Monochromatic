//! What:
//!     Which graphs there are and in which order.
//! Why:
//!     A person arranges the page,
//!     and a disk that appears later has to find its place in it.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export class Arrangement { graphs: Graph[]; follow({ changes, known }: Args): void; changes(known: KnownLines): Changes }
//! ```

/// Finds what is different from the first start.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { changesIn } from './changes_in_graphs.ts';
/// ```
use crate::changes_in_graphs::changes_in;
/// Builds the page.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { graphsFrom } from './graphs_from_changes.ts';
/// ```
use crate::graphs_from_changes::graphs_from;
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
/// import { type Changes } from './what_was_changed.ts';
/// ```
use crate::what_was_changed::Changes;
/// What:
///     `HashMap` finds a value by its key and `HashSet` remembers which values it holds,
///     both in the same time however many there are.
/// Why:
///     A computer with many threads has hundreds of graphs.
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
///     One graph and its sizes.
///     `pub use` hands them on,
///     so whoever works with the arrangement finds them here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { FIRST_HEIGHT, FIRST_WIDTH, type Graph, WHOLE_PAGE } from './graph.ts';
/// ```
pub use crate::graph::{
    FIRST_HEIGHT,
    FIRST_WIDTH,
    Graph,
    WHOLE_PAGE,
};

/// What:
///     The graphs in their order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Arrangement { graphs: Graph[] = []; #nextId = 0; #kept: Changes; }
/// ```
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Arrangement {
    /// The graphs,
    /// first one first.
    pub graphs: Vec<Graph>,
    /// The number the next new graph gets.
    next_id: i32,
    /// What:
    ///     The changes the graphs were built from.
    /// Why:
    ///     They say more than the graphs do while a disk is not plugged in.
    kept: Changes,
}

/// The methods of the arrangement.
impl Arrangement {
    /// The graph with this number.
    pub fn graph(
        &self,
        id: i32,
    ) -> Option<&Graph> {
        for graph in &self.graphs {
            if graph.id == id {
                return Some(graph);
            }
        }
        return None;
    }

    /// A number no graph had before.
    pub fn new_id(&mut self) -> i32 {
        let id: i32 = self.next_id;
        self.next_id += 1;
        return id;
    }

    /// All graphs,
    /// also the ones inside of merged graphs.
    /// The ones that stand on the page themselves come first.
    fn all(&self) -> Vec<&Graph> {
        let mut all: Vec<&Graph> = self.graphs.iter().collect();
        // The list grows while it is read, which a `for` loop over it does not allow.
        let mut position: usize = 0;
        while let Some(graph) = all.get(position).copied() {
            all.extend(&graph.merged);
            position += 1;
        }
        return all;
    }

    /// Every name that is taken,
    /// also by a graph that waits for its lines.
    pub fn names(&self) -> HashSet<String> {
        let mut names: HashSet<String> = HashSet::new();
        for graph in self.all() {
            names.insert(graph.name.clone());
        }
        for (name, _changes) in &self.kept.graphs {
            if !is_merged(name) {
                names.insert(name.clone());
            }
        }
        return names;
    }

    /// What is different from the first start.
    pub fn changes(
        &self,
        known: &KnownLines,
    ) -> Changes {
        return changes_in(&self.graphs, &self.kept, known);
    }

    /// What:
    ///     Builds the graphs anew from these changes.
    ///     A graph with the same name as before keeps its number,
    ///     so it stays selected.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// follow({ changes, known }: Args): void
    /// ```
    pub fn follow(
        &mut self,
        changes: Changes,
        known: &KnownLines,
    ) {
        let mut ids: HashMap<String, i32> = HashMap::new();
        for graph in self.all() {
            // A merged graph has the number of the first graph in it. The one on the page comes first and wins.
            ids.entry(graph.name.clone()).or_insert(graph.id);
        }
        let mut graphs: Vec<Graph> = graphs_from(&changes, known);
        let mut used: HashSet<i32> = HashSet::new();
        let mut inside: Vec<&mut Graph> = Vec::new();
        for graph in &mut graphs {
            graph.id = match ids.get(&graph.name) {
                // Two graphs of the page with one number could not be told apart.
                Some(id) if used.insert(*id) => *id,
                _ => self.new_id(),
            };
            inside.extend(&mut graph.merged);
        }
        while let Some(graph) = inside.pop() {
            graph.id = match ids.get(&graph.name) {
                Some(id) => *id,
                None => self.new_id(),
            };
            inside.extend(&mut graph.merged);
        }
        self.graphs = graphs;
        self.kept = changes;
    }

    /// What:
    ///     Gives every line that was found since the last time its place.
    ///     Everything a person changed stays.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// learn(known: KnownLines): void
    /// ```
    pub fn learn(
        &mut self,
        known: &KnownLines,
    ) {
        self.follow(self.changes(known), known);
    }
}

/// The controls of this file,
/// compiled only for a test run.
#[cfg(test)]
#[path = "arrangement_tests.rs"]
mod tests;
