//! What:
//!     The state of the program together with the list of graphs the window follows.
//! Why:
//!     The window makes a graph anew when its row changes.
//!     Only rows that really changed are written,
//!     so moving one graph does not rebuild a hundred others.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export type State = { monitor: Monitor; rows: ArrayModel<GraphLook>; facts: Facts[] };
//! export const showGraphs = (state: State): void => ...;
//! ```

/// Room for the numbers of a scale.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { canOutgrowItsRoom, roomOnAScale } from './amounts.ts';
/// ```
use crate::amounts::{
    can_outgrow_its_room,
    room_on_a_scale,
};
/// One graph.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type Graph } from './arrangement.ts';
/// ```
use crate::arrangement::Graph;
/// What the window has to know about a graph.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type GraphLook } from './generated/app.ts';
/// ```
use crate::generated::GraphLook;
/// Names for small graphs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { shortNames } from './graph_names.ts';
/// ```
use crate::graph_names::short_names;
/// The state without the window.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type Monitor } from './monitor.ts';
/// ```
use crate::monitor::Monitor;
/// Where a graph stands.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type Placed } from './placing.ts';
/// ```
use crate::placing::Placed;
/// The settings file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { SettingsFile } from './settings_file.ts';
/// ```
use crate::settings_file::SettingsFile;
/// Seconds as text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spanText } from './time_span.ts';
/// ```
use crate::time_span::span_text;
/// What a number counts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type Unit } from '@monochromatic-dev/system-monitor';
/// ```
use monochromatic_system_monitor::Unit;
/// What:
///     `Model` is the trait with the methods of every list,
///     `ModelRc` a list the window follows,
///     `SharedString` Slint's text,
///     and `VecModel` such a list with its rows in a `Vec`.
/// Why:
///     The window speaks these types.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ArrayModel } from 'slint';
/// ```
use slint::{
    Model,
    ModelRc,
    SharedString,
    VecModel,
};
/// What:
///     `RefCell` checks while the program runs that nobody reads what another one is changing.
/// Why:
///     Many functions of the window share one state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Objects are always shared and changeable.
/// ```
use std::cell::RefCell;
/// What:
///     `Rc` lets several owners share one value on one thread.
/// Why:
///     Each function given to the window owns what it uses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Objects are always shared.
/// ```
use std::rc::Rc;

/// The state,
/// shared by every function given to the window.
pub type Shared = Rc<RefCell<State>>;

/// What:
///     What a row of the window says,
///     in types that can be compared.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Facts = { id: number; title: string; names: string[]; ... };
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
struct Facts {
    /// The graph.
    id: i32,
    /// What stands over it.
    title: String,
    /// The names of its lines.
    names: Vec<String>,
    /// The same names without what the title says.
    short_names: Vec<String>,
    /// What they count.
    unit: Unit,
    /// Whether they stand on top of each other.
    is_stacked: bool,
    /// How many of them are parts of the sum.
    counted: usize,
    /// Whether a small graph shows all values.
    shows_all_values: bool,
    /// The line whose value a small graph shows,
    /// or -1 when that is the sum or the highest one.
    headline: i32,
    /// Its own span as text,
    /// or empty text.
    own_span: String,
    /// Where it stands and how large it is.
    placed: Placed,
}

/// The state with the rows the window follows.
pub struct State {
    /// The state without the window.
    pub monitor: Monitor,
    /// The rows of the window.
    pub rows: Rc<VecModel<GraphLook>>,
    /// The settings file.
    pub file: SettingsFile,
    /// What the rows say.
    facts: Vec<Facts>,
    /// The version of the page the rows show.
    version: Option<u32>,
    /// How far the changes of a person are saved.
    saved_steps: u32,
}

/// A state without any graph.
impl Default for State {
    /// The state of the first start.
    fn default() -> Self {
        return Self {
            monitor: Monitor::default(),
            rows: Rc::new(VecModel::default()),
            file: SettingsFile::default(),
            facts: Vec::new(),
            version: None,
            saved_steps: 0,
        };
    }
}

/// What:
///     What the window has to know about a graph,
///     or `None` when nothing of it was read yet.
fn facts_of(
    graph: &Graph,
    placed: Placed,
    monitor: &Monitor,
) -> Option<Facts> {
    let shown = monitor.shown(graph.id)?;
    let mut names: Vec<String> = Vec::new();
    let mut counted: usize = 0;
    for line in &shown.lines {
        names.push(line.name.clone());
        if line.is_counted {
            counted += 1;
        }
    }
    return Some(Facts {
        id: graph.id,
        title: shown.title.clone(),
        short_names: short_names(&names, &shown.title),
        names,
        unit: shown.unit,
        is_stacked: shown.is_stacked,
        counted,
        // The two directions of a disk belong together.
        shows_all_values: shown.lines.len() == 2,
        headline: match shown.headline {
            Some(line) => line as i32,
            None => -1,
        },
        own_span: graph.span.map_or_else(String::new, span_text),
        placed,
    });
}

