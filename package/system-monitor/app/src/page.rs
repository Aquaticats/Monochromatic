//! What:
//!     The page a person arranges:
//!     the graphs,
//!     the selection,
//!     and the arrangements from before to go back to.
//! Why:
//!     The pointer,
//!     the keyboard and the menu all change the same things,
//!     each in a file of its own.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export class Page {
//!   arrangement = new Arrangement(); selection = new Selection(); #before: Arrangement[] = []; ...
//! }
//! ```

/// The graphs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Arrangement, type Graph } from './arrangement.ts';
/// ```
use crate::arrangement::{
    Arrangement,
    Graph,
};
/// What the pointer is doing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type Doing } from './doing.ts';
/// ```
use crate::doing::Doing;
/// All lines.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { KnownLines } from './known_lines.ts';
/// ```
use crate::known_lines::KnownLines;
/// Where graphs stand.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type Area, type PageSize, place, type Placed } from './placing.ts';
/// ```
use crate::placing::{
    Area,
    PageSize,
    Placed,
    place,
};
/// Which graphs are selected.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Selection } from './selection.ts';
/// ```
use crate::selection::Selection;
/// The description of a line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type Line } from '@monochromatic-dev/system-monitor';
/// ```
use monochromatic_system_monitor::Line;

/// What:
///     How many earlier arrangements are kept.
/// Why:
///     One of 250 graphs takes about 25 KB,
///     so a hundred of them stay under 3 MB.
const STEPS_BACK: usize = 100;

/// The keys that are held down with a click or another key.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Held {
    /// Shift.
    pub shift: bool,
    /// Control.
    pub control: bool,
    /// Alt.
    pub alt: bool,
}

/// What:
///     What a person did just now,
///     in words,
///     with the change it belongs to.
#[derive(Clone, Debug)]
struct Done {
    /// The words.
    text: String,
    /// The number of the change.
    change: u32,
}

/// The page.
#[derive(Debug, Default)]
pub struct Page {
    /// The graphs.
    pub(crate) arrangement: Arrangement,
    /// Every line that was ever read.
    pub(crate) known: KnownLines,
    /// Which graphs are selected.
    pub(crate) selection: Selection,
    /// Whether plain clicks add and take away,
    /// which a person turns on with the space bar.
    pub(crate) is_selecting: bool,
    /// What the pointer is doing.
    pub(crate) doing: Doing,
    /// The size of the page.
    pub(crate) size: PageSize,
    /// Where each graph stands.
    places: Vec<Placed>,
    /// The arrangements before this one,
    /// newest last.
    before: Vec<Arrangement>,
    /// The arrangements a person went back from,
    /// nearest last.
    after: Vec<Arrangement>,
    /// Goes up with each change of the graphs,
    /// so the window knows when to look again.
    version: u32,
    /// Goes up with each change a person makes.
    steps: u32,
    /// What:
    ///     Goes up each time another change becomes the one that `undo` takes back.
    /// Why:
    ///     `steps` does not tell:
    ///     a change of the settings file can be taken back too and is no step of its own.
    change: u32,
    /// What a person did last that is worth a message.
    done: Option<Done>,
}

/// The methods of the page.
impl Page {
    /// All graphs,
    /// also the ones that are put away.
    pub fn arrangement(&self) -> &Arrangement {
        return &self.arrangement;
    }

    /// Goes up with each change of the graphs.
    pub fn version(&self) -> u32 {
        return self.version;
    }

    /// Whether plain clicks add and take away.
    pub fn is_selecting(&self) -> bool {
        return self.is_selecting;
    }

    /// Turns selecting with plain clicks on or off.
    pub fn switch_selecting(&mut self) {
        self.is_selecting = !self.is_selecting;
    }

    /// What the pointer is in the middle of.
    pub fn doing(&self) -> &Doing {
        return &self.doing;
    }

    /// Whether a graph is selected.
    pub fn is_selected(
        &self,
        id: i32,
    ) -> bool {
        return self.selection.is_selected(id);
    }

    /// The graph the keyboard is at.
    pub fn current(&self) -> Option<i32> {
        return self.selection.current();
    }

    /// The selected graphs in the order of the page.
    pub fn selected(&self) -> Vec<i32> {
        return self.selection.selected();
    }

