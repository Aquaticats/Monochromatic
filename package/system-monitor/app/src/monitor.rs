//! What:
//!     The state of the program without the window:
//!     the readings,
//!     the page and the drawings of this second.
//! Why:
//!     The window asks for one text or outline at a time,
//!     and only for graphs that are on the screen.
//!     Keeping the answers here lets them be tested without a screen.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export class Monitor {
//!   take(moment: Moment): void;
//!   changePage(how: (page: Page) => void): void;
//!   drawing(args: Args): Drawing | undefined;
//! }
//! ```

/// The outlines of a graph.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { draw, type Drawing, type Frame } from './drawing.ts';
/// ```
use crate::drawing::{
    Drawing,
    Frame,
    draw,
};
/// The past readings.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { History } from './history.ts';
/// ```
use crate::history::History;
/// The graphs and the selection.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Page } from './page.ts';
/// ```
use crate::page::Page;
/// What is kept between two starts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type Settings } from './settings.ts';
/// ```
use crate::settings::Settings;
/// How a graph shows its lines.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { shown, type Shown } from './shown_line.ts';
/// ```
use crate::shown_line::{
    Shown,
    shown,
};
/// The span every graph starts with.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { FIRST_SPAN } from './time_span.ts';
/// ```
use crate::time_span::FIRST_SPAN;
/// The description of a line and a reading.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type Line, type Reading } from '@monochromatic-dev/system-monitor';
/// ```
use monochromatic_system_monitor::{
    Line,
    Reading,
};
/// What:
///     `HashMap` finds a value by its key,
///     like a `Map`.
/// Why:
///     Drawings are looked up by the name of their graph.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `new Map<number, Drawing>()`.
/// ```
use std::collections::HashMap;

/// How many seconds are kept at least,
/// so that a longer span has something to show at once.
const KEPT_AT_LEAST: u32 = 3_600;

/// What:
///     The readings of one second,
///     as they come from the thread that reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Moment = { newLines: Line[]; readings: (Reading | undefined)[]; missing?: string; skipped: number };
/// ```
#[derive(Clone, Debug, Default)]
pub struct Moment {
    /// Lines that were not there before,
    /// in the order of their positions.
    pub new_lines: Vec<Line>,
    /// The readings of all lines,
    /// by position.
    pub readings: Vec<Option<Reading>>,
    /// Why something this computer has cannot be shown,
    /// told once.
    pub missing: Option<String>,
    /// How many seconds passed without a reading before this one.
    pub skipped: u64,
}

/// A drawing with the size it was made for.
#[derive(Debug)]
struct Kept {
    /// The size and the span.
    frame: Frame,
    /// The outlines.
    drawing: Drawing,
}

/// The state of the program.
#[derive(Debug)]
pub struct Monitor {
    /// The graphs and the selection.
    page: Page,
    /// The version of the page that `shown` belongs to.
    shown_version: u32,
    /// The readings.
    pub(crate) history: History,
    /// The newest natural end of each line's scale,
    /// by position.
    tops: Vec<Option<f64>>,
    /// How each graph shows its lines,
    /// by its name.
    shown: HashMap<i32, Shown>,
    /// The drawings of this second,
    /// by the name of their graph.
    kept: HashMap<i32, Kept>,
    /// How many seconds a graph shows.
    span: u32,
    /// Whether used space is shown in percent.
    is_space_in_percent: bool,
    /// Goes up each time a person changes one of the two above.
    steps: u32,
}

/// A new state without any reading.
impl Default for Monitor {
    /// The state of the first start.
    fn default() -> Self {
        return Self {
            page: Page::default(),
            shown_version: 0,
            history: History::new(KEPT_AT_LEAST as usize + 1),
            tops: Vec::new(),
            shown: HashMap::new(),
            kept: HashMap::new(),
            span: FIRST_SPAN,
            is_space_in_percent: true,
            steps: 0,
        };
    }
}

/// The methods of the state.
impl Monitor {
    /// The graphs and the selection.
    pub fn page(&self) -> &Page {
        return &self.page;
    }

    /// The page,
    /// ready to be changed.
    /// `follow_the_page` has to come after the change.
    pub fn page_mut(&mut self) -> &mut Page {
        return &mut self.page;
    }

    /// Looks at the page again when its graphs are other ones than the last time.
    pub fn follow_the_page(&mut self) {
        if self.page.version() != self.shown_version {
            self.show_again();
        }
    }