/// What:
///     How many dots the longest value of a unit takes in the size of the window's text,
///     like `1023 MiB` or `99.9 °C`.
/// Why:
///     A name next to a value only fits when the value can grow without pushing it out.
fn value_room(unit: Unit) -> f32 {
    return match unit {
        Unit::Percent | Unit::Tasks => 35.0,
        Unit::Celsius | Unit::TimesPerSecond => 44.0,
        Unit::Watts => 48.0,
        Unit::Bytes | Unit::Megahertz | Unit::TurnsPerMinute => 59.0,
        Unit::BytesPerSecond => 64.0,
    };
}

/// Names as a list of the window.
fn list_of(names: &[String]) -> ModelRc<SharedString> {
    let texts: Vec<SharedString> = names.iter().map(SharedString::from).collect();
    return ModelRc::new(VecModel::from(texts));
}

/// The name with the most letters.
fn longest(names: &[String]) -> SharedString {
    let mut found: &str = "";
    for name in names {
        if name.chars().count() > found.chars().count() {
            found = name;
        }
    }
    return SharedString::from(found);
}

/// The same facts as the window takes them.
fn look_of(facts: &Facts) -> GraphLook {
    return GraphLook {
        id: facts.id,
        title: SharedString::from(&facts.title),
        line_names: list_of(&facts.names),
        longest_name: longest(&facts.names),
        short_names: list_of(&facts.short_names),
        longest_short_name: longest(&facts.short_names),
        joined_names: SharedString::from(facts.names.concat()),
        value_room: value_room(facts.unit),
        room_on_the_scale: SharedString::from(room_on_a_scale(facts.unit)),
        can_outgrow_its_room: can_outgrow_its_room(facts.unit),
        is_stacked: facts.is_stacked,
        // A graph never has two billion lines, so the number always fits.
        counted: facts.counted as i32,
        shows_all_values: facts.shows_all_values,
        headline: facts.headline,
        own_span: SharedString::from(&facts.own_span),
        // Twelfths of a page are far below two billion.
        left: facts.placed.left.cast_signed(),
        top: facts.placed.top.cast_signed(),
        width: facts.placed.width.cast_signed(),
        height: facts.placed.height.cast_signed(),
    };
}

/// The methods of the state.
impl State {
    /// What:
    ///     A state with the settings of a file.
    ///     Without one,
    ///     or with a mistake in it,
    ///     it is the state of the first start.
    pub fn with_file(file: SettingsFile) -> Self {
        let mut state: Self = Self {
            file,
            ..Self::default()
        };
        if let Some(settings) = state.file.look() {
            state.monitor.use_settings(settings);
        }
        return state;
    }

    /// What:
    ///     Saves what a person changed since the last time.
    ///     A change stays unsaved while the file has a mistake,
    ///     and is saved once that is gone.
    pub fn save(&mut self) {
        let steps: u32 = self.monitor.steps();
        if steps == self.saved_steps {
            return;
        }
        self.file.save(&self.monitor.settings());
        if self.file.problem().is_none() {
            self.saved_steps = steps;
        }
    }

    /// What:
    ///     Writes the graphs of the page into the rows of the window,
    ///     when the page changed since the last time.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// showGraphs(): void
    /// ```
    pub fn show_graphs(&mut self) {
        let page = self.monitor.page();
        // `replace` stores the new version and hands back the last one.
        if self.version.replace(page.version()) == Some(page.version()) {
            return;
        }
        let mut facts: Vec<Facts> = Vec::new();
        for placed in page.places() {
            // `placed` is lent, and `*` makes a copy of it.
            if let Some(graph) = page.arrangement().graph(placed.id) {
                // `extend` adds what is inside a `Some` and nothing for a `None`.
                facts.extend(facts_of(graph, *placed, &self.monitor));
            }
        }
        for (position, now) in facts.iter().enumerate() {
            match self.facts.get(position) {
                Some(before) if before == now => {}
                Some(_different) => self.rows.set_row_data(position, look_of(now)),
                None => self.rows.push(look_of(now)),
            }
        }
        while self.rows.row_count() > facts.len() {
            self.rows.remove(self.rows.row_count() - 1);
        }
        self.facts = facts;
    }
}
