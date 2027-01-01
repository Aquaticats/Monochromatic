//! What:
//!     The controls of `shown_line.rs`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! describe('shown', () => { ... });
//! ```

/// Everything of the file under test;
/// `super` is that file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as underTest from './shown_line.ts';
/// ```
use super::*;
/// Lines and graphs for tests.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { graph, known, line, merged, space, thread } from './lines_for_tests.ts';
/// ```
use crate::lines_for_tests::{
    graph,
    known,
    line,
    merged,
    space,
    thread,
};

/// What is known when each line has this end of its scale.
fn everything(lines: Vec<(Line, Option<f64>)>) -> (KnownLines, Vec<Option<f64>>) {
    // `unzip` splits a list of pairs into two lists.
    let (all, tops): (Vec<Line>, Vec<Option<f64>>) = lines.into_iter().unzip();
    return (known(all), tops);
}

/// A graph of all these lines.
fn graph_of(
    lines: &KnownLines,
    is_stacked: bool,
) -> Graph {
    return Graph {
        id: 1,
        name: "of all".to_string(),
        lines: lines
            .all()
            .iter()
            .map(|one| return one.key.clone())
            .collect(),
        merged: Vec::new(),
        is_total: false,
        is_stacked,
        width: 2,
        height: 1,
        is_hidden: false,
        span: None,
    };
}

/// How a graph of all these lines shows them.
fn show(
    all: &(KnownLines, Vec<Option<f64>>),
    is_stacked: bool,
    is_space_in_percent: bool,
) -> Shown {
    return shown(
        &graph_of(&all.0, is_stacked),
        &all.0,
        &all.1,
        is_space_in_percent,
    )
    .expect("the lines are known");
}

/// What each part of each line is multiplied by.
fn factors(shown_lines: &Shown) -> Vec<f64> {
    return shown_lines
        .lines
        .iter()
        .flat_map(|one| return &one.parts)
        .map(|part| return part.factor)
        .collect();
}

/// Two threads that a person merged.
fn two_threads() -> ((KnownLines, Vec<Option<f64>>), Graph) {
    let all: (KnownLines, Vec<Option<f64>>) = everything(vec![
        (thread(0, "User"), Some(100.0)),
        (thread(0, "System"), Some(100.0)),
        (thread(1, "User"), Some(100.0)),
        (thread(1, "System"), Some(100.0)),
    ]);
    let both: Graph = merged(
        9,
        vec![
            graph(0, &["thread 0/User", "thread 0/System"]),
            graph(1, &["thread 1/User", "thread 1/System"]),
        ],
    );
    return (all, both);
}

/// `#[test]` marks a test.
/// `assert_eq!` fails when the two differ,
/// like `expect(a).toEqual(b)`.
#[test]
fn a_graph_of_unknown_lines_shows_nothing() {
    let nothing: KnownLines = KnownLines::default();
    let mut graph: Graph = graph_of(&nothing, false);
    graph.lines.push("gone".to_string());
    assert_eq!(shown(&graph, &nothing, &[], true), None);
}

#[test]
fn lines_of_one_graph_keep_their_names_and_lines_of_several_say_where_they_are_from() {
    let one: (KnownLines, Vec<Option<f64>>) = everything(vec![
        (line("disk", "Read", Unit::Bytes, 0), None),
        (line("disk", "Written", Unit::Bytes, 0), None),
    ]);
    assert_eq!(show(&one, false, false).lines[1].name, "Written");
    let several: (KnownLines, Vec<Option<f64>>) = everything(vec![
        (line("a", "Read", Unit::Bytes, 0), None),
        (line("b", "Read", Unit::Bytes, 0), None),
    ]);
    assert_eq!(show(&several, false, false).lines[1].name, "Title of b");
}

#[test]
fn a_scale_has_an_end_only_when_every_line_has_one() {
    let mixed: (KnownLines, Vec<Option<f64>>) = everything(vec![
        (line("a", "one", Unit::Bytes, 0), Some(8.0)),
        (line("a", "two", Unit::Bytes, 0), None),
    ]);
    assert_eq!(show(&mixed, false, false).top, None);
    let both: (KnownLines, Vec<Option<f64>>) = everything(vec![
        (line("a", "one", Unit::Bytes, 0), Some(8.0)),
        (line("b", "two", Unit::Bytes, 0), Some(5.0)),
    ]);
    assert_eq!(show(&both, false, false).top, Some(8.0));
    // On top of each other two pools can fill 13 together.
    let pools: (KnownLines, Vec<Option<f64>>) =
        everything(vec![(space("a"), Some(8.0)), (space("b"), Some(5.0))]);
    assert_eq!(show(&pools, true, false).top, Some(13.0));
}

#[test]
fn parts_of_the_memory_fill_one_memory() {
    let parts: (KnownLines, Vec<Option<f64>>) = everything(vec![
        (line("memory", "programs", Unit::Bytes, 0), Some(64.0)),
        (line("memory", "files", Unit::Bytes, 0), Some(64.0)),
    ]);
    assert_eq!(show(&parts, true, false).top, Some(64.0));
}

