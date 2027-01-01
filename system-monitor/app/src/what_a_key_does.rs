//! What:
//!     Everything the keyboard does on the page.
//! Why:
//!     All that a pointer can do has to work without one.
//!     Moving around and selecting are Dolphin's
//!     (`KItemListController::keyPressEvent` of commit 71e180d,
//!     read on 2026-12-25 and written anew here):
//!     arrows move and select,
//!     with Shift they reach,
//!     with Control they only move,
//!     and the space bar turns selecting on and off.
//!     Moving,
//!     resizing and merging graphs have keys of this program's own.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export const pressKey = ({ page, key, held }: Args): boolean => ...;
//! ```

/// All graphs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type Arrangement, WHOLE_PAGE } from './arrangement.ts';
/// ```
use crate::arrangement::{
    Arrangement,
    WHOLE_PAGE,
};
/// Changing graphs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { moveTo, resize } from './arranging.ts';
/// ```
use crate::arranging::{
    move_to,
    resize,
};
/// The page and the keys held down.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type Held, type Page } from './page.ts';
/// ```
use crate::page::{
    Held,
    Page,
};
/// Where a graph stands.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type Placed } from './placing.ts';
/// ```
use crate::placing::Placed;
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

/// The keys the page listens to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Key {
    /// The left arrow.
    Left,
    /// The right arrow.
    Right,
    /// The up arrow.
    Up,
    /// The down arrow.
    Down,
    /// To the first graph.
    Home,
    /// To the last graph.
    End,
    /// A window's height up.
    PageUp,
    /// A window's height down.
    PageDown,
    /// The space bar.
    Space,
    /// Enter.
    Enter,
    /// Escape.
    Escape,
    /// Delete.
    Delete,
    /// The letter A.
    A,
    /// The letter D.
    D,
    /// The letter M.
    M,
    /// The letter Y.
    Y,
    /// The letter Z.
    Z,
}

/// What the keyboard does to the page.
impl Page {
    /// What:
    ///     A key goes down.
    ///     The answer says whether it meant anything here.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// pressKey({ key, held }: Args): boolean
    /// ```
    pub fn press_key(
        &mut self,
        key: Key,
        held: Held,
    ) -> bool {
        if held.alt {
            return self.press_with_alt(key, held);
        }
        match key {
            Key::Space if !held.control => self.switch_selecting(),
            Key::Space => self.switch_the_current_one(),
            Key::Enter if self.is_selecting => self.switch_the_current_one(),
            Key::Escape => return self.step_out(),
            Key::Delete => self.put_selected_away(),
            Key::A if held.control && held.shift => self.select_the_others(),
            Key::A if held.control => self.select_all(),
            Key::D if held.control && !held.shift => self.duplicate_selected(),
            Key::M if held.control && held.shift => self.take_selected_apart(),
            Key::M if held.control => self.merge_selected(),
            Key::Z if held.control && held.shift => self.redo(),
            Key::Z if held.control => self.undo(),
            Key::Y if held.control => self.redo(),
            Key::Enter | Key::A | Key::D | Key::M | Key::Y | Key::Z => return false,
            _ => self.walk(key, held),
        }
        return true;
    }

    /// What:
    ///     Escape ends the innermost thing:
    ///     a drag,
    ///     then selecting,
    ///     then the selection.
    fn step_out(&mut self) -> bool {
        if self.give_up() {
            return true;
        }
        if self.is_selecting {
            self.is_selecting = false;
            return true;
        }
        let had_any: bool = !self.selected().is_empty();
        self.selection.clear();
        return had_any;
    }

    /// Adds the current graph to the selection or takes it out.
    fn switch_the_current_one(&mut self) {
        if let Some(id) = self.selection.current() {
            self.selection.toggle(id);
            self.selection.begin_range(id);
        }
    }

    /// Selects every graph on the page.
    pub fn select_all(&mut self) {
        let all: Vec<i32> = self.selection.order().to_vec();
        self.selection.replace(all.into_iter().collect());
    }

    /// Selects what is not selected,
    /// and nothing else.
    pub fn select_the_others(&mut self) {
        let mut others: HashSet<i32> = HashSet::new();
        for id in self.selection.order() {
            if !self.selection.is_selected(*id) {
                others.insert(*id);
            }
        }
        self.selection.replace(others);
    }

    /// Moves the keyboard to another graph.
    fn walk(
        &mut self,
        key: Key,
        held: Held,
    ) {
        let Some(from) = self.selection.current_position() else {
            return;
        };
        let last: usize = self.places().len() - 1;
        let to: usize = match key {
            Key::Home => 0,
            Key::End => last,
            // `saturating_sub` stops at the first graph.
            Key::Left => from.saturating_sub(1),
            Key::Right => (from + 1).min(last),
            Key::Up => self.in_the_row_above(from, 1),
            Key::Down => self.in_the_row_below(from, 1),
            Key::PageUp => self.in_the_row_above(from, WINDOW_IN_TWELFTHS),
            _ => self.in_the_row_below(from, WINDOW_IN_TWELFTHS),
        };
        let id: i32 = self.places()[to].id;
        // The only graph there is gets selected even though the keyboard does not move.
        let only_moves: bool = held.control || (self.is_selecting && !held.shift);
        if held.shift && !self.selection.has_range() {
            let start: i32 = self.places()[from].id;
            self.selection.begin_range(start);
        }
        if only_moves {
            self.selection.end_range();
        }
        self.selection.set_current(id);
        if !held.shift && !only_moves {
            self.selection.clear();
            self.selection.select(id);
        }
        if !held.shift {
            self.selection.begin_range(id);
        }
    }

