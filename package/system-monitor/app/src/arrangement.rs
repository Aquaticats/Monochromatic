//! What:
//!     Which graphs there are,
//!     in which order,
//!     how large,
//!     and which lines each one draws.
//! Why:
//!     A person arranges the page,
//!     and a disk that appears later has to find its place in it.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export type Graph = { id: number; lines: string[]; isStacked: boolean; ... };
//! export class Arrangement { graphs: Graph[]; learn(known: KnownLines): boolean }
//! ```

/// All lines.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type KnownLines } from './known_lines.ts';
/// ```
use crate::known_lines::KnownLines;
/// The description of a line,
/// and what a number counts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type FirstPlace, type Line, type Unit } from '@monochromatic-dev/system-monitor';
/// ```
use monochromatic_system_monitor::{
    FirstPlace,
    Line,
    Unit,
};
/// What:
///     `HashMap` finds a value by its key and `HashSet` remembers which values it holds,
///     both in the same time however many there are.
/// Why:
///     A computer with many threads has hundreds of lines.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `Map` and `Set`.
/// ```
use std::collections::{
    HashMap,
    HashSet,
};

/// How wide a graph is at first,
/// in twelfths of the page.
pub const FIRST_WIDTH: u8 = 2;

/// How high a graph is at first,
/// in twelfths of the page.
pub const FIRST_HEIGHT: u8 = 1;

/// The widest and highest a graph can be:
/// the whole page.
pub const WHOLE_PAGE: u8 = 12;

/// What:
///     One graph of the page.
///     `u8` is a whole number up to 255.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Graph = {
///   id: number; lines: string[]; merged: Graph[]; isTotal: boolean; isStacked: boolean;
///   width: number; height: number; isHidden: boolean; span?: number;
/// };
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Graph {
    /// The name of the graph while the program runs.
    /// Its position is no name,
    /// because a person moves graphs around.
    pub id: i32,
    /// The keys of its lines,
    /// or none when it is a merged graph.
    /// A key can name a disk that is not plugged in now.
    pub lines: Vec<String>,
    /// What:
    ///     The graphs it was made of,
    ///     or none when it was never merged.
    /// Why:
    ///     Un-merging gives back the graphs a person merged,
    ///     with everything they had set for each.
    pub merged: Vec<Graph>,
    /// Whether one line with their sum stands for its lines.
    pub is_total: bool,
    /// Whether its lines are drawn on top of each other.
    pub is_stacked: bool,
    /// The width in twelfths of the page.
    pub width: u8,
    /// The least height in twelfths of the page.
    /// A higher neighbour in the same row stretches it.
    pub height: u8,
    /// Whether a person put it away.
    pub is_hidden: bool,
    /// How many seconds it shows,
    /// or `None` for as many as all others.
    pub span: Option<u32>,
}

/// The methods of a graph.
impl Graph {
    /// What:
    ///     The graphs inside of it that hold lines themselves,
    ///     which is only itself when it was never merged.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// leaves(): Graph[]
    /// ```
    pub fn leaves(&self) -> Vec<&Self> {
        if self.merged.is_empty() {
            return vec![self];
        }
        return self.merged.iter().flat_map(Self::leaves).collect();
    }

    /// What:
    ///     Adds a line to each of those graphs that holds all of these other lines.
    ///     The answer says whether there was one.
    fn take_in(
        &mut self,
        key: &String,
        companions: &[&String],
    ) -> bool {
        if self.merged.is_empty() {
            for companion in companions {
                if !self.lines.contains(companion) {
                    return false;
                }
            }
            self.lines.push(key.clone());
            return true;
        }
        let mut is_taken: bool = false;
        for part in &mut self.merged {
            is_taken |= part.take_in(key, companions);
        }
        return is_taken;
    }

    /// The keys of all its lines,
    /// also of the graphs it was made of.
    pub fn keys(&self) -> Vec<&String> {
        let mut keys: Vec<&String> = Vec::new();
        for leaf in self.leaves() {
            keys.extend(&leaf.lines);
        }
        return keys;
    }

    /// Takes out every line that counts something else,
    /// and the merged graphs that have none left.
    /// A line that was not found yet stays.
    fn keep_lines_in(
        &mut self,
        unit: Unit,
        known: &KnownLines,
    ) {
        for key in std::mem::take(&mut self.lines) {
            let is_kept: bool = match known.get(&key) {
                Some(line) => line.unit == unit,
                None => true,
            };
            if is_kept {
                self.lines.push(key);
            }
        }
        for mut part in std::mem::take(&mut self.merged) {
            part.keep_lines_in(unit, known);
            if !part.keys().is_empty() {
                self.merged.push(part);
            }
        }
    }
}

/// What:
///     The graphs in their order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Arrangement { graphs: Graph[] = []; #nextId = 0; }
/// ```
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Arrangement {
    /// The graphs,
    /// first one first.
    pub graphs: Vec<Graph>,
    /// The name the next new graph gets.
    next_id: i32,
}

/// The methods of the arrangement.
impl Arrangement {
    /// The graph with this name.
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

    /// A name no graph had before.
    pub fn new_id(&mut self) -> i32 {
        let id: i32 = self.next_id;
        self.next_id += 1;
        return id;
    }

