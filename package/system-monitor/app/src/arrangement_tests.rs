//! What:
//!     The controls of `arrangement.rs`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! describe('Arrangement', () => { ... });
//! ```

/// Everything of the file under test;
/// `super` is that file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as underTest from './arrangement.ts';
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

/// The keys of the lines of each graph.
fn keys(arrangement: &Arrangement) -> Vec<Vec<&str>> {
    return arrangement
        .graphs
        .iter()
        .map(|graph| return graph.lines.iter().map(String::as_str).collect())
        .collect();
}

/// Lines that start together share a graph,
/// and graphs stand in the order of their places.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('lines that start together share a graph', () => ...);
/// ```
#[test]
fn lines_that_start_together_share_a_graph() {
    let mut arrangement: Arrangement = Arrangement::default();
    let all: KnownLines = known(vec![
        line("late", "one", Unit::Bytes, 9),
        line("early", "one", Unit::Bytes, 1),
        line("late", "two", Unit::Bytes, 9),
        line("also late", "one", Unit::Bytes, 9),
    ]);
    assert!(arrangement.learn(&all));
    assert_eq!(
        keys(&arrangement),
        [
            vec!["early/one"],
            vec!["late/one", "late/two"],
            vec!["also late/one"]
        ]
    );
    let late: &Graph = &arrangement.graphs[1];
    assert_eq!((late.width, late.height), (FIRST_WIDTH, FIRST_HEIGHT));
    assert_eq!(arrangement.graph(late.id), Some(late));
    assert!(arrangement.graph(99).is_none());
    // The same lines again change nothing.
    assert!(!arrangement.learn(&all));
    assert_eq!(arrangement.graphs.len(), 3);
}

/// A disk that is plugged in later stands beside the other disks,
/// with a name no graph had before.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a disk found later joins its kind', () => ...);
/// ```
#[test]
fn a_disk_found_later_joins_its_kind() {
    let mut arrangement: Arrangement = Arrangement::default();
    let mut all: KnownLines = known(vec![
        line("disk a", "read", Unit::BytesPerSecond, 5),
        line("fan", "one", Unit::TurnsPerMinute, 8),
    ]);
    arrangement.learn(&all);
    all.add(line("disk b", "read", Unit::BytesPerSecond, 5));
    assert!(arrangement.learn(&all));
    assert_eq!(
        keys(&arrangement),
        [vec!["disk a/read"], vec!["disk b/read"], vec!["fan/one"]]
    );
    let ids: Vec<i32> = arrangement
        .graphs
        .iter()
        .map(|graph| return graph.id)
        .collect();
    assert_eq!(ids, [0, 2, 1]);
}

/// A graph of the settings file stands where the file has it,
/// also while none of its lines was read yet.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a graph of the file keeps its place until its lines are found', () => ...);
/// ```
#[test]
fn a_graph_of_the_file_keeps_its_place_until_its_lines_are_found() {
    let mut all: KnownLines = known(vec![
        line("a", "one", Unit::Celsius, 1),
        line("b", "one", Unit::Celsius, 2),
    ]);
    // `d` belongs behind `b`, but the file has it right after `a`, and it answers a second later.
    let mut arrangement: Arrangement = Arrangement {
        graphs: vec![graph(0, &["a/one"]), graph(1, &["d/one"])],
        next_id: 2,
    };
    arrangement.learn(&all);
    all.add(line("d", "one", Unit::Celsius, 4));
    all.add(line("e", "one", Unit::Celsius, 5));
    arrangement.learn(&all);
    let mut order: Vec<&String> = Vec::new();
    for graph in &arrangement.graphs {
        order.extend(graph.keys());
    }
    assert_eq!(order, ["a/one", "d/one", "b/one", "e/one"]);
}

/// A line that is found later joins the graph its kind is in,
/// also inside a merged one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a new line finds its kind inside a merged graph', () => ...);
/// ```
#[test]
fn a_new_line_finds_its_kind_inside_a_merged_graph() {
    let mut all: KnownLines = known(vec![
        line("a", "one", Unit::Celsius, 1),
        line("b", "one", Unit::Celsius, 2),
    ]);
    let mut arrangement: Arrangement = Arrangement {
        graphs: vec![merged(7, vec![graph(0, &["a/one"]), graph(1, &["b/one"])])],
        next_id: 8,
    };
    assert!(!arrangement.learn(&all));
    all.add(line("b", "two", Unit::Celsius, 2));
    assert!(arrangement.learn(&all));
    assert_eq!(arrangement.graphs.len(), 1);
    assert_eq!(arrangement.graphs[0].merged[1].lines, ["b/one", "b/two"]);
    let keys_of_all: Vec<&String> = arrangement.graphs[0].keys();
    assert_eq!(keys_of_all, ["a/one", "b/one", "b/two"]);
}