    /// Where each graph stands.
    pub fn places(&self) -> &[Placed] {
        return &self.places;
    }

    /// Where a graph stands in dots.
    pub fn area_of(
        &self,
        id: i32,
    ) -> Option<Area> {
        for placed in &self.places {
            if placed.id == id {
                return Some(self.size.area(placed));
            }
        }
        return None;
    }

    /// Takes the size of the page after the window changed.
    pub fn set_size(
        &mut self,
        size: PageSize,
    ) {
        self.size = size;
    }

    /// Whether a graph is on the page:
    /// nobody put it away,
    /// and at least one of its lines was read.
    pub fn is_on_the_page(
        &self,
        graph: &Graph,
    ) -> bool {
        return !graph.is_hidden && self.is_there(graph);
    }

    /// Whether at least one line of a graph was read.
    pub fn is_there(
        &self,
        graph: &Graph,
    ) -> bool {
        for key in graph.keys() {
            if self.known.get(key).is_some() {
                return true;
            }
        }
        return false;
    }

    /// The lines of a graph that were read,
    /// none of them added up.
    pub fn lines_of(
        &self,
        id: i32,
    ) -> Vec<&Line> {
        let mut lines: Vec<&Line> = Vec::new();
        if let Some(graph) = self.arrangement.graph(id) {
            for key in graph.keys() {
                // `extend` adds what is inside a `Some` and nothing for a `None`.
                lines.extend(self.known.get(key));
            }
        }
        return lines;
    }

    /// Works out what follows from the graphs:
    /// their places and what can be selected.
    fn look_again(&mut self) {
        let mut on_the_page: Vec<&Graph> = Vec::new();
        let mut order: Vec<i32> = Vec::new();
        for graph in &self.arrangement.graphs {
            if self.is_on_the_page(graph) {
                on_the_page.push(graph);
                order.push(graph.id);
            }
        }
        self.places = place(on_the_page);
        self.selection.set_order(order);
        self.version = self.version.wrapping_add(1);
    }

    /// What:
    ///     Takes lines that were read for the first time,
    ///     and gives them a graph.
    pub fn learn(
        &mut self,
        lines: Vec<Line>,
    ) {
        for line in lines {
            self.known.add(line);
        }
        self.arrangement.learn(&self.known);
        self.look_again();
    }

    /// What:
    ///     Puts other graphs in place,
    ///     like the ones of the settings file.
    ///     Lines they do not name get their first graph.
    ///     A graph with the same lines as before keeps its name,
    ///     so it stays selected.
    /// Why:
    ///     A person who changed the file can take that back in the window too,
    ///     but not the first arrangement of all,
    ///     which nobody made.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// useGraphs(graphs: Graph[]): void
    /// ```
    pub fn use_graphs(
        &mut self,
        graphs: Vec<Graph>,
    ) {
        let is_the_first: bool = self.known.all().is_empty();
        let saved: u32 = self.steps;
        let old: Arrangement = self.arrangement.clone();
        self.arrangement.graphs.clear();
        for graph in graphs {
            let mut id: Option<i32> = None;
            for before in &old.graphs {
                // A copy has the same lines, and two graphs with one name could not be told apart.
                if before.keys() == graph.keys() && self.arrangement.graph(before.id).is_none() {
                    id = Some(before.id);
                    break;
                }
            }
            let name: i32 = match id {
                Some(same) => same,
                None => self.arrangement.new_id(),
            };
            self.arrangement.graphs.push(Graph {
                id: name,
                ..graph
            });
        }
        self.arrangement.learn(&self.known);
        self.remember(old);
        // The file has these graphs already.
        self.steps = saved;
        if is_the_first {
            self.before.clear();
        }
    }

    /// Whether the graphs are as they were at the first start.
    pub fn is_as_at_first(&self) -> bool {
        let mut first: Arrangement = Arrangement::default();
        first.learn(&self.known);
        if first.graphs.len() != self.arrangement.graphs.len() {
            return false;
        }
        for (one, other) in first.graphs.iter().zip(&self.arrangement.graphs) {
            // The names differ, so they are left out of the comparison.
            let with_the_same_name: Graph = Graph {
                id: one.id,
                ..other.clone()
            };
            if *one != with_the_same_name {
                return false;
            }
        }
        return true;
    }

