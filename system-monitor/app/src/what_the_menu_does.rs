//! What:
//!     The commands for the selected graphs,
//!     and which of them are possible now.
//! Why:
//!     The menu,
//!     the bar of selecting and the keyboard offer the same ones.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export const choices = (page: Page): Choices => ...;
//! export const mergeSelected = (page: Page): void => ...;
//! ```

/// One graph.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type Arrangement, type Graph } from './arrangement.ts';
/// ```
use crate::arrangement::{
    Arrangement,
    Graph,
};
/// Changing graphs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { hide, resize, setSpan, showTotal, stack } from './arranging.ts';
/// ```
use crate::arranging::{
    hide,
    resize,
    set_span,
    show_total,
    stack,
};
/// The lines a graph draws.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { addUp, type Drawn, drawnLines, linesBeforeATotal } from './drawn_lines.ts';
/// ```
use crate::drawn_lines::{
    Drawn,
    add_up,
    drawn_lines,
    lines_before_a_total,
};
/// Copies of graphs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { duplicate, putAway, spare } from './duplicating.ts';
/// ```
use crate::duplicating::{
    duplicate,
    put_away,
    spare,
};
/// What a graph is called.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { titleOf } from './graph_names.ts';
/// ```
use crate::graph_names::title_of;
/// Merging graphs and taking them apart.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { merge, piecesIn, takeApart } from './merging.ts';
/// ```
use crate::merging::{
    merge,
    pieces_in,
    take_apart,
};
/// The page.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type Page } from './page.ts';
/// ```
use crate::page::Page;
/// Why something cannot be done.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { whyNotAddUp, whyNotMerge } from './what_fits_together.ts';
/// ```
use crate::what_fits_together::{
    why_not_add_up,
    why_not_merge,
};
/// The sentence about hidden graphs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { putAwayText } from './words_for_hidden_graphs.ts';
/// ```
use crate::words_for_hidden_graphs::put_away_text;
/// What:
///     `HashSet` remembers which values it holds,
///     each one once,
///     and knows at once whether a value is in it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `Set`.
/// ```
use std::collections::HashSet;

/// What:
///     What the menu shows for the selected graphs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Choices = { count: number; spare: number; whyNotMerge?: string; pieces: number; ... };
/// ```
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Choices {
    /// How many graphs are selected.
    pub count: usize,
    /// How many of them are gone for good when they are put away,
    /// because another graph has the same lines.
    pub spare: usize,
    /// Why they cannot be merged,
    /// or `None` when they can.
    pub why_not_merge: Option<String>,
    /// How many graphs taking them apart would make,
    /// or 0 when none of them has several lines.
    pub pieces: usize,
    /// Why none of them can be stacked,
    /// or `None` when at least one can.
    pub why_not_stack: Option<String>,
    /// Whether all that can be stacked are.
    pub is_stacked: bool,
    /// Why no total of them can be shown,
    /// or `None` when at least one of them has a total.
    pub why_no_total: Option<String>,
    /// Whether all that have a total show it.
    pub is_total: bool,
    /// Their width in twelfths,
    /// or 0 when they differ.
    pub width: u8,
    /// Their height,
    /// or 0 when they differ.
    pub height: u8,
    /// Their own span in seconds,
    /// `None` when they have none or differ.
    pub span: Option<u32>,
    /// Whether all of them have the span of all other graphs.
    pub has_common_span: bool,
}

/// What:
///     The value of a list whose values are all the same,
///     or `None` when they differ or there are none.
///     `T` stands for whatever type they have.
fn shared<T: PartialEq + Copy>(values: &[T]) -> Option<T> {
    let first: T = *values.first()?;
    for value in values {
        if *value != first {
            return None;
        }
    }
    return Some(first);
}

/// What the menu does to the page.
impl Page {
    /// The graphs that are selected.
    fn chosen(&self) -> Vec<&Graph> {
        let mut graphs: Vec<&Graph> = Vec::new();
        for id in self.selected() {
            // `extend` adds what is inside a `Some` and nothing for a `None`.
            graphs.extend(self.arrangement.graph(id));
        }
        return graphs;
    }

    /// The selected graphs whose lines can stand on top of each other.
    fn stackable(&self) -> Vec<i32> {
        let mut ids: Vec<i32> = Vec::new();
        for graph in self.chosen() {
            if add_up(&drawn_lines(graph, &self.known)) {
                ids.push(graph.id);
            }
        }
        return ids;
    }

    /// The selected graphs whose lines can be added up.
    fn with_a_total(&self) -> Vec<i32> {
        let mut ids: Vec<i32> = Vec::new();
        for graph in self.chosen() {
            if add_up(&lines_before_a_total(graph, &self.known)) {
                ids.push(graph.id);
            }
        }
        return ids;
    }

