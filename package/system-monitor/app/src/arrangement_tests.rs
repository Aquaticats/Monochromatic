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
/// import { about_graphs, known, line, names } from './lines_for_tests.ts';
/// ```
use crate::lines_for_tests::{
    about_graphs,
    known,
    line,
    names,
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
/// Fails when time grows much faster than the input.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { assertTimeGrowsLinearly } from '@monochromatic-dev/time-growth-with-input-size';
/// ```
use monochromatic_time_growth_with_input_size::assert_time_grows_linearly;

/// The keys of the lines of each graph.
fn keys(arrangement: &Arrangement) -> Vec<Vec<&String>> {
    return arrangement.graphs.iter().map(Graph::keys).collect();
}

/// The numbers of the graphs in their order.
fn ids(arrangement: &Arrangement) -> Vec<i32> {
    return arrangement
        .graphs
        .iter()
        .map(|graph| return graph.id)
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
    arrangement.learn(&all);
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
    let before: Arrangement = arrangement.clone();
    arrangement.learn(&all);
    assert_eq!(arrangement, before);
}

/// A disk that is plugged in later stands beside the other disks,
/// with a number no graph had before.
#[test]
fn a_disk_found_later_joins_its_kind() {
    let mut arrangement: Arrangement = Arrangement::default();
    let mut all: KnownLines = known(vec![
        line("disk a", "read", Unit::BytesPerSecond, 5),
        line("fan", "one", Unit::TurnsPerMinute, 8),
    ]);
    arrangement.learn(&all);
    all.add(line("disk b", "read", Unit::BytesPerSecond, 5));
    arrangement.learn(&all);
    assert_eq!(
        keys(&arrangement),
        [vec!["disk a/read"], vec!["disk b/read"], vec!["fan/one"]]
    );
    assert_eq!(ids(&arrangement), [0, 2, 1]);
}

/// A graph of the settings file stands where the file has it,
/// also when its lines are found later than the others.
#[test]
fn a_graph_of_the_file_waits_for_its_lines() {
    let mut all: KnownLines = known(vec![
        line("a", "one", Unit::Celsius, 1),
        line("b", "one", Unit::Celsius, 2),
    ]);
    let mut changes: Changes = about_graphs(&[(
        "d",
        GraphChanges {
            width: Some(7),
            ..GraphChanges::default()
        },
    )]);
    changes.order = names(&["b", "d"]);
    let mut arrangement: Arrangement = Arrangement::default();
    // The file is read before anything was found.
    arrangement.follow(changes.clone(), &KnownLines::default());
    arrangement.learn(&all);
    assert_eq!(arrangement.changes(&all), changes);
    all.add(line("d", "one", Unit::Celsius, 4));
    all.add(line("e", "one", Unit::Celsius, 5));
    arrangement.learn(&all);
    assert_eq!(
        keys(&arrangement),
        [["b/one"], ["d/one"], ["a/one"], ["e/one"]]
    );
    assert_eq!(arrangement.graphs[1].width, 7);
    assert_eq!(arrangement.changes(&all), changes);
}

/// A sensor that answers late belongs to the others of its chip.
/// Copies of their graph take it in too,
/// also inside of a merged one.
/// Where the lines were split up,
/// it gets a graph of its own beside them.
#[test]
fn a_late_line_joins_every_graph_of_its_kind() {
    let mut all: KnownLines = known(vec![
        line("chip", "one", Unit::Celsius, 1),
        line("board", "one", Unit::Celsius, 2),
        line("b", "one", Unit::Celsius, 3),
    ]);
    let mut arrangement: Arrangement = Arrangement::default();
    arrangement.follow(
        about_graphs(&[
            (
                "merged/1",
                GraphChanges {
                    made_of: names(&["b", "chip#2"]),
                    ..GraphChanges::default()
                },
            ),
            (
                "board",
                GraphChanges {
                    is_split: true,
                    ..GraphChanges::default()
                },
            ),
        ]),
        &all,
    );
    all.add(line("chip", "two", Unit::Celsius, 1));
    all.add(line("board", "two", Unit::Celsius, 2));
    arrangement.learn(&all);
    assert_eq!(
        keys(&arrangement),
        [
            vec!["chip/one", "chip/two"],
            vec!["b/one", "chip/one", "chip/two"],
            vec!["board/one"],
            vec!["board/two"],
        ]
    );
}

/// Every name is taken only once,
/// also by a graph inside of another one or by one that waits.
#[test]
fn a_name_that_waits_is_taken_too() {
    let all: KnownLines = known(vec![
        line("a", "one", Unit::Celsius, 1),
        line("b", "one", Unit::Celsius, 2),
    ]);
    let mut arrangement: Arrangement = Arrangement::default();
    arrangement.follow(
        about_graphs(&[
            (
                "merged/1",
                GraphChanges {
                    made_of: names(&["a", "b"]),
                    ..GraphChanges::default()
                },
            ),
            ("gone#2", GraphChanges::default()),
        ]),
        &all,
    );
    let mut taken: Vec<String> = arrangement.names().into_iter().collect();
    taken.sort();
    assert_eq!(taken, ["a", "b", "gone#2", "merged/1"]);
}

/// The page is built anew each time a line is found.
#[test]
fn building_the_page_grows_with_the_number_of_graphs() {
    assert_time_grows_linearly(
        "a page with something changed about every graph",
        100,
        |count: usize| {
            let mut all: KnownLines = KnownLines::default();
            let mut changes: Changes = Changes::default();
            for number in 0..count {
                let name: String = format!("chip {number}");
                all.add(line(&name, "one", Unit::Celsius, number as u32));
                changes.order.insert(0, format!("{name}#2"));
                changes.hidden.push(name);
            }
            let mut arrangement: Arrangement = Arrangement::default();
            arrangement.follow(changes, &all);
            assert_eq!(arrangement.graphs.len(), count * 2);
            return (arrangement, all);
        },
        |(arrangement, all): &mut (Arrangement, KnownLines)| arrangement.learn(all),
    );
}