    /// What:
    ///     Takes lines out of a graph that count something else than its first line does.
    ///     The answer says whether there were any.
    /// Why:
    ///     The window never makes such a graph,
    ///     but a person can write one into the settings file,
    ///     and one scale cannot show both degrees and bytes.
    fn take_strangers_out(
        &mut self,
        known: &KnownLines,
    ) -> bool {
        let mut has_changed: bool = false;
        for graph in &mut self.graphs {
            let Some(unit) = unit_of(graph, known) else {
                continue;
            };
            let count: usize = graph.keys().len();
            graph.keep_lines_in(unit, known);
            has_changed |= graph.keys().len() != count;
        }
        return has_changed;
    }

    /// What:
    ///     Gives every line that has no graph yet its first one.
    ///     The answer says whether anything changed.
    ///     A line joins the graph that holds all lines it starts with,
    ///     and each copy of that graph.
    ///     Otherwise it gets a new graph after the last one that belongs before it.
    /// Why:
    ///     A disk that is plugged in while the program runs belongs beside the other disks,
    ///     also after a person moved graphs around.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// learn(known: KnownLines): boolean
    /// ```
    pub fn learn(
        &mut self,
        known: &KnownLines,
    ) -> bool {
        let mut has_changed: bool = self.take_strangers_out(known);
        // The lines that have a graph. To ask every graph about every line would take the square of their number,
        // and the window asks for all of this several times while it opens.
        let mut placed: HashSet<String> = HashSet::new();
        for graph in &self.graphs {
            for key in graph.keys() {
                placed.insert(key.clone());
            }
        }
        // The same lines by the graph they start in.
        let mut companions: HashMap<&str, Vec<&String>> = HashMap::new();
        for line in known.all() {
            if placed.contains(&line.key) {
                // `entry` finds the list of a graph, new or not.
                companions
                    .entry(&line.first_graph.key)
                    .or_default()
                    .push(&line.key);
            }
        }
        for line in known.all() {
            // `insert` says whether the line is new.
            if !placed.insert(line.key.clone()) {
                continue;
            }
            has_changed = true;
            let family: &mut Vec<&String> = companions.entry(&line.first_graph.key).or_default();
            let has_joined: bool = self.join_companions(line, family);
            family.push(&line.key);
            if has_joined {
                continue;
            }
            // Behind the last graph that belongs in front of it.
            let mut place: usize = 0;
            // `FirstPlace::default()` is the smallest place there is.
            let mut first_place: FirstPlace = FirstPlace::default();
            for (position, graph) in self.graphs.iter().enumerate() {
                // A line can be found later than the others, like that of a sensor that answers late.
                // Until then its graph stays with the one before it, where the settings file has it.
                if let Some(found) = first_place_in(graph, known) {
                    first_place = found;
                }
                if first_place <= line.first_graph.place {
                    place = position + 1;
                }
            }
            let id: i32 = self.new_id();
            self.graphs.insert(
                place,
                Graph {
                    id,
                    lines: vec![line.key.clone()],
                    merged: Vec::new(),
                    is_total: false,
                    is_stacked: line.first_graph.stacked,
                    width: FIRST_WIDTH,
                    height: FIRST_HEIGHT,
                    is_hidden: line.first_graph.starts_hidden,
                    span: None,
                },
            );
        }
        return has_changed;
    }

    /// What:
    ///     Puts a line into every graph that holds all of its companions,
    ///     the lines that start in the same graph as this one.
    ///     The answer says whether there was such a graph.
    /// Why:
    ///     A sensor that answers later belongs to the others of its chip,
    ///     and a copy of their graph goes on showing the same as the original.
    ///     When a person has split those up,
    ///     nobody can say to which part it belongs.
    fn join_companions(
        &mut self,
        line: &Line,
        companions: &[&String],
    ) -> bool {
        // A companion that has no graph yet either says nothing about where this one belongs, so it is not in the list.
        if companions.is_empty() {
            return false;
        }
        let mut is_taken: bool = false;
        for graph in &mut self.graphs {
            is_taken |= graph.take_in(&line.key, companions);
        }
        return is_taken;
    }
}

/// What the first line of a graph counts that was found already.
fn unit_of(
    graph: &Graph,
    known: &KnownLines,
) -> Option<Unit> {
    for key in graph.keys() {
        if let Some(line) = known.get(key) {
            return Some(line.unit);
        }
    }
    return None;
}

/// The place on the page where the earliest line of a graph starts,
/// or `None` for a graph without any known line.
fn first_place_in(
    graph: &Graph,
    known: &KnownLines,
) -> Option<FirstPlace> {
    let mut place: Option<FirstPlace> = None;
    for key in graph.keys() {
        if let Some(line) = known.get(key) {
            let earlier: bool = match &place {
                Some(earliest) => line.first_graph.place < *earliest,
                None => true,
            };
            if earlier {
                // `clone` copies the place, because the line keeps its own.
                place = Some(line.first_graph.place.clone());
            }
        }
    }
    return place;
}

/// The controls of this file,
/// compiled only for a test run.
#[cfg(test)]
#[path = "arrangement_tests.rs"]
mod tests;