    /// What:
    ///     Why the selected graphs have nothing that adds up,
    ///     as the first of them says it.
    ///     `able` holds the graphs that have,
    ///     and `lines` the lines of the first graph,
    ///     or `None` when nothing is selected.
    fn why_none(
        able: &[i32],
        lines: Option<Vec<Drawn>>,
    ) -> Option<String> {
        if !able.is_empty() {
            return None;
        }
        return match lines {
            Some(some) => why_not_add_up(&some),
            None => Some("select a graph".to_string()),
        };
    }

    /// What can be done with the selected graphs.
    pub fn choices(&self) -> Choices {
        let graphs: Vec<&Graph> = self.chosen();
        let stackable: Vec<i32> = self.stackable();
        let with_a_total: Vec<i32> = self.with_a_total();
        let mut lines: Vec<Vec<&monochromatic_system_monitor::Line>> = Vec::new();
        let mut pieces: usize = 0;
        let mut spans: Vec<Option<u32>> = Vec::new();
        let mut widths: Vec<u8> = Vec::new();
        let mut heights: Vec<u8> = Vec::new();
        let mut is_stacked: bool = !stackable.is_empty();
        let mut is_total: bool = !with_a_total.is_empty();
        for graph in &graphs {
            lines.push(self.lines_of(graph.id));
            pieces += pieces_in(graph, &self.known);
            spans.push(graph.span);
            widths.push(graph.width);
            heights.push(graph.height);
            // A graph the command does nothing to has no say in whether it is on.
            is_stacked &= graph.is_stacked || !stackable.contains(&graph.id);
            is_total &= graph.is_total || !with_a_total.contains(&graph.id);
        }
        let span: Option<Option<u32>> = shared(&spans);
        let (drawn, before_a_total) = match graphs.first() {
            Some(first) => (
                Some(drawn_lines(first, &self.known)),
                Some(lines_before_a_total(first, &self.known)),
            ),
            None => (None, None),
        };
        return Choices {
            count: graphs.len(),
            spare: spare(&self.arrangement, &self.selected(), &self.known).len(),
            why_not_merge: why_not_merge(&lines),
            pieces,
            why_not_stack: Self::why_none(&stackable, drawn),
            is_stacked,
            why_no_total: Self::why_none(&with_a_total, before_a_total),
            is_total,
            width: shared(&widths).unwrap_or(0),
            height: shared(&heights).unwrap_or(0),
            // `flatten` turns "all share `None`" and "they differ" into the same `None`.
            span: span.flatten(),
            has_common_span: span == Some(None),
        };
    }

    /// Makes one graph of the selected ones,
    /// when their units are the same.
    pub fn merge_selected(&mut self) {
        if self.choices().why_not_merge.is_some() {
            return;
        }
        let ids: Vec<i32> = self.selected();
        let old: Arrangement = self.arrangement.clone();
        merge(&mut self.arrangement, &ids, &self.known);
        self.remember_and_tell(old, format!("{} graphs merged", ids.len()));
        self.select_only(ids[0]);
    }

    /// Takes the selected graphs apart.
    /// The pieces are selected afterwards,
    /// so a person can go on with them.
    pub fn take_selected_apart(&mut self) {
        let ids: Vec<i32> = self.selected();
        let old: Arrangement = self.arrangement.clone();
        let mut selected: Vec<i32> = take_apart(&mut self.arrangement, &ids, &self.known);
        self.remember(old);
        // Graphs with a single line stay as they are, and stay selected.
        selected.extend(ids);
        self.select_these(&selected);
    }

    /// Stacks the selected graphs that can be,
    /// or puts their lines beside each other.
    pub fn stack_selected(
        &mut self,
        is_stacked: bool,
    ) {
        let ids: Vec<i32> = self.stackable();
        let old: Arrangement = self.arrangement.clone();
        stack(&mut self.arrangement, &ids, is_stacked);
        self.remember(old);
    }

    /// Shows the total of each selected graph that has one,
    /// or its lines again.
    pub fn show_total_of_selected(
        &mut self,
        is_total: bool,
    ) {
        let ids: Vec<i32> = self.with_a_total();
        let old: Arrangement = self.arrangement.clone();
        show_total(&mut self.arrangement, &ids, is_total);
        self.remember(old);
    }

    /// Gives the selected graphs a width,
    /// a height or both,
    /// in twelfths of the page.
    pub fn resize_selected(
        &mut self,
        width: Option<u8>,
        height: Option<u8>,
    ) {
        let ids: Vec<i32> = self.selected();
        let old: Arrangement = self.arrangement.clone();
        resize(&mut self.arrangement, &ids, width, height);
        self.remember(old);
    }

