//! What:
//!     The controls of `known_graphs.rs`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! describe('KnownGraphs', () => { ... });
//! ```

/// Everything of the file under test;
/// `super` is that file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as underTest from './known_graphs.ts';
/// ```
use super::*;
/// Lines and graphs for tests.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { graph, known, line, merged } from './lines_for_tests.ts';
/// ```
use crate::lines_for_tests::{
    graph,
    known,
    line,
    merged,
};
/// What a number counts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type Unit } from '@monochromatic-dev/system-monitor';
/// ```
use monochromatic_system_monitor::Unit;

/// Three graphs that were not found in the order of their places.
fn three() -> KnownLines {
    return known(vec![
        line("late", "one", Unit::Bytes, 9),
        line("early", "one", Unit::Bytes, 1),
        line("late", "two", Unit::Bytes, 9),
        line("middle", "one", Unit::Bytes, 5),
    ]);
}

#[test]
fn a_name_stands_for_a_graph_a_line_or_a_copy() {
    let lines: KnownLines = three();
    let all: KnownGraphs = KnownGraphs::of(&lines);
    let mut found: Vec<(&str, Vec<String>, u32)> = Vec::new();
    for name in ["late", "late/two", "late#2", "late/one#7"] {
        let one: Found = all.find(name).expect("this graph is known");
        found.push((one.graph.name, one.keys(), one.copy));
    }
    let key = |name: &str| -> String { return format!("late/{name}") };
    assert_eq!(
        found,
        [
            ("late", vec![key("one"), key("two")], 1),
            ("late", vec![key("two")], 1),
            ("late", vec![key("one"), key("two")], 2),
            ("late", vec![key("one")], 7),
        ]
    );
    for unknown in ["gone", "gone#2", "late/three", "merged/1", ""] {
        assert!(all.find(unknown).is_none(), "{unknown}");
    }
}

#[test]
fn only_a_whole_graph_starts_like_the_readings_say() {
    let mut rare = line("chip", "one", Unit::Celsius, 1);
    rare.first_graph.stacked = true;
    rare.first_graph.starts_hidden = true;
    let lines: KnownLines = known(vec![rare]);
    let all: KnownGraphs = KnownGraphs::of(&lines);
    for (name, starts_so) in [("chip", true), ("chip#2", true), ("chip/one", false)] {
        let found: Found = all.find(name).expect("this graph is known");
        assert_eq!(found.starts_hidden(), starts_so, "{name}");
        assert_eq!(found.starts_stacked(), starts_so, "{name}");
    }
}

#[test]
fn graphs_have_an_order_without_anyone_giving_them_one() {
    let lines: KnownLines = three();
    let all: KnownGraphs = KnownGraphs::of(&lines);
    let mut places: Vec<(Option<UsualPlace>, &str)> = Vec::new();
    for name in [
        "late#2",
        "late/two",
        "late/one",
        "late/one#2",
        "late",
        "middle",
        "early",
    ] {
        let mut one: Graph = graph(0, &["any/line"]);
        one.name = name.to_string();
        places.push((all.usual_place(&one), name));
    }
    places.sort();
    let order: Vec<&str> = places.iter().map(|one| return one.1).collect();
    assert_eq!(
        order,
        [
            "early",
            "middle",
            "late",
            "late#2",
            "late/one",
            "late/one#2",
            "late/two"
        ]
    );
    // Each has a place of its own.
    places.dedup_by_key(|one| return one.0);
    assert_eq!(places.len(), order.len());
    // A merged graph stands where the first of its graphs would.
    let both: Graph = merged(1, vec![graph(0, &["late/one"]), graph(0, &["early/one"])]);
    assert_eq!(
        all.usual_place(&both),
        all.usual_place(&graph(0, &["early/one"]))
    );
    assert_eq!(all.usual_place(&graph(0, &["gone/one"])), None);
    // This one still waits for its lines.
    let mut waiting: Graph = graph(0, &["early/one"]);
    waiting.lines.clear();
    assert_eq!(all.usual_place(&waiting), None);
}