    /// What:
    ///     The graphs to keep for the next start,
    ///     or none when they are as they were at the first one.
    /// Why:
    ///     A person who changed nothing gets what a newer version of the program starts with.
    pub fn graphs_to_keep(&self) -> Vec<Graph> {
        if self.is_as_at_first() {
            return Vec::new();
        }
        return self.arrangement.graphs.clone();
    }

    /// Goes up each time a person changes the graphs,
    /// and not when a new disk brings one.
    pub fn steps(&self) -> u32 {
        return self.steps;
    }

    /// What:
    ///     Remembers how the graphs were before a change,
    ///     so that it can be taken back.
    ///     `old` is a copy from before.
    ///     A change that changed nothing is not remembered.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// remember(old: Arrangement): void
    /// ```
    pub(crate) fn remember(
        &mut self,
        old: Arrangement,
    ) {
        if old.graphs == self.arrangement.graphs {
            return;
        }
        self.before.push(old);
        if self.before.len() > STEPS_BACK {
            self.before.remove(0);
        }
        self.after.clear();
        self.change = self.change.wrapping_add(1);
        self.steps = self.steps.wrapping_add(1);
        self.look_again();
    }

    /// What:
    ///     Remembers a change like `remember`,
    ///     and says in words what it was.
    ///     A change that changed nothing is not worth a word.
    pub(crate) fn remember_and_tell(
        &mut self,
        old: Arrangement,
        text: String,
    ) {
        let before: u32 = self.change;
        self.remember(old);
        if self.change != before {
            self.done = Some(Done {
                text,
                change: self.change,
            });
        }
    }

    /// What:
    ///     What a person did just now,
    ///     or `None` as soon as anything else was done or taken back.
    /// Why:
    ///     The message offers to take the change back,
    ///     and must never take back another one.
    pub fn message(&self) -> Option<&str> {
        return match &self.done {
            Some(done) if done.change == self.change => Some(&done.text),
            _ => None,
        };
    }

    /// The number of the newest change.
    /// A message with another number is another message,
    /// also when it has the same words.
    pub fn change(&self) -> u32 {
        return self.change;
    }

    /// Takes back what the message says,
    /// and nothing when the message is out of date.
    pub fn take_the_message_back(&mut self) {
        if self.message().is_some() {
            self.undo();
        }
    }

    /// Lets the message go.
    /// The change can still be taken back in every other way.
    pub fn forget_the_message(&mut self) {
        self.done = None;
    }

    /// Whether there is a change to take back.
    pub fn can_undo(&self) -> bool {
        return !self.before.is_empty();
    }

    /// Whether there is a change to make again.
    pub fn can_redo(&self) -> bool {
        return !self.after.is_empty();
    }

    /// Takes the last change back.
    pub fn undo(&mut self) {
        if let Some(older) = self.before.pop() {
            // `replace` puts the older one in and hands out the present one.
            self.after
                .push(std::mem::replace(&mut self.arrangement, older));
            self.after_a_step();
        }
    }

    /// Makes the change again that was taken back last.
    pub fn redo(&mut self) {
        if let Some(newer) = self.after.pop() {
            self.before
                .push(std::mem::replace(&mut self.arrangement, newer));
            self.after_a_step();
        }
    }

    /// A line may have been found since that arrangement,
    /// and needs a graph in it too.
    fn after_a_step(&mut self) {
        self.change = self.change.wrapping_add(1);
        self.steps = self.steps.wrapping_add(1);
        self.arrangement.learn(&self.known);
        self.look_again();
    }

    /// Puts every graph back to how it was at the first start.
    /// This can be taken back too.
    pub fn start_over(&mut self) {
        // New names alone would count as a change.
        if self.is_as_at_first() {
            return;
        }
        let old: Arrangement = self.arrangement.clone();
        // The names go on counting, because the window still knows the old graphs by theirs.
        self.arrangement.graphs.clear();
        self.arrangement.learn(&self.known);
        self.remember_and_tell(old, "Layout reset".to_string());
    }
}

/// The controls of this file,
/// compiled only for a test run.
#[cfg(test)]
#[path = "page_tests.rs"]
mod tests;
