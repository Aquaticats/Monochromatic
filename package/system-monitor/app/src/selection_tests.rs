//! What:
//!     The controls of `selection.rs`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! describe('Selection', () => { ... });
//! ```

/// Everything of the file under test;
/// `super` is that file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as underTest from './selection.ts';
/// ```
use super::*;

/// A selection of five graphs on the page.
fn five() -> Selection {
    let mut selection: Selection = Selection::default();
    selection.set_order(vec![10, 11, 12, 13, 14]);
    return selection;
}

/// The first graph is where the keyboard starts,
/// and nothing is selected.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a new page has nothing selected', () => ...);
/// ```
#[test]
fn a_new_page_has_nothing_selected() {
    let selection: Selection = five();
    assert_eq!(selection.current(), Some(10));
    assert!(selection.selected().is_empty());
    assert_eq!(Selection::default().current_position(), None);
}

/// A range runs from its start to the current graph,
/// in either direction,
/// and follows when that one moves.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a range follows the current graph', () => ...);
/// ```
#[test]
fn a_range_follows_the_current_graph() {
    let mut selection: Selection = five();
    selection.begin_range(12);
    selection.set_current(14);
    assert_eq!(selection.selected(), [12, 13, 14]);
    selection.set_current(11);
    assert_eq!(selection.selected(), [11, 12]);
    // Back at its start it holds nothing by itself.
    selection.set_current(12);
    assert!(selection.selected().is_empty());
}

/// What a closed range reached stays selected.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a closed range stays', () => ...);
/// ```
#[test]
fn a_closed_range_stays() {
    let mut selection: Selection = five();
    selection.begin_range(10);
    selection.set_current(11);
    selection.end_range();
    selection.set_current(14);
    assert_eq!(selection.selected(), [10, 11]);
    assert!(!selection.has_range());
}

/// Switching a graph twice leaves it as it was.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a graph changes sides', () => ...);
/// ```
#[test]
fn a_graph_changes_sides() {
    let mut selection: Selection = five();
    selection.toggle(13);
    selection.toggle(11);
    assert_eq!(selection.selected(), [11, 13]);
    selection.toggle(13);
    assert_eq!(selection.selected(), [11]);
    assert!(selection.is_selected(11));
    selection.clear();
    assert!(selection.selected().is_empty());
}

/// A graph that leaves the page is no longer selected,
/// and its neighbour takes the keyboard.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a graph that goes hands over the keyboard', () => ...);
/// ```
#[test]
fn a_graph_that_goes_hands_over_the_keyboard() {
    let mut selection: Selection = five();
    selection.select(12);
    selection.select(14);
    selection.set_current(12);
    selection.set_order(vec![10, 11, 13, 14]);
    assert_eq!(selection.selected(), [14]);
    assert_eq!(selection.current(), Some(13));
    selection.set_current(14);
    selection.set_order(vec![10]);
    assert_eq!(selection.current(), Some(10));
    selection.set_order(Vec::new());
    assert_eq!(selection.current(), None);
}