    /// Gives the selected graphs a time span of their own,
    /// or with `None` the one of all others.
    pub fn set_span_of_selected(
        &mut self,
        span: Option<u32>,
    ) {
        let ids: Vec<i32> = self.selected();
        let old: Arrangement = self.arrangement.clone();
        set_span(&mut self.arrangement, &ids, span);
        self.remember(old);
    }

    /// How many graphs have a time span of their own.
    pub fn own_spans(&self) -> usize {
        let mut count: usize = 0;
        for graph in &self.arrangement.graphs {
            if graph.span.is_some() {
                count += 1;
            }
        }
        return count;
    }

    /// Gives every graph the time span of all others again.
    pub fn forget_own_spans(&mut self) {
        let old: Arrangement = self.arrangement.clone();
        for graph in &mut self.arrangement.graphs {
            graph.span = None;
        }
        self.remember(old);
    }

    /// What:
    ///     Puts a copy of each selected graph right behind it.
    ///     As in Dolphin
    ///     (`DolphinViewActionHandler::slotDuplicate` of commit 71e180d,
    ///     read on 2026-12-25 and written anew here),
    ///     the copies are selected afterwards and selecting by clicks ends.
    ///     With nothing selected,
    ///     selecting by clicks starts,
    ///     so a person can say what to duplicate.
    pub fn duplicate_selected(&mut self) {
        let ids: Vec<i32> = self.selected();
        self.is_selecting = ids.is_empty();
        let old: Arrangement = self.arrangement.clone();
        let copies: Vec<i32> = duplicate(&mut self.arrangement, &ids, &self.known);
        self.remember(old);
        self.select_these(&copies);
    }

    /// The names of the selected graphs in the settings file,
    /// in the order of the page.
    pub fn names_of_selected(&self) -> Vec<String> {
        let mut names: Vec<String> = Vec::new();
        for graph in self.chosen() {
            names.push(graph.name.clone());
        }
        return names;
    }

    /// What:
    ///     Says that the names of the selected graphs were copied.
    /// Why:
    ///     Nothing on the page shows it.
    pub fn tell_about_copied_names(&mut self) {
        let names: Vec<String> = self.names_of_selected();
        // `[only]` matches a list with exactly one element.
        let text: String = match &names[..] {
            [] => return,
            [only] => format!("Copied \"{only}\""),
            _ => format!("Copied {} names", names.len()),
        };
        self.tell(text, false);
    }

    /// Takes the selected graphs off the page.
    /// A copy is gone,
    /// and the last graph with its lines is only hidden.
    pub fn put_selected_away(&mut self) {
        let ids: Vec<i32> = self.selected();
        let old: Arrangement = self.arrangement.clone();
        // Copies are gone, and the others are only hidden.
        let copies: Vec<i32> = spare(&old, &ids, &self.known);
        let mut hidden: Vec<String> = Vec::new();
        let mut removed: Vec<String> = Vec::new();
        for graph in &old.graphs {
            let title: String = title_of(&drawn_lines(graph, &self.known), &self.known);
            if copies.contains(&graph.id) {
                removed.push(title);
            } else if ids.contains(&graph.id) {
                hidden.push(title);
            }
        }
        put_away(&mut self.arrangement, &ids, &self.known);
        // The page is what the settings file will say at the next start, from now on.
        self.arrangement.learn(&self.known);
        self.remember_and_tell(old, put_away_text(&hidden, &removed));
    }

    /// The graphs that were put away and whose lines are there.
    pub fn hidden(&self) -> Vec<i32> {
        let mut ids: Vec<i32> = Vec::new();
        for graph in &self.arrangement.graphs {
            if graph.is_hidden && self.is_there(graph) {
                ids.push(graph.id);
            }
        }
        return ids;
    }

    /// Brings graphs back and selects them,
    /// so a person sees where they are.
    pub fn bring_back(
        &mut self,
        ids: &[i32],
    ) {
        let old: Arrangement = self.arrangement.clone();
        hide(&mut self.arrangement, ids, false);
        self.remember(old);
        self.select_these(ids);
    }

    /// Selects the graphs of a list that are on the page,
    /// and nothing else.
    fn select_these(
        &mut self,
        ids: &[i32],
    ) {
        let mut chosen: HashSet<i32> = HashSet::new();
        for id in self.selection.order() {
            if ids.contains(id) {
                chosen.insert(*id);
            }
        }
        self.selection.replace(chosen);
        if let Some(first) = self.selected().first() {
            self.selection.set_current(*first);
        }
    }

    /// Selects one graph and nothing else.
    fn select_only(
        &mut self,
        id: i32,
    ) {
        self.selection.clear();
        self.selection.select(id);
        self.selection.set_current(id);
        self.selection.begin_range(id);
    }
}

/// The controls of this file,
/// compiled only for a test run.
#[cfg(test)]
#[path = "what_the_menu_does_tests.rs"]
mod tests;
