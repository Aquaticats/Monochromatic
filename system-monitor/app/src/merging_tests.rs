//! What:
//!     The controls of `merging.rs`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! describe('merge', () => { ... });
//! ```

/// Everything of the file under test;
/// `super` is that file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as underTest from './merging.ts';
/// ```
use super::*;
/// Lines and graphs for tests.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { graph, known, line, merged, wholeThread } from './lines_for_tests.ts';
/// ```
use crate::lines_for_tests::{
    graph,
    known,
    line,
    merged,
    whole_thread,
};
/// A line,
/// and what a number counts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type Line, type Unit } from '@monochromatic-dev/system-monitor';
/// ```
use monochromatic_system_monitor::{
    Line,
    Unit,
};

/// An arrangement of these lines as they start.
fn arranged(all: &KnownLines) -> Arrangement {
    let mut arrangement: Arrangement = Arrangement::default();
    arrangement.learn(all);
    return arrangement;
}

/// The keys of the lines of each graph.
fn keys(arrangement: &Arrangement) -> Vec<Vec<&str>> {
    return arrangement
        .graphs
        .iter()
        .map(|graph| {
            return graph
                .keys()
                .into_iter()
                .map(|key| return key.as_str())
                .collect();
        })
        .collect();
}

/// Four network speeds of two cards and a temperature between them.
fn cards() -> KnownLines {
    return known(vec![
        line("a", "Down", Unit::BytesPerSecond, 1),
        line("a", "Up", Unit::BytesPerSecond, 1),
        line("heat", "one", Unit::Celsius, 2),
        line("b", "Down", Unit::BytesPerSecond, 3),
        line("b", "Up", Unit::BytesPerSecond, 3),
    ]);
}

/// The merged graph stands where the first one stood,
/// with its size.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a merged graph takes the place of the first', () => ...);
/// ```
#[test]
fn a_merged_graph_takes_the_place_of_the_first() {
    let all: KnownLines = cards();
    let mut arrangement: Arrangement = arranged(&all);
    arrangement.graphs[0].width = 4;
    merge(&mut arrangement, &[2, 0], &all);
    assert_eq!(
        keys(&arrangement),
        [vec!["a/Down", "a/Up", "b/Down", "b/Up"], vec!["heat/one"]]
    );
    assert_eq!(
        (arrangement.graphs[0].id, arrangement.graphs[0].width),
        (0, 4)
    );
    assert!(!arrangement.graphs[0].is_stacked);
}

/// Merging nothing changes nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('merging nothing changes nothing', () => ...);
/// ```
#[test]
fn merging_nothing_changes_nothing() {
    let all: KnownLines = cards();
    let mut arrangement: Arrangement = arranged(&all);
    let before: Arrangement = arrangement.clone();
    merge(&mut arrangement, &[99], &all);
    assert_eq!(arrangement, before);
}

/// The page of a processor with this many threads.
fn threads(count: u32) -> (KnownLines, Arrangement) {
    let all: KnownLines = known((0..count).flat_map(whole_thread).collect());
    let arrangement: Arrangement = arranged(&all);
    return (all, arrangement);
}

/// Merging puts lines together and leaves each of them as it is.
/// Their numbers stay in percent of their own
/// so the merged graph starts with its lines beside each other.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('merging adds nothing up and drops nothing', () => ...);
/// ```
#[test]
fn merging_adds_nothing_up_and_drops_nothing() {
    let (all, mut arrangement): (KnownLines, Arrangement) = threads(2);
    merge(&mut arrangement, &[0, 1], &all);
    assert_eq!(
        keys(&arrangement),
        [[
            "thread 0/User",
            "thread 0/System",
            "thread 1/User",
            "thread 1/System"
        ]]
    );
    assert!(!arrangement.graphs[0].is_total && !arrangement.graphs[0].is_stacked);
    // A new look at all lines must not give any of them a second graph.
    let before: Arrangement = arrangement.clone();
    arrangement.learn(&all);
    assert_eq!(arrangement.graphs, before.graphs);
}

/// Taking a merged graph apart gives back the graphs it was made of,
/// each with everything a person set on it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('the graphs come back as they were', () => ...);
/// ```
#[test]
fn the_graphs_come_back_as_they_were() {
    let (all, mut arrangement): (KnownLines, Arrangement) = threads(3);
    arrangement.graphs[0].is_total = true;
    arrangement.graphs[1].is_stacked = false;
    arrangement.graphs[1].span = Some(60);
    arrangement.graphs[1].width = 4;
    let before: Vec<Graph> = arrangement.graphs.clone();
    merge(&mut arrangement, &[0, 1, 2], &all);
    // What is done to the merged graph is not done to the graphs in it.
    arrangement.graphs[0].is_total = true;
    arrangement.graphs[0].width = 10;
    let pieces: Vec<i32> = take_apart(&mut arrangement, &[0], &all);
    assert_eq!(pieces.len(), 3);
    for (after, old) in arrangement.graphs.iter().zip(&before) {
        assert_eq!(
            after,
            &Graph {
                id: after.id,
                ..old.clone()
            }
        );
    }
}

