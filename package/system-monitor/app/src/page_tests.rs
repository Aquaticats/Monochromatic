//! What:
//!     The controls of `page.rs`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! describe('Page', () => { ... });
//! ```

/// Everything of the file under test;
/// `super` is that file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as underTest from './page.ts';
/// ```
use super::*;
/// How wide a graph is at first.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { FIRST_WIDTH } from './arrangement.ts';
/// ```
use crate::arrangement::FIRST_WIDTH;
/// Lines and pages for tests.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { change, IN_A_ROW, line, orderOf, pageOf, pageWith } from './lines_for_tests.ts';
/// ```
use crate::lines_for_tests::{
    IN_A_ROW,
    about_graphs,
    change,
    line,
    names,
    order_of,
    page_of,
    page_with,
};
/// What was changed about one graph.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type GraphChanges } from './what_was_changed.ts';
/// ```
use crate::what_was_changed::GraphChanges;
/// What a number counts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type Unit } from '@monochromatic-dev/system-monitor';
/// ```
use monochromatic_system_monitor::Unit;

/// Makes the first graph wider.
fn widen(page: &mut Page) {
    change(page, |arrangement| arrangement.graphs[0].width += 1);
}

/// The width of the first graph.
fn width(page: &Page) -> u8 {
    return page.arrangement().graphs[0].width;
}

/// Each change can be taken back and made again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a change can be taken back and made again', () => ...);
/// ```
#[test]
fn a_change_can_be_taken_back_and_made_again() {
    let mut page: Page = page_of(2);
    assert!(!page.can_undo() && !page.can_redo());
    widen(&mut page);
    widen(&mut page);
    page.undo();
    assert_eq!(width(&page), FIRST_WIDTH + 1);
    page.undo();
    assert_eq!(width(&page), FIRST_WIDTH);
    assert!(!page.can_undo());
    // Going back further than the start does nothing.
    page.undo();
    page.redo();
    assert_eq!(width(&page), FIRST_WIDTH + 1);
    // A new change ends the way forward.
    widen(&mut page);
    assert!(!page.can_redo());
    page.redo();
    assert_eq!(width(&page), FIRST_WIDTH + 2);
}

/// A change that changes nothing is no step to take back.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a change of nothing is not remembered', () => ...);
/// ```
#[test]
fn a_change_of_nothing_is_not_remembered() {
    let mut page: Page = page_of(2);
    let before: u32 = page.version();
    change(&mut page, |_arrangement| {});
    assert!(!page.can_undo());
    assert_eq!(page.version(), before);
}

/// Only the last hundred changes are kept.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('old changes are forgotten', () => ...);
/// ```
#[test]
fn old_changes_are_forgotten() {
    let mut page: Page = page_of(1);
    for _ in 0..=STEPS_BACK {
        // The size goes up and down, so each time something changes.
        change(&mut page, |arrangement| arrangement.graphs[0].width ^= 1);
    }
    assert_eq!(page.before.len(), STEPS_BACK);
}

/// A disk that was found after a change is still there when the change is taken back.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a new line survives going back', () => ...);
/// ```
#[test]
fn a_new_line_survives_going_back() {
    let mut page: Page = page_of(1);
    widen(&mut page);
    page.learn(vec![line("late", "one", Unit::Celsius, 9)]);
    page.undo();
    assert_eq!(page.places().len(), 2);
    assert_eq!(width(&page), FIRST_WIDTH);
}

/// Starting over puts everything back,
/// and can be taken back itself.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('starting over can be taken back', () => ...);
/// ```
#[test]
fn starting_over_can_be_taken_back() {
    let mut page: Page = page_of(2);
    widen(&mut page);
    change(&mut page, |arrangement| {
        arrangement.graphs[1].is_hidden = true
    });
    page.start_over();
    assert_eq!((width(&page), page.places().len()), (FIRST_WIDTH, 2));
    page.undo();
    assert_eq!((width(&page), page.places().len()), (FIRST_WIDTH + 1, 1));
}

/// A graph whose disk is not plugged in takes no room,
/// and comes back with it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a graph without any line takes no room', () => ...);
/// ```
#[test]
fn a_graph_without_any_line_takes_no_room() {
    let mut page: Page = page_with(Vec::new());
    let mut saved: Page = page_of(2);
    change(&mut saved, |arrangement| arrangement.graphs[0].width = 7);
    page.use_changes(saved.changes());
    assert!(page.places().is_empty());
    page.learn(vec![line("chip 0", "one", Unit::Celsius, 0)]);
    assert_eq!(order_of(&page), [0]);
    assert_eq!(page.places()[0].width, 7);
    assert!(page.lines_of(1).is_empty());
    assert!(page.lines_of(99).is_empty());
}