    /// What:
    ///     Takes the readings of one second.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// take(moment: Moment): void
    /// ```
    pub fn take(
        &mut self,
        moment: Moment,
    ) {
        self.kept.clear();
        self.history.skip(moment.skipped);
        let mut values: Vec<Option<f64>> = Vec::with_capacity(moment.readings.len());
        for reading in &moment.readings {
            let mut value: Option<f64> = None;
            if let Some(known) = reading {
                value = Some(known.value);
            }
            values.push(value);
        }
        self.history.push(values);
        let has_new_lines: bool = !moment.new_lines.is_empty();
        // `resize` makes the list as long as the readings and fills new places with `None`.
        self.tops
            .resize(self.tops.len().max(moment.readings.len()), None);
        let mut has_new_tops: bool = false;
        for (known, reading) in self.tops.iter_mut().zip(&moment.readings) {
            // A line without a reading keeps the end it had.
            if let Some(newest) = reading
                && newest.top != *known
            {
                *known = newest.top;
                has_new_tops = true;
            }
        }
        if has_new_lines {
            self.page.learn(moment.new_lines);
        }
        if has_new_lines || has_new_tops {
            self.show_again();
        }
    }

    /// Works out anew how each graph shows its lines.
    fn show_again(&mut self) {
        self.shown_version = self.page.version();
        self.kept.clear();
        self.shown.clear();
        let mut longest: u32 = self.span.max(KEPT_AT_LEAST);
        for graph in &self.page.arrangement.graphs {
            longest = longest.max(graph.span.unwrap_or(0));
            let lines: Option<Shown> = shown(
                graph,
                &self.page.known,
                &self.tops,
                self.is_space_in_percent,
            );
            if let Some(found) = lines {
                self.shown.insert(graph.id, found);
            }
        }
        self.history.keep(longest as usize + 1);
    }

    /// How a graph shows its lines.
    pub fn shown(
        &self,
        graph: i32,
    ) -> Option<&Shown> {
        return self.shown.get(&graph);
    }

    /// The span of every graph without one of its own.
    pub fn common_span(&self) -> u32 {
        return self.span;
    }

    /// Gives every graph without a span of its own another one.
    pub fn set_common_span(
        &mut self,
        seconds: u32,
    ) {
        if seconds == self.span {
            return;
        }
        self.span = seconds;
        self.steps = self.steps.wrapping_add(1);
        self.show_again();
    }

    /// Whether used space is shown in percent.
    pub fn is_space_in_percent(&self) -> bool {
        return self.is_space_in_percent;
    }

    /// Shows used space in percent or in bytes.
    pub fn show_space_in_percent(
        &mut self,
        is_in_percent: bool,
    ) {
        if is_in_percent == self.is_space_in_percent {
            return;
        }
        self.is_space_in_percent = is_in_percent;
        self.steps = self.steps.wrapping_add(1);
        self.show_again();
    }

    /// Takes over settings that come from the file.
    pub fn use_settings(
        &mut self,
        settings: Settings,
    ) {
        self.span = settings.span;
        self.is_space_in_percent = settings.is_space_in_percent;
        self.page.use_graphs(settings.graphs);
        self.show_again();
    }

    /// The settings to keep for the next start.
    pub fn settings(&self) -> Settings {
        return Settings {
            span: self.span,
            is_space_in_percent: self.is_space_in_percent,
            graphs: self.page.graphs_to_keep(),
        };
    }

    /// Goes up each time a person changes something that is kept.
    pub fn steps(&self) -> u32 {
        return self.steps.wrapping_add(self.page.steps());
    }

    /// The span of a graph in seconds:
    /// its own,
    /// or the one of all others.
    pub fn span(
        &self,
        graph: i32,
    ) -> u32 {
        return match self.page.arrangement.graph(graph) {
            Some(known) => known.span.unwrap_or(self.span),
            None => self.span,
        };
    }

    /// What:
    ///     The drawing of a graph for this size,
    ///     made once each second.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// drawing({ graph, width, height }: Args): Drawing | undefined
    /// ```
    pub fn drawing(
        &mut self,
        graph: i32,
        width: f32,
        height: f32,
    ) -> Option<&Drawing> {
        let frame: Frame = Frame {
            width,
            height,
            span: self.span(graph),
        };
        let lines: &Shown = self.shown.get(&graph)?;
        // `matches!` with an `if` is true only for a value that also meets the condition.
        if !matches!(self.kept.get(&graph), Some(kept) if kept.frame == frame) {
            let drawing: Drawing = draw(lines, &self.history, frame);
            self.kept.insert(
                graph,
                Kept {
                    frame,
                    drawing,
                },
            );
        }
        return Some(&self.kept.get(&graph)?.drawing);
    }
}

/// The controls of this file,
/// compiled only for a test run.
#[cfg(test)]
#[path = "monitor_tests.rs"]
mod tests;