/// A settings file can ask for bytes and degrees in one graph.
/// The first line that is there decides,
/// and the others get their first graph.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a graph counts one thing only', () => ...);
/// ```
#[test]
fn a_graph_counts_one_thing_only() {
    let lines: KnownLines = known(vec![
        line("heat", "one", Unit::Celsius, 1),
        line("memory", "one", Unit::Bytes, 2),
        line("heat", "two", Unit::Celsius, 1),
    ]);
    let mut arrangement: Arrangement = Arrangement::default();
    arrangement.graphs.push(graph(
        7,
        &["gone/one", "heat/one", "memory/one", "heat/two"],
    ));
    assert!(arrangement.learn(&lines));
    let keys: Vec<&[String]> = arrangement
        .graphs
        .iter()
        .map(|graph| return &graph.lines[..])
        .collect();
    assert_eq!(keys.len(), 2);
    assert_eq!(keys[0], ["gone/one", "heat/one", "heat/two"]);
    assert_eq!(keys[1], ["memory/one"]);
    assert!(!arrangement.learn(&lines));
}

/// The same holds for merged graphs,
/// and one without lines disappears.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a merged graph counts one thing too', () => ...);
/// ```
#[test]
fn a_merged_graph_counts_one_thing_too() {
    let lines: KnownLines = known(vec![
        line("heat", "one", Unit::Celsius, 1),
        line("memory", "one", Unit::Bytes, 2),
        line("chip", "one", Unit::Celsius, 3),
    ]);
    let mut arrangement: Arrangement = Arrangement::default();
    arrangement.graphs.push(merged(
        7,
        vec![
            graph(0, &["heat/one"]),
            graph(1, &["memory/one"]),
            graph(2, &["chip/one"]),
        ],
    ));
    assert!(arrangement.learn(&lines));
    assert_eq!(arrangement.graphs[0].merged.len(), 2);
    assert_eq!(arrangement.graphs[1].lines, ["memory/one"]);
}

/// A sensor that answers late belongs to the others of its chip.
/// Copies of their graph take it in too,
/// and a graph with only some of them does not.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a late line joins every copy', () => ...);
/// ```
#[test]
fn a_late_line_joins_every_copy() {
    let mut all: KnownLines = known(vec![
        line("chip", "one", Unit::Celsius, 1),
        line("chip", "two", Unit::Celsius, 1),
        line("b", "one", Unit::Celsius, 2),
    ]);
    let whole: Graph = graph(0, &["chip/one", "chip/two"]);
    let mut arrangement: Arrangement = Arrangement {
        graphs: vec![
            whole.clone(),
            merged(1, vec![whole, graph(1, &["b/one"])]),
            graph(2, &["chip/two"]),
        ],
        next_id: 3,
    };
    assert!(!arrangement.learn(&all));
    all.add(line("chip", "three", Unit::Celsius, 1));
    assert!(arrangement.learn(&all));
    assert_eq!(arrangement.graphs.len(), 3);
    let with_the_late_one: [&str; 3] = ["chip/one", "chip/two", "chip/three"];
    assert_eq!(arrangement.graphs[0].lines, with_the_late_one);
    assert_eq!(arrangement.graphs[1].merged[0].lines, with_the_late_one);
    assert_eq!(arrangement.graphs[2].lines, ["chip/two"]);
}

/// When a person has split the others up,
/// nobody can say where the late one belongs,
/// so it gets a graph of its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a late line of a split graph stands alone', () => ...);
/// ```
#[test]
fn a_late_line_of_a_split_graph_stands_alone() {
    let mut all: KnownLines = known(vec![
        line("chip", "one", Unit::Celsius, 1),
        line("chip", "two", Unit::Celsius, 1),
    ]);
    let mut arrangement: Arrangement = Arrangement {
        graphs: vec![graph(0, &["chip/one"]), graph(1, &["chip/two"])],
        next_id: 2,
    };
    all.add(line("chip", "three", Unit::Celsius, 1));
    assert!(arrangement.learn(&all));
    assert_eq!(
        keys(&arrangement),
        [vec!["chip/one"], vec!["chip/two"], vec!["chip/three"]]
    );
}