/// Where a graph stands is told in dots.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a graph stands somewhere', () => ...);
/// ```
#[test]
fn a_graph_stands_somewhere() {
    let page: Page = page_of(IN_A_ROW + 1);
    let area: Area = page
        .area_of(IN_A_ROW as i32)
        .expect("the first graph of the second row");
    assert_eq!(
        (area.x, area.y, area.width, area.height),
        (8.0, 108.0, 192.0, 92.0)
    );
    assert_eq!(page.area_of(99), None);
}

/// Graphs of the settings file are put in place like a change of the person,
/// who can take it back;
/// the same graph stays the selected one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('graphs from the file take the place of the others', () => ...);
/// ```
#[test]
fn graphs_from_the_file_take_the_place_of_the_others() {
    let mut page: Page = page_of(3);
    page.selection.select(2);
    let mut changes: Changes = about_graphs(&[(
        "chip 1",
        GraphChanges {
            width: Some(5),
            ..GraphChanges::default()
        },
    )]);
    changes.order = names(&["chip 2", "chip 1"]);
    page.use_changes(changes);
    assert_eq!(order_of(&page), [2, 1, 0]);
    assert_eq!(page.selected(), [2]);
    assert_eq!(page.steps(), 0);
    page.undo();
    assert_eq!(order_of(&page), [0, 1, 2]);
    assert_eq!(page.steps(), 1);
}

/// The first graphs of all cannot be taken back,
/// because there was nothing before them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('nothing comes before the file', () => ...);
/// ```
#[test]
fn nothing_comes_before_the_file() {
    let mut page: Page = Page::default();
    page.use_changes(about_graphs(&[("chip 0#2", GraphChanges::default())]));
    page.learn(vec![line("chip 0", "one", Unit::Celsius, 0)]);
    assert_eq!(page.places().len(), 2);
    assert!(!page.can_undo());
}

/// Lines that the file does not name get their first graph.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a line the file does not name is on the page too', () => ...);
/// ```
#[test]
fn a_line_the_file_does_not_name_is_on_the_page_too() {
    let mut page: Page = page_of(3);
    page.use_changes(Changes {
        order: names(&["chip 2"]),
        ..Changes::default()
    });
    let keys: Vec<&String> = page
        .arrangement()
        .graphs
        .iter()
        .flat_map(|graph| return &graph.lines)
        .collect();
    assert_eq!(keys, ["chip 2/one", "chip 0/one", "chip 1/one"]);
}

/// Only what a person changed is kept for the next start.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('an untouched page keeps no graphs', () => ...);
/// ```
#[test]
fn only_what_was_changed_is_kept() {
    let mut page: Page = page_of(2);
    assert_eq!(page.changes(), Changes::default());
    widen(&mut page);
    let kept: Changes = page.changes();
    assert_eq!(
        (kept.graphs.len(), kept.graphs[0].1.width),
        (1, Some(FIRST_WIDTH + 1))
    );
    assert_eq!(page.steps(), 1);
    page.start_over();
    assert_eq!(page.changes(), Changes::default());
    assert_eq!(page.steps(), 2);
    page.learn(vec![line("chip 2", "one", Unit::Celsius, 2)]);
    assert_eq!(page.changes(), Changes::default());
    assert_eq!(page.steps(), 2);
}

/// A graph and its copy have the same lines in the file,
/// and still are two graphs with a name each.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('copies from the file have names of their own', () => ...);
/// ```
#[test]
fn copies_from_the_file_have_names_of_their_own() {
    let mut page: Page = page_of(1);
    page.use_changes(about_graphs(&[
        ("chip 0#2", GraphChanges::default()),
        ("chip 0#3", GraphChanges::default()),
    ]));
    let first: Vec<i32> = order_of(&page);
    assert_eq!(first, [0, 1, 2]);
    // Reading the same file again keeps them.
    page.use_changes(page.changes());
    assert_eq!(order_of(&page), first);
}

