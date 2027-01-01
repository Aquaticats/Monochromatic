//! What:
//!     The controls of `graphs_from_changes.rs`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! describe('graphsFrom', () => { ... });
//! ```

/// Everything of the file under test;
/// `super` is that file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as underTest from './graphs_from_changes.ts';
/// ```
use super::*;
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

/// A fan,
/// a chip with two sensors and a disk.
fn some_lines() -> KnownLines {
    return known(vec![
        line("chip", "one", Unit::Celsius, 1),
        line("chip", "two", Unit::Celsius, 1),
        line("other", "one", Unit::Celsius, 2),
        line("disk", "read", Unit::BytesPerSecond, 3),
    ]);
}

/// The names of the graphs in their order.
fn order_of(graphs: &[Graph]) -> Vec<&str> {
    return graphs.iter().map(|one| return one.name.as_str()).collect();
}

/// A graph that is made of these.
fn made_of(parts: &[&str]) -> GraphChanges {
    return GraphChanges {
        made_of: names(parts),
        ..GraphChanges::default()
    };
}

#[test]
fn without_changes_it_is_the_first_start() {
    let page: Vec<Graph> = graphs_from(&Changes::default(), &some_lines());
    assert_eq!(order_of(&page), ["chip", "other", "disk"]);
    assert_eq!(page[0].lines, ["chip/one", "chip/two"]);
    assert_eq!((page[0].width, page[0].height), (FIRST_WIDTH, FIRST_HEIGHT));
}

#[test]
fn named_graphs_come_first_and_all_others_follow() {
    let changes: Changes = Changes {
        order: names(&["disk", "gone", "other"]),
        ..Changes::default()
    };
    let page: Vec<Graph> = graphs_from(&changes, &some_lines());
    // A disk that is not plugged in keeps its place without a line.
    assert_eq!(order_of(&page), ["disk", "gone", "other", "chip"]);
    assert!(page[1].lines.is_empty());
}

#[test]
fn everything_said_about_a_graph_is_so() {
    let mut changes: Changes = about_graphs(&[(
        "chip",
        GraphChanges {
            width: Some(5),
            height: Some(3),
            is_stacked: Some(true),
            is_total: Some(true),
            span: Some(60),
            ..GraphChanges::default()
        },
    )]);
    changes.hidden = names(&["chip"]);
    let chip: &Graph = &graphs_from(&changes, &some_lines())[0];
    assert_eq!((chip.width, chip.height, chip.span), (5, 3, Some(60)));
    assert!(chip.is_stacked && chip.is_total && chip.is_hidden);
}

#[test]
fn a_split_graph_has_a_graph_for_each_line() {
    let changes: Changes = about_graphs(&[
        (
            "chip",
            GraphChanges {
                is_split: true,
                ..GraphChanges::default()
            },
        ),
        (
            "chip/two",
            GraphChanges {
                width: Some(6),
                ..GraphChanges::default()
            },
        ),
    ]);
    let page: Vec<Graph> = graphs_from(&changes, &some_lines());
    assert_eq!(order_of(&page), ["chip/one", "chip/two", "other", "disk"]);
    assert_eq!(page[1].lines, ["chip/two"]);
    assert_eq!(page[1].width, 6);
}

/// One line of a graph can be called like the graph.
#[test]
fn a_line_can_have_the_name_of_its_graph() {
    let mut same = line("card", "one", Unit::Percent, 1);
    same.key = "card".to_string();
    let lines: KnownLines = known(vec![same, line("card", "two", Unit::Percent, 1)]);
    let split: Changes = about_graphs(&[(
        "card",
        GraphChanges {
            is_split: true,
            ..GraphChanges::default()
        },
    )]);
    let page: Vec<Graph> = graphs_from(&split, &lines);
    assert_eq!(page.len(), 2);
    assert_eq!(page[0].lines, ["card"]);
    assert_eq!(page[1].lines, ["card/two"]);
}

#[test]
fn a_copy_exists_as_soon_as_it_is_named() {
    let mut changes: Changes = about_graphs(&[
        ("chip#2", GraphChanges::default()),
        ("chip/one#2", GraphChanges::default()),
        ("gone#2", GraphChanges::default()),
        ("merged/1", made_of(&["other", "other#2"])),
    ]);
    changes.order = names(&["disk#2"]);
    let page: Vec<Graph> = graphs_from(&changes, &some_lines());
    assert_eq!(
        order_of(&page),
        ["disk#2", "chip", "chip#2", "chip/one#2", "merged/1", "disk"]
    );
    assert_eq!(page[2].lines, page[1].lines);
    assert_eq!(page[3].lines, ["chip/one"]);
    assert_eq!(order_of(&page[4].merged), ["other", "other#2"]);
}

#[test]
fn a_merged_graph_can_be_in_another_one() {
    // The outer one is named first, so it has to wait for the inner one.
    let changes: Changes = about_graphs(&[
        ("merged/1", made_of(&["merged/2", "gone"])),
        ("merged/2", made_of(&["other", "chip"])),
    ]);
    let page: Vec<Graph> = graphs_from(&changes, &some_lines());
    assert_eq!(order_of(&page), ["merged/1", "disk"]);
    assert_eq!(order_of(&page[0].merged), ["merged/2", "gone"]);
    assert_eq!(page[0].keys(), ["other/one", "chip/one", "chip/two"]);
}

/// One scale cannot show both degrees and bytes.
#[test]
fn a_graph_that_counts_something_else_stays_outside() {
    let changes: Changes =
        about_graphs(&[("merged/1", made_of(&["gone", "chip", "disk", "other"]))]);
    let page: Vec<Graph> = graphs_from(&changes, &some_lines());
    assert_eq!(order_of(&page), ["merged/1", "disk"]);
    assert_eq!(order_of(&page[0].merged), ["gone", "chip", "other"]);
}
