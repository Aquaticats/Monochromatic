//! What:
//!     The controls of `what_the_menu_does.rs`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! describe('choices', () => { ... });
//! ```

/// Everything of the file under test;
/// `super` is that file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as underTest from './what_the_menu_does.ts';
/// ```
use super::*;
/// Lines and pages for tests.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { line, orderOf, pageOf, pageWith, wholeThread } from './lines_for_tests.ts';
/// ```
use crate::lines_for_tests::{
    line,
    order_of,
    page_of,
    page_with,
    whole_thread,
};
/// What a number counts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type Unit } from '@monochromatic-dev/system-monitor';
/// ```
use monochromatic_system_monitor::Unit;

/// With nothing selected nothing can be done.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('nothing selected means no choices', () => ...);
/// ```
#[test]
fn nothing_selected_means_no_choices() {
    let choices: Choices = page_of(2).choices();
    assert_eq!(choices.count, 0);
    assert_eq!(choices.why_not_merge.as_deref(), Some("select two or more"));
    assert_eq!(choices.why_not_stack.as_deref(), Some("select a graph"));
    assert_eq!(choices.why_no_total.as_deref(), Some("select a graph"));
    assert!(!choices.is_stacked && !choices.is_total && !choices.has_common_span);
    assert_eq!((choices.pieces, choices.width, choices.height), (0, 0, 0));
}

/// The menu shows what the selected graphs share.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('the menu shows what graphs share', () => ...);
/// ```
#[test]
fn the_menu_shows_what_graphs_share() {
    let mut page: Page = page_of(3);
    page.select_all();
    assert!(page.choices().has_common_span);
    page.resize_selected(Some(5), None);
    page.set_span_of_selected(Some(60));
    let same: Choices = page.choices();
    assert_eq!((same.width, same.height, same.span), (5, 1, Some(60)));
    assert!(!same.has_common_span);
    page.select_only(0);
    page.resize_selected(None, Some(3));
    page.set_span_of_selected(None);
    page.select_all();
    let different: Choices = page.choices();
    assert_eq!(
        (different.width, different.height, different.span),
        (5, 0, None)
    );
    assert!(!different.has_common_span);
}

/// Merged graphs are selected as one,
/// and the pieces are selected when it is taken apart.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('merging and taking apart keep the selection', () => ...);
/// ```
#[test]
fn merging_and_taking_apart_keep_the_selection() {
    let mut page: Page = page_with((0..3).flat_map(whole_thread).collect());
    page.select_all();
    assert_eq!(page.choices().why_not_merge, None);
    page.merge_selected();
    assert_eq!(page.selected(), order_of(&page));
    assert_eq!((page.places().len(), page.choices().pieces), (1, 3));
    page.take_selected_apart();
    assert_eq!((page.places().len(), page.selected().len()), (3, 3));
    assert_eq!(page.choices().pieces, 6);
}

/// Graphs that do not belong on one scale stay as they are.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('what does not fit is not merged', () => ...);
/// ```
#[test]
fn what_does_not_fit_is_not_merged() {
    let mut page: Page = page_with(vec![
        line("heat", "one", Unit::Celsius, 0),
        line("fan", "one", Unit::TurnsPerMinute, 1),
    ]);
    page.select_all();
    page.merge_selected();
    assert_eq!(page.places().len(), 2);
    assert!(!page.can_undo());
}

/// Only graphs whose lines add up are stacked,
/// also when others are selected too.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('only what adds up is stacked', () => ...);
/// ```
#[test]
fn only_what_adds_up_is_stacked() {
    let mut lines = whole_thread(0);
    lines.push(line("heat", "one", Unit::Celsius, 5_000));
    lines.push(line("heat", "two", Unit::Celsius, 5_000));
    let mut page: Page = page_with(lines);
    page.select_all();
    assert!(page.choices().why_not_stack.is_none() && page.choices().is_stacked);
    page.stack_selected(false);
    assert!(!page.choices().is_stacked);
    page.stack_selected(true);
    let stacked: Vec<bool> = page
        .arrangement()
        .graphs
        .iter()
        .map(|graph| return graph.is_stacked)
        .collect();
    assert_eq!(stacked, [true, false]);
}

/// Hidden graphs are listed and come back selected.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('hidden graphs come back selected', () => ...);
/// ```
#[test]
fn hidden_graphs_come_back_selected() {
    let mut page: Page = page_of(4);
    page.select_all();
    page.put_selected_away();
    assert_eq!(page.hidden(), [0, 1, 2, 3]);
    page.bring_back(&[1, 2]);
    assert_eq!((order_of(&page), page.selected()), (vec![1, 2], vec![1, 2]));
    assert_eq!(page.hidden(), [0, 3]);
    page.bring_back(&[]);
    assert!(page.selected().is_empty());
}