    /// What:
    ///     The graph above this one,
    ///     at least so many twelfths of the page higher,
    ///     whose left edge is closest.
    ///     Without such a row it is the graph itself.
    fn in_the_row_above(
        &self,
        from: usize,
        twelfths: u32,
    ) -> usize {
        let start: Placed = self.places()[from];
        // The nearest row that is far enough, or else the first one.
        let mut row: Option<u32> = None;
        for placed in self.places() {
            let is_far_enough: bool = placed.top + twelfths <= start.top;
            // Rows come from the top down, so the last one that is far enough is the nearest.
            if is_far_enough || (row.is_none() && placed.top < start.top) {
                row = Some(placed.top);
            }
        }
        return self.closest_in(row, start, from);
    }

    /// The same for the rows below.
    fn in_the_row_below(
        &self,
        from: usize,
        twelfths: u32,
    ) -> usize {
        let start: Placed = self.places()[from];
        let mut row: Option<u32> = None;
        for placed in self.places() {
            if placed.top <= start.top {
                continue;
            }
            row = Some(placed.top);
            // The first row that is far enough is the nearest, and without one the last row stays.
            if placed.top >= start.top + twelfths.max(start.height) {
                break;
            }
        }
        return self.closest_in(row, start, from);
    }

    /// The graph of a row whose left edge is closest to another graph's.
    fn closest_in(
        &self,
        row: Option<u32>,
        start: Placed,
        otherwise: usize,
    ) -> usize {
        let mut closest: usize = otherwise;
        let mut least: u32 = u32::MAX;
        for (position, placed) in self.places().iter().enumerate() {
            // `abs_diff` is the distance between two numbers that cannot be negative.
            let distance: u32 = placed.left.abs_diff(start.left);
            if Some(placed.top) == row && distance < least {
                least = distance;
                closest = position;
            }
        }
        return closest;
    }

    /// What:
    ///     Alt and an arrow move the selected graphs by one place,
    ///     and with Shift they resize them by a twelfth of the page.
    fn press_with_alt(
        &mut self,
        key: Key,
        held: Held,
    ) -> bool {
        let ids: Vec<i32> = self.selected();
        if ids.is_empty() || !matches!(key, Key::Left | Key::Right | Key::Up | Key::Down) {
            return false;
        }
        if held.shift {
            self.resize_by_a_twelfth(key, &ids);
            return true;
        }
        let order: &[i32] = self.selection.order();
        let mut staying: Vec<i32> = Vec::new();
        // How many graphs that stay stand in front of the first one that moves.
        let mut in_front: usize = 0;
        for (position, id) in order.iter().enumerate() {
            if ids.contains(id) {
                continue;
            }
            staying.push(*id);
            if staying.len() == position + 1 {
                in_front = staying.len();
            }
        }
        let goes_forward: bool = matches!(key, Key::Left | Key::Up);
        if goes_forward && in_front == 0 {
            return true;
        }
        let target: usize = if goes_forward {
            in_front - 1
        } else {
            in_front + 1
        };
        let before: Option<i32> = staying.get(target).copied();
        let old: Arrangement = self.arrangement.clone();
        move_to(&mut self.arrangement, &ids, before);
        self.remember(old);
        return true;
    }

    /// Makes the selected graphs wider,
    /// narrower,
    /// higher or lower.
    fn resize_by_a_twelfth(
        &mut self,
        key: Key,
        ids: &[i32],
    ) {
        let old: Arrangement = self.arrangement.clone();
        for graph in &old.graphs {
            if !ids.contains(&graph.id) {
                continue;
            }
            let (width, height): (u8, u8) = (graph.width, graph.height);
            let (wide, high): (u8, u8) = match key {
                Key::Left => (width.saturating_sub(1), height),
                Key::Right => (width + 1, height),
                Key::Up => (width, height.saturating_sub(1)),
                _ => (width, height + 1),
            };
            // `resize` keeps both between a twelfth and the whole page.
            resize(&mut self.arrangement, &[graph.id], Some(wide), Some(high));
        }
        self.remember(old);
    }
}

/// A window's height in twelfths of the page.
/// `as` turns the small number into a larger one,
/// which `From` cannot do in a constant.
const WINDOW_IN_TWELFTHS: u32 = WHOLE_PAGE as u32;

/// The controls of this file,
/// compiled only for a test run.
#[cfg(test)]
#[path = "what_a_key_does_tests.rs"]
mod tests;
