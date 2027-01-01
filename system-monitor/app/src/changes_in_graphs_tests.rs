//! What:
//!     The controls of `changes_in_graphs.rs`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! describe('changesIn', () => { ... });
//! ```

/// Everything of the file under test;
/// `super` is that file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as underTest from './changes_in_graphs.ts';
/// ```
use super::*;
/// Builds the page from changes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { graphsFrom } from './graphs_from_changes.ts';
/// ```
use crate::graphs_from_changes::graphs_from;
/// Lines and graphs for tests.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { about_graphs, known, line, names } from './lines_for_tests.ts';
/// ```
use crate::lines_for_tests::{
    about_graphs,
    known,
    line,
    names,
};
/// What a number counts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type Unit } from '@monochromatic-dev/system-monitor';
/// ```
use monochromatic_system_monitor::Unit;

/// Four chips with one sensor each,
/// and one with two.
fn chips() -> KnownLines {
    return known(vec![
        line("a", "one", Unit::Celsius, 1),
        line("b", "one", Unit::Celsius, 2),
        line("c", "one", Unit::Celsius, 3),
        line("d", "one", Unit::Celsius, 4),
        line("two", "one", Unit::Celsius, 5),
        line("two", "other", Unit::Celsius, 5),
    ]);
}

/// Only an order.
fn ordered(all: &[&str]) -> Changes {
    return Changes {
        order: names(all),
        ..Changes::default()
    };
}

/// What is kept of these changes after they were followed.
fn kept(changes: &Changes) -> Changes {
    let lines: KnownLines = chips();
    return changes_in(&graphs_from(changes, &lines), changes, &lines);
}

#[test]
fn nothing_changed_is_nothing_kept() {
    let lines: KnownLines = chips();
    let first: Vec<Graph> = graphs_from(&Changes::default(), &lines);
    assert_eq!(
        changes_in(&first, &Changes::default(), &lines),
        Changes::default()
    );
}

/// The fewer names,
/// the more graphs follow a better first arrangement later.
#[test]
fn as_few_names_as_possible_say_the_order() {
    let lines: KnownLines = chips();
    for (moved, needed) in [
        (vec!["d"], vec!["d"]),
        (vec!["b"], vec!["b"]),
        (vec!["a", "c"], vec!["a", "c"]),
        // These are where they would be without being named.
        (vec!["a", "b"], vec![]),
        (vec!["b", "c", "d", "two", "a"], vec!["b", "c", "d", "two"]),
    ] {
        let page: Vec<Graph> = graphs_from(&ordered(&moved), &lines);
        let found: Changes = changes_in(&page, &Changes::default(), &lines);
        assert_eq!(found.order, names(&needed), "{moved:?}");
        assert_eq!(graphs_from(&found, &lines), page, "{moved:?}");
    }
}

#[test]
fn what_a_person_wrote_on_purpose_stays() {
    // All of this is as at the first start.
    let mut changes: Changes = ordered(&["a", "b"]);
    changes.graphs = about_graphs(&[(
        "c",
        GraphChanges {
            width: Some(FIRST_WIDTH),
            height: Some(FIRST_HEIGHT),
            is_stacked: Some(false),
            is_total: Some(false),
            ..GraphChanges::default()
        },
    )])
    .graphs;
    assert_eq!(kept(&changes), changes);
    // The list is no longer true once the page is another one.
    let lines: KnownLines = chips();
    let mut page: Vec<Graph> = graphs_from(&changes, &lines);
    page.swap(0, 1);
    assert_eq!(changes_in(&page, &changes, &lines).order, ["b"]);
}

/// A disk that is not plugged in,
/// with everything that can be said about it.
#[test]
fn what_is_said_about_a_graph_waits_for_it() {
    let wide: GraphChanges = GraphChanges {
        width: Some(7),
        ..GraphChanges::default()
    };
    let mut changes: Changes = about_graphs(&[
        ("disk", wide.clone()),
        ("disk#2", wide.clone()),
        ("a", wide.clone()),
        (
            "other disk",
            GraphChanges {
                is_split: true,
                ..GraphChanges::default()
            },
        ),
        ("two/one", wide.clone()),
        (
            "merged/1",
            GraphChanges {
                made_of: names(&["third disk", "fourth disk"]),
                ..GraphChanges::default()
            },
        ),
    ]);
    changes.order = names(&["disk", "d"]);
    changes.hidden = names(&["disk#2", "b", "third disk"]);
    changes.shown = names(&["rare"]);
    assert_eq!(kept(&changes), changes);
    // Before any line was found, everything waits.
    let nothing: KnownLines = KnownLines::default();
    assert_eq!(
        changes_in(&graphs_from(&changes, &nothing), &changes, &nothing),
        changes
    );
}

#[test]
fn a_change_that_was_undone_is_gone() {
    let lines: KnownLines = chips();
    let mut before: Changes = about_graphs(&[
        (
            "two",
            GraphChanges {
                width: Some(7),
                ..GraphChanges::default()
            },
        ),
        ("a#2", GraphChanges::default()),
    ]);
    before.hidden = names(&["b"]);
    let mut page: Vec<Graph> = graphs_from(&before, &lines);
    assert_eq!(page[1].name, "a#2");
    page.remove(1);
    for one in &mut page {
        one.width = FIRST_WIDTH;
        one.is_hidden = false;
    }
    assert_eq!(changes_in(&page, &before, &lines), Changes::default());
}

#[test]
fn a_graph_that_starts_hidden_is_named_when_it_is_shown() {
    let mut rare = line("rare", "one", Unit::Celsius, 9);
    rare.first_graph.starts_hidden = true;
    let lines: KnownLines = known(vec![rare]);
    let mut page: Vec<Graph> = graphs_from(&Changes::default(), &lines);
    assert!(page[0].is_hidden);
    assert_eq!(
        changes_in(&page, &Changes::default(), &lines),
        Changes::default()
    );
    page[0].is_hidden = false;
    let found: Changes = changes_in(&page, &Changes::default(), &lines);
    assert_eq!((found.shown.len(), found.hidden.len()), (1, 0));
    assert_eq!(graphs_from(&found, &lines), page);
}

/// Whoever wrote the file finds everything where they left it.
#[test]
fn names_stay_in_the_order_they_were_written_in() {
    let wide: GraphChanges = GraphChanges {
        width: Some(7),
        ..GraphChanges::default()
    };
    let mut changes: Changes = about_graphs(&[("d", wide.clone()), ("a", wide.clone())]);
    changes.hidden = names(&["c", "b"]);
    assert_eq!(kept(&changes), changes);
    let lines: KnownLines = chips();
    let mut page: Vec<Graph> = graphs_from(&changes, &lines);
    page[1].width = 7;
    page[0].is_hidden = true;
    let found: Changes = changes_in(&page, &changes, &lines);
    assert_eq!(found.hidden, ["c", "b", "a"]);
    let order: Vec<&String> = found.graphs.iter().map(|one| return &one.0).collect();
    assert_eq!(order, ["d", "a", "b"]);
}