/// A total replaces the lines of each selected graph by one,
/// and the lines come back when it is switched off.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a total is on request and can be taken back', () => ...);
/// ```
#[test]
fn a_total_is_on_request_and_can_be_taken_back() {
    let mut page: Page = page_with((0..3).flat_map(whole_thread).collect());
    page.select_all();
    assert!(page.choices().why_no_total.is_none() && !page.choices().is_total);
    page.show_total_of_selected(true);
    assert!(page.choices().is_total);
    let totals = |now: &Page| -> Vec<bool> {
        return now
            .arrangement()
            .graphs
            .iter()
            .map(|graph| return graph.is_total)
            .collect();
    };
    assert_eq!(totals(&page), [true; 3]);
    // Totals first and then a merge give one line for each thread.
    page.merge_selected();
    assert!(!page.choices().is_total);
    assert_eq!(page.arrangement().graphs[0].merged.len(), 3);
    page.undo();
    assert_eq!(totals(&page), [true; 3]);
    page.select_all();
    page.show_total_of_selected(false);
    assert_eq!(totals(&page), [false; 3]);
}

/// One line is all there is in a graph that shows its total,
/// so there is nothing to stack until the lines are back.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a total cannot be stacked and says why', () => ...);
/// ```
#[test]
fn a_total_cannot_be_stacked_and_says_why() {
    let mut page: Page = page_with(whole_thread(0));
    page.select_all();
    page.show_total_of_selected(true);
    assert_eq!(
        page.choices().why_not_stack.as_deref(),
        Some("only one line")
    );
    // The total itself can still be switched off.
    assert_eq!(page.choices().why_no_total, None);
}

/// Temperatures have no total,
/// and the menu says so instead of only greying out.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('what has no total says why', () => ...);
/// ```
#[test]
fn what_has_no_total_says_why() {
    let mut page: Page = page_with(vec![
        line("heat", "one", Unit::Celsius, 0),
        line("heat", "two", Unit::Celsius, 0),
    ]);
    page.select_all();
    assert_eq!(
        page.choices().why_no_total.as_deref(),
        Some("temperatures don't add up")
    );
    page.show_total_of_selected(true);
    assert!(!page.arrangement().graphs[0].is_total);
    assert!(!page.can_undo());
}

/// The copies are selected instead of the originals,
/// and one step back takes all of them away.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('copies are selected and go in one step', () => ...);
/// ```
#[test]
fn copies_are_selected_and_go_in_one_step() {
    let mut page: Page = page_of(3);
    page.select_these(&[0, 2]);
    page.duplicate_selected();
    assert_eq!(order_of(&page), [0, 3, 1, 2, 4]);
    assert_eq!((page.selected(), page.current()), (vec![3, 4], Some(3)));
    assert_eq!(page.choices().spare, 2);
    page.undo();
    assert_eq!(order_of(&page), [0, 1, 2]);
    assert!(!page.can_undo());
}

/// As in Dolphin,
/// duplicating nothing asks what to duplicate,
/// and duplicating something ends that.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('duplicating nothing starts selecting', () => ...);
/// ```
#[test]
fn duplicating_nothing_starts_selecting() {
    let mut page: Page = page_of(2);
    page.duplicate_selected();
    assert!(page.is_selecting() && !page.can_undo());
    page.duplicate_selected();
    assert!(page.is_selecting());
    page.select_only(1);
    page.duplicate_selected();
    assert!(!page.is_selecting());
    assert_eq!(page.places().len(), 3);
}

/// A copy is gone after Delete,
/// and the last graph with its lines can be brought back.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('copies do not pile up', () => ...);
/// ```
#[test]
fn copies_do_not_pile_up_among_the_hidden_graphs() {
    let mut page: Page = page_of(1);
    page.select_all();
    page.duplicate_selected();
    page.put_selected_away();
    assert_eq!((order_of(&page), page.hidden()), (vec![0], vec![]));
    page.undo();
    page.select_all();
    assert_eq!((page.choices().count, page.choices().spare), (2, 1));
    page.put_selected_away();
    assert!(page.places().is_empty());
    assert_eq!(page.hidden().len(), 1);
}

/// A graph and its copy can be merged,
/// and their sum is refused with the reason.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a graph merged with its copy has no total', () => ...);
/// ```
#[test]
fn a_graph_merged_with_its_copy_has_no_total() {
    let mut page: Page = page_with(whole_thread(0));
    page.select_all();
    page.duplicate_selected();
    page.select_all();
    page.merge_selected();
    let choices: Choices = page.choices();
    assert_eq!(page.arrangement().graphs[0].keys().len(), 4);
    assert!(!page.arrangement().graphs[0].is_stacked);
    for reason in [choices.why_not_stack, choices.why_no_total] {
        assert_eq!(reason.as_deref(), Some("has the same line twice"));
    }
    page.take_selected_apart();
    assert_eq!(page.places().len(), 2);
}