/// A graph that was merged twice comes apart in two steps,
/// and a graph that was never merged falls into its lines.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('taking apart goes one step at a time', () => ...);
/// ```
#[test]
fn taking_apart_goes_one_step_at_a_time() {
    let (all, mut arrangement): (KnownLines, Arrangement) = threads(3);
    merge(&mut arrangement, &[0, 1], &all);
    let third: i32 = arrangement.graphs[1].id;
    merge(&mut arrangement, &[0, third], &all);
    assert_eq!(pieces_in(&arrangement.graphs[0], &all), 2);
    assert_eq!(keys(&arrangement)[0].len(), 6);

    let first_step: Vec<i32> = take_apart(&mut arrangement, &[0], &all);
    assert_eq!(first_step.len(), 2);
    assert_eq!(keys(&arrangement)[0].len(), 4);
    let second_step: Vec<i32> = take_apart(&mut arrangement, &first_step[..1], &all);
    assert_eq!(
        keys(&arrangement),
        [
            ["thread 0/User", "thread 0/System"],
            ["thread 1/User", "thread 1/System"],
            ["thread 2/User", "thread 2/System"]
        ]
    );
    arrangement.graphs[0].width = 10;
    take_apart(&mut arrangement, &second_step[..1], &all);
    assert_eq!(
        keys(&arrangement)[..2],
        [["thread 0/User"], ["thread 0/System"]]
    );
    // Eight pieces of the size of the page would bury everything else.
    assert_eq!(arrangement.graphs[0].width, FIRST_WIDTH);
}

/// One line cannot be split.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a single line stays whole', () => ...);
/// ```
#[test]
fn a_single_line_stays_whole() {
    let all: KnownLines = cards();
    let mut arrangement: Arrangement = arranged(&all);
    let before: Arrangement = arrangement.clone();
    let heat: i32 = arrangement.graphs[1].id;
    assert_eq!(pieces_in(&arrangement.graphs[1], &all), 0);
    assert_eq!(
        take_apart(&mut arrangement, &[heat], &all),
        Vec::<i32>::new()
    );
    assert_eq!(arrangement.graphs, before.graphs);
}

/// Stacks whose lines have a sum together stay a stack,
/// and other stacks do not.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('only stacks with one sum stay a stack', () => ...);
/// ```
#[test]
fn only_stacks_with_one_sum_stay_a_stack() {
    let shares = |owner: &'static str, sum: &'static str| -> Vec<Line> {
        return ["one", "two"]
            .into_iter()
            .map(|name| {
                let mut part: Line = line(owner, name, Unit::Bytes, 1);
                part.adds_up_to = Some(sum);
                return part;
            })
            .collect();
    };
    for (sum_of_the_second, stays) in [("memory", true), ("something else", false)] {
        let mut lines: Vec<Line> = shares("a", "memory");
        lines.extend(shares("b", sum_of_the_second));
        let all: KnownLines = known(lines);
        let mut arrangement: Arrangement = Arrangement::default();
        arrangement.graphs = vec![
            Graph {
                is_stacked: true,
                ..graph(0, &["a/one", "a/two"])
            },
            Graph {
                is_stacked: true,
                ..graph(1, &["b/one", "b/two"])
            },
        ];
        merge(&mut arrangement, &[0, 1], &all);
        assert_eq!(
            arrangement.graphs[0].is_stacked, stays,
            "{sum_of_the_second}"
        );
    }
}

/// A disk that is not plugged in keeps its place in a graph.
/// The menu does not count it,
/// because nothing on the page would come of it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a line that is gone is kept and not counted', () => ...);
/// ```
#[test]
fn a_line_that_is_gone_is_kept_and_not_counted() {
    let all: KnownLines = cards();
    let with_a_disk: Graph = graph(0, &["a/Down", "gone/one", "a/Up"]);
    assert_eq!(pieces_in(&with_a_disk, &all), 2);
    let mut arrangement: Arrangement = Arrangement::default();
    arrangement.graphs = vec![with_a_disk];
    take_apart(&mut arrangement, &[0], &all);
    assert_eq!(keys(&arrangement), [["a/Down"], ["gone/one"], ["a/Up"]]);
    let both: Graph = merged(0, vec![graph(1, &["a/Up"]), graph(2, &["b/Up"])]);
    assert_eq!(pieces_in(&both, &all), 2);
}