/// The message takes back what it says and nothing else.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a message takes back only its own change', () => ...);
/// ```
#[test]
fn a_message_takes_back_only_its_own_change() {
    let mut page: Page = page_of(4);
    page.select_all();
    page.put_selected_away();
    assert_eq!(page.message(), Some("4 graphs hidden"));
    page.take_the_message_back();
    assert_eq!(order_of(&page).len(), 4);
    // It was taken back, so there is nothing more to say.
    assert_eq!(page.message(), None);
    page.redo();
    assert_eq!(page.message(), None);
    page.undo();
    // Something else was done since, and that stays.
    page.put_selected_away();
    change(&mut page, |arrangement| arrangement.graphs[0].width = 7);
    assert_eq!(page.message(), None);
    page.take_the_message_back();
    assert_eq!(page.arrangement().graphs[0].width, 7);
}

/// A changed settings file is a change that can be taken back,
/// so an older message must not take that one back.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a changed file outdates a message', () => ...);
/// ```
#[test]
fn a_changed_file_outdates_a_message() {
    let mut page: Page = page_of(3);
    page.select_all();
    page.put_selected_away();
    let steps: u32 = page.steps();
    let mut from_the_file: Changes = page.changes();
    from_the_file.hidden.remove(0);
    page.use_changes(from_the_file);
    // The number of steps does not tell the two apart.
    assert_eq!(page.steps(), steps);
    assert_eq!(page.message(), None);
}

/// Hidden graphs and removed copies are not the same.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a message says what became of the graphs', () => ...);
/// ```
#[test]
fn a_message_says_what_became_of_the_graphs() {
    let mut page: Page = page_of(1);
    page.select_all();
    page.duplicate_selected();
    page.put_selected_away();
    // One graph is called by its title, so the message for the next one is another one.
    let title: String = line("chip 0", "one", Unit::Celsius, 0).first_graph.title;
    assert_eq!(
        page.message(),
        Some(format!("Copy of {title} removed").as_str())
    );
    page.duplicate_selected();
    page.select_all();
    page.put_selected_away();
    assert_eq!(page.message(), Some(format!("{title} hidden").as_str()));
    // What was let go of is still there to undo.
    page.forget_the_message();
    assert_eq!(page.message(), None);
    assert!(page.can_undo());
    page.start_over();
    assert_eq!(page.message(), Some("Layout reset"));
    // The graph is there again, and so is a copy of it: one of the two is only hidden.
    page.select_all();
    page.duplicate_selected();
    page.select_all();
    page.put_selected_away();
    assert_eq!(page.message(), Some("1 graph hidden, 1 copy removed"));
}

/// A graph that starts hidden is not on the page,
/// can be brought back,
/// and hides again when the layout is reset.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a graph can start hidden', () => ...);
/// ```
#[test]
fn a_graph_can_start_hidden() {
    let mut rare: monochromatic_system_monitor::Line = line("chip rare", "one", Unit::Celsius, 9);
    rare.first_graph.starts_hidden = true;
    let mut page: Page = page_with(vec![line("chip 0", "one", Unit::Celsius, 0), rare]);
    assert_eq!(order_of(&page).len(), 1);
    assert_eq!(page.hidden().len(), 1);
    // That is how it is at first, so there is nothing to reset.
    assert!(page.is_as_at_first());
    page.bring_back(&page.hidden());
    assert_eq!(order_of(&page).len(), 2);
    assert!(!page.is_as_at_first());
    page.start_over();
    assert_eq!(page.hidden().len(), 1);
}

/// Copying a name changes nothing,
/// so its message must not take back what was done before.
#[test]
fn a_message_about_no_change_takes_nothing_back() {
    let mut page: Page = page_of(3);
    widen(&mut page);
    page.select_all();
    page.tell_about_copied_names();
    assert_eq!(page.message(), Some("Copied 3 names"));
    assert!(!page.can_take_the_message_back());
    let number: u32 = page.message_number();
    page.take_the_message_back();
    assert_eq!(width(&page), FIRST_WIDTH + 1);
    // The same words once more are another message, which stays for its full time again.
    page.tell_about_copied_names();
    assert_ne!(page.message_number(), number);
    // Any change outdates it.
    page.undo();
    assert_eq!(page.message(), None);
    page.selection.clear();
    page.selection.select(1);
    page.tell_about_copied_names();
    assert_eq!(page.message(), Some("Copied \"chip 1\""));
    // A message about a change can be taken back as before.
    page.put_selected_away();
    assert!(page.can_take_the_message_back());
    page.take_the_message_back();
    assert_eq!(page.places().len(), 3);
}

#[test]
fn nothing_selected_is_nothing_copied() {
    let mut page: Page = page_of(2);
    page.tell_about_copied_names();
    assert_eq!(page.message(), None);
    assert!(page.names_of_selected().is_empty());
}