#[test]
fn threads_on_top_of_each_other_are_parts_of_the_whole_processor() {
    let two: (KnownLines, Vec<Option<f64>>) = everything(vec![
        (thread(0, "User"), Some(100.0)),
        (thread(0, "System"), Some(100.0)),
        (thread(1, "User"), Some(100.0)),
    ]);
    let stacked: Shown = show(&two, true, false);
    assert_eq!(factors(&stacked), [0.25, 0.25, 0.25]);
    assert_eq!(stacked.top, Some(100.0));
    // Beside each other each thread keeps its own percent.
    assert_eq!(factors(&show(&two, false, false)), [1.0, 1.0, 1.0]);
}

#[test]
fn one_thread_alone_fills_its_own_graph() {
    let one: (KnownLines, Vec<Option<f64>>) = everything(vec![
        (thread(0, "User"), Some(100.0)),
        (thread(0, "System"), Some(100.0)),
    ]);
    let stacked: Shown = show(&one, true, false);
    assert_eq!(factors(&stacked), [1.0, 1.0]);
    assert_eq!(stacked.top, Some(100.0));
}

#[test]
fn used_space_is_shown_in_percent_or_as_amounts() {
    let pools: (KnownLines, Vec<Option<f64>>) = everything(vec![
        (space("tank"), Some(400.0)),
        (space("root"), Some(50.0)),
    ]);
    let percent: Shown = show(&pools, false, true);
    assert_eq!(factors(&percent), [0.25, 2.0]);
    assert_eq!((percent.unit, percent.top), (Unit::Percent, Some(100.0)));
    let amounts: Shown = show(&pools, false, false);
    assert_eq!((amounts.unit, amounts.top), (Unit::Bytes, Some(400.0)));
    // A sum of percents of different pools would mean nothing, so a stack always shows amounts.
    let stacked: Shown = show(&pools, true, true);
    assert_eq!((stacked.unit, stacked.top), (Unit::Bytes, Some(450.0)));
}

/// A line that adds up to nothing comes last in a stack,
/// and still fits under its top.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a line that is no part of the sum stands beside the stack', () => ...);
/// ```
#[test]
fn a_line_that_is_no_part_of_the_sum_stands_beside_the_stack() {
    let mut waiting: Line = thread(0, "Waiting");
    waiting.adds_up_to = None;
    let all: (KnownLines, Vec<Option<f64>>) = everything(vec![
        (waiting, Some(100.0)),
        (thread(0, "User"), Some(100.0)),
        (thread(0, "System"), Some(100.0)),
    ]);
    let stacked: Shown = show(&all, true, false);
    let names: Vec<(&str, bool)> = stacked
        .lines
        .iter()
        .map(|one| return (one.name.as_str(), one.is_counted))
        .collect();
    assert_eq!(
        names,
        [("User", true), ("System", true), ("Waiting", false)]
    );
    assert_eq!(stacked.top, Some(100.0));
    // Beside each other the lines keep the order of the graph.
    assert_eq!(show(&all, false, false).lines[0].name, "Waiting");
}

/// Merged threads keep every line at the number it had,
/// and each line says whose it is.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('merged threads keep their lines and numbers', () => ...);
/// ```
#[test]
fn merged_threads_keep_their_lines_and_numbers() {
    let (all, both): ((KnownLines, Vec<Option<f64>>), Graph) = two_threads();
    let beside: Shown = shown(&both, &all.0, &all.1, true).expect("the lines are known");
    let names: Vec<&str> = beside
        .lines
        .iter()
        .map(|one| return one.name.as_str())
        .collect();
    assert_eq!(
        names,
        [
            "Title of thread 0: User",
            "Title of thread 0: System",
            "Title of thread 1: User",
            "Title of thread 1: System"
        ]
    );
    assert_eq!(factors(&beside), [1.0; 4]);
}

/// The total of one thread is in percent of that thread,
/// and that of several is a share of the whole processor.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a total of threads has the scale of what it covers', () => ...);
/// ```
#[test]
fn a_total_of_threads_has_the_scale_of_what_it_covers() {
    let (all, both): ((KnownLines, Vec<Option<f64>>), Graph) = two_threads();
    let mut totals: Graph = both.clone();
    for part in &mut totals.merged {
        part.is_total = true;
    }
    let of_each: Shown = shown(&totals, &all.0, &all.1, true).expect("the lines are known");
    assert_eq!(of_each.lines.len(), 2);
    assert_eq!(factors(&of_each), [1.0; 4]);
    assert_eq!(of_each.lines[1].name, "Title of thread 1 total");
    assert_eq!(of_each.lines[1].about, "User + System added up");
    assert_eq!(of_each.top, Some(100.0));

    totals.is_stacked = true;
    let on_top: Shown = shown(&totals, &all.0, &all.1, true).expect("the lines are known");
    assert_eq!(factors(&on_top), [0.25; 4]);
    assert_eq!(on_top.lines[0].about, "As a share of the whole processor");
    assert_eq!(on_top.top, Some(100.0));

    let of_both: Graph = Graph {
        is_total: true,
        ..both
    };
    let one: Shown = shown(&of_both, &all.0, &all.1, true).expect("the lines are known");
    assert_eq!(one.lines.len(), 1);
    assert_eq!(one.title, "Total of Title of thread 0, 1");
    assert_eq!(one.lines[0].name, "Total");
    assert_eq!(one.lines[0].about, "As a share of the whole processor");
    assert_eq!(factors(&one), [0.25; 4]);
    assert_eq!(one.top, Some(100.0));
}

