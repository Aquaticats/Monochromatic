//! What:
//!     Which graphs are selected,
//!     which one the keyboard is at,
//!     and where a range starts.
//! Why:
//!     It behaves like the file view of Dolphin,
//!     KDE's file manager,
//!     which is the model for selecting here.
//!     A range runs from the graph selected last to the current one
//!     and follows the current one until something else ends it.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export class Selection {
//!   isSelected(id: number): boolean; toggle(id: number): void; clear(): void; ...
//! }
//! ```

/// What:
///     `HashSet` remembers which numbers it holds,
///     like a `Set`.
/// Why:
///     Each graph on the screen asks whether it is selected.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `new Set<number>()`.
/// ```
use std::collections::HashSet;

/// What:
///     The state of the selection.
///     Graphs are named by their `id`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Selection { #chosen = new Set<number>(); current?: number; #anchor?: number; #order: number[] = []; }
/// ```
#[derive(Clone, Debug, Default)]
pub struct Selection {
    /// The graphs on the page in their order,
    /// which a range runs through.
    order: Vec<i32>,
    /// The selected graphs without the ones of an open range.
    chosen: HashSet<i32>,
    /// The graph the keyboard is at.
    current: Option<i32>,
    /// Where an open range starts.
    anchor: Option<i32>,
}

/// The methods of the selection.
impl Selection {
    /// What:
    ///     Tells which graphs are on the page now.
    ///     The ones that are gone are no longer selected.
    ///     The first graph becomes the current one when there is none.
    pub fn set_order(
        &mut self,
        order: Vec<i32>,
    ) {
        // The range belongs to the old order, so it is closed before that goes away.
        self.end_range();
        let was_at: usize = self.current_position().unwrap_or(0);
        self.order = order;
        for id in std::mem::take(&mut self.chosen) {
            if self.order.contains(&id) {
                self.chosen.insert(id);
            }
        }
        if self.current_position().is_none() {
            // The neighbour takes over, or the last graph when the end is gone.
            self.current = self.order.get(was_at).or(self.order.last()).copied();
        }
    }

    /// The graphs on the page in their order.
    pub fn order(&self) -> &[i32] {
        return &self.order;
    }

    /// The graph the keyboard is at.
    pub fn current(&self) -> Option<i32> {
        return self.current;
    }

    /// Where the current graph stands on the page.
    pub fn current_position(&self) -> Option<usize> {
        return self.position(self.current?);
    }

    /// Where a graph stands on the page.
    fn position(
        &self,
        id: i32,
    ) -> Option<usize> {
        for (position, known) in self.order.iter().enumerate() {
            if *known == id {
                return Some(position);
            }
        }
        return None;
    }

    /// What:
    ///     The graphs of the open range,
    ///     both ends included.
    ///     A range that has not moved yet is empty.
    fn range(&self) -> &[i32] {
        let (Some(anchor), Some(current)) = (self.anchor, self.current) else {
            return &[];
        };
        let (Some(from), Some(to)) = (self.position(anchor), self.position(current)) else {
            return &[];
        };
        if from == to {
            return &[];
        }
        return &self.order[from.min(to)..=from.max(to)];
    }

    /// Whether a graph is selected.
    pub fn is_selected(
        &self,
        id: i32,
    ) -> bool {
        return self.chosen.contains(&id) || self.range().contains(&id);
    }

    /// The selected graphs in the order of the page.
    pub fn selected(&self) -> Vec<i32> {
        let mut selected: Vec<i32> = Vec::new();
        for id in &self.order {
            if self.is_selected(*id) {
                selected.push(*id);
            }
        }
        return selected;
    }

    /// Selects exactly these graphs.
    pub fn replace(
        &mut self,
        ids: HashSet<i32>,
    ) {
        self.chosen = ids;
        self.anchor = None;
    }

    /// Selects nothing.
    /// The current graph stays.
    pub fn clear(&mut self) {
        self.replace(HashSet::new());
    }

    /// Adds one graph.
    pub fn select(
        &mut self,
        id: i32,
    ) {
        self.end_range();
        self.chosen.insert(id);
    }

    /// Adds one graph,
    /// or takes it out when it is selected.
    pub fn toggle(
        &mut self,
        id: i32,
    ) {
        self.end_range();
        // `insert` answers `false` when the set already had it.
        if !self.chosen.insert(id) {
            self.chosen.remove(&id);
        }
    }

    /// Moves the keyboard to a graph.
    /// An open range follows.
    pub fn set_current(
        &mut self,
        id: i32,
    ) {
        self.current = Some(id);
    }

    /// Whether a range is open.
    pub fn has_range(&self) -> bool {
        return self.anchor.is_some();
    }

    /// Starts a range at a graph.
    pub fn begin_range(
        &mut self,
        id: i32,
    ) {
        self.anchor = Some(id);
    }

    /// Closes the range.
    /// What it reached stays selected.
    pub fn end_range(&mut self) {
        let reached: Vec<i32> = self.range().to_vec();
        self.chosen.extend(reached);
        self.anchor = None;
    }
}

/// The controls of this file,
/// compiled only for a test run.
#[cfg(test)]
#[path = "selection_tests.rs"]
mod tests;
