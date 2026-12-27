//! What:
//!     The changes a person makes to graphs that stay what they are:
//!     stacking,
//!     resizing,
//!     moving,
//!     hiding and giving them a time span of their own.
//! Why:
//!     Every change takes a list of graphs,
//!     because a person can select several and change them together.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export const resize = ({ arrangement, ids, width, height }: Args): void => ...;
//! export const moveTo = ({ arrangement, ids, before }: Args): void => ...;
//! ```

/// The graphs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type Arrangement, type Graph, WHOLE_PAGE } from './arrangement.ts';
/// ```
use crate::arrangement::{
    Arrangement,
    Graph,
    WHOLE_PAGE,
};

/// What:
///     The graphs with these names,
///     ready to be changed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const each = ({ arrangement, ids }: Args): Graph[] => ...;
/// ```
fn each<'a>(
    arrangement: &'a mut Arrangement,
    ids: &[i32],
) -> Vec<&'a mut Graph> {
    let mut graphs: Vec<&mut Graph> = Vec::new();
    for graph in &mut arrangement.graphs {
        if ids.contains(&graph.id) {
            graphs.push(graph);
        }
    }
    return graphs;
}

/// Draws the lines of these graphs on top of each other,
/// or beside each other.
pub fn stack(
    arrangement: &mut Arrangement,
    ids: &[i32],
    is_stacked: bool,
) {
    for graph in each(arrangement, ids) {
        graph.is_stacked = is_stacked;
    }
}

/// Shows one line with their sum in place of the lines of these graphs,
/// or the lines again.
pub fn show_total(
    arrangement: &mut Arrangement,
    ids: &[i32],
    is_total: bool,
) {
    for graph in each(arrangement, ids) {
        graph.is_total = is_total;
    }
}

/// What:
///     Gives these graphs a width,
///     a height or both,
///     in twelfths of the page.
pub fn resize(
    arrangement: &mut Arrangement,
    ids: &[i32],
    width: Option<u8>,
    height: Option<u8>,
) {
    for graph in each(arrangement, ids) {
        // `clamp` keeps a number between two others.
        graph.width = width.unwrap_or(graph.width).clamp(1, WHOLE_PAGE);
        graph.height = height.unwrap_or(graph.height).clamp(1, WHOLE_PAGE);
    }
}

/// Puts these graphs away or brings them back.
pub fn hide(
    arrangement: &mut Arrangement,
    ids: &[i32],
    is_hidden: bool,
) {
    for graph in each(arrangement, ids) {
        graph.is_hidden = is_hidden;
    }
}

/// Gives these graphs a time span of their own,
/// or with `None` the one of all others.
pub fn set_span(
    arrangement: &mut Arrangement,
    ids: &[i32],
    span: Option<u32>,
) {
    for graph in each(arrangement, ids) {
        graph.span = span;
    }
}

/// What:
///     Moves these graphs in front of another one,
///     or to the end when `before` is `None`.
///     They keep their order among each other.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const moveTo = ({ arrangement, ids, before }: Args): void => ...;
/// ```
pub fn move_to(
    arrangement: &mut Arrangement,
    ids: &[i32],
    before: Option<i32>,
) {
    let mut moving: Vec<Graph> = Vec::new();
    let mut staying: Vec<Graph> = Vec::new();
    // Where the moving graphs go among those that stay.
    let mut place: Option<usize> = None;
    let mut has_passed: bool = false;
    // `take` leaves an empty list behind, so the graphs can be moved into the new ones.
    for graph in std::mem::take(&mut arrangement.graphs) {
        has_passed |= Some(graph.id) == before;
        if ids.contains(&graph.id) {
            moving.push(graph);
            continue;
        }
        // A place in front of a graph that moves itself is the place in front of the next one that stays.
        if has_passed && place.is_none() {
            place = Some(staying.len());
        }
        staying.push(graph);
    }
    let position: usize = place.unwrap_or(staying.len());
    // `splice` puts a list into another one at a position.
    staying.splice(position..position, moving);
    arrangement.graphs = staying;
}

/// The controls of this file,
/// compiled only for a test run.
#[cfg(test)]
#[path = "arranging_tests.rs"]
mod tests;