/// Two pools of 400 and 100 with 100 and 50 used are 30% full together,
/// or hold 150 of 500.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('the total of used space is how full all of it is', () => ...);
/// ```
#[test]
fn the_total_of_used_space_is_how_full_all_of_it_is() {
    let pools: (KnownLines, Vec<Option<f64>>) = everything(vec![
        (space("tank"), Some(400.0)),
        (space("root"), Some(100.0)),
    ]);
    let total: Graph = Graph {
        is_total: true,
        ..graph(0, &["space/tank", "space/root"])
    };
    let percent: Shown = shown(&total, &pools.0, &pools.1, true).expect("the lines are known");
    assert_eq!(factors(&percent), [0.2, 0.2]);
    assert_eq!((percent.unit, percent.top), (Unit::Percent, Some(100.0)));
    let amount: Shown = shown(&total, &pools.0, &pools.1, false).expect("the lines are known");
    assert_eq!(factors(&amount), [1.0, 1.0]);
    assert_eq!((amount.unit, amount.top), (Unit::Bytes, Some(500.0)));
}

/// One line can be the number a person looks for,
/// but not one of several.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a graph can have one headline', () => ...);
/// ```
#[test]
fn a_graph_can_have_one_headline() {
    let mut programs: Line = line("memory", "Programs", Unit::Bytes, 0);
    programs.is_headline = true;
    let mut more: Line = line("other memory", "Programs", Unit::Bytes, 0);
    more.is_headline = true;
    let files: Line = line("memory", "Files", Unit::Bytes, 0);
    let one: (KnownLines, Vec<Option<f64>>) =
        everything(vec![(files.clone(), None), (programs.clone(), None)]);
    assert_eq!(show(&one, false, false).headline, Some(1));
    let two: (KnownLines, Vec<Option<f64>>) =
        everything(vec![(files, None), (programs.clone(), None), (more, None)]);
    assert_eq!(show(&two, false, false).headline, None);
    // Alone it needs no such mark.
    let alone: (KnownLines, Vec<Option<f64>>) = everything(vec![(programs, None)]);
    assert_eq!(show(&alone, false, false).headline, None);
}

#[test]
fn memory_swap_and_graphics_memory_together_end_at_all_of_them() {
    let mut programs: Line = line("memory", "Programs", Unit::Bytes, 1);
    let mut cache: Line = line("memory", "File cache", Unit::Bytes, 1);
    let mut swap: Line = line("swap", "In use", Unit::Bytes, 2);
    let mut card: Line = line("card", "In use", Unit::Bytes, 3);
    for one in [&mut programs, &mut cache, &mut swap, &mut card] {
        one.adds_up_to = Some("memory in use");
    }
    let (all, tops): (KnownLines, Vec<Option<f64>>) = everything(vec![
        (programs, Some(64.0)),
        (cache, Some(64.0)),
        (swap, Some(16.0)),
        (card, Some(8.0)),
    ]);
    let memory: Graph = graph(0, &["memory/Programs", "memory/File cache"]);
    let of_swap: Graph = graph(1, &["swap/In use"]);
    let of_the_card: Graph = graph(2, &["card/In use"]);
    // Alone, each ends at its own size.
    for (one, end) in [(&memory, 64.0), (&of_swap, 16.0), (&of_the_card, 8.0)] {
        let alone: Shown = shown(one, &all, &tops, true).expect("the lines are known");
        assert_eq!(alone.top, Some(end));
    }
    for (parts, end) in [
        (vec![memory.clone(), of_swap.clone()], 80.0),
        (vec![memory.clone(), of_the_card.clone()], 72.0),
        (vec![memory, of_swap, of_the_card], 88.0),
    ] {
        let count: usize = parts.len() + 1;
        let together: Graph = merged(3, parts);
        for is_total in [false, true] {
            let asked: Graph = Graph {
                is_total,
                is_stacked: !is_total,
                ..together.clone()
            };
            let answer: Shown = shown(&asked, &all, &tops, true).expect("the lines are known");
            assert_eq!(answer.top, Some(end));
            assert_eq!(answer.is_stacked, !is_total);
            assert_eq!(answer.lines.len(), if is_total { 1 } else { count });
        }
    }
}
