//! What:
//!     The controls of `drawn_lines.rs`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! describe('drawnLines', () => { ... });
//! ```

/// Everything of the file under test;
/// `super` is that file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as underTest from './drawn_lines.ts';
/// ```
use super::*;
/// Lines and graphs for tests.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { graph, known, line, merged, space, thread, wholeThread } from './lines_for_tests.ts';
/// ```
use crate::lines_for_tests::{
    graph,
    known,
    line,
    merged,
    space,
    thread,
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

/// Two threads and a temperature.
fn everything() -> KnownLines {
    let mut lines: Vec<Line> = (0..2).flat_map(whole_thread).collect();
    lines.push(line("chip", "one", Unit::Celsius, 0));
    lines.push(line("chip", "two", Unit::Celsius, 0));
    return known(lines);
}

/// The graph of a thread as it starts.
fn thread_graph(number: i32) -> Graph {
    return graph(
        number,
        &[
            &format!("thread {number}/User"),
            &format!("thread {number}/System"),
        ],
    );
}

/// What each drawn line is made of.
fn keys<'a>(lines: &[Drawn<'a>]) -> Vec<Vec<&'a str>> {
    return lines
        .iter()
        .map(|drawn| {
            return drawn
                .lines
                .iter()
                .map(|one| return one.key.as_str())
                .collect();
        })
        .collect();
}

/// A merged graph draws every line of every graph in it,
/// and adds nothing up.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('merging keeps every line', () => ...);
/// ```
#[test]
fn merging_keeps_every_line() {
    let all: KnownLines = everything();
    let both: Graph = merged(0, vec![thread_graph(0), thread_graph(1)]);
    let lines: Vec<Drawn> = drawn_lines(&both, &all);
    assert_eq!(
        keys(&lines),
        [
            ["thread 0/User"],
            ["thread 0/System"],
            ["thread 1/User"],
            ["thread 1/System"]
        ]
    );
    assert!(lines.iter().all(|drawn| return !drawn.is_total));
}

/// Totals first and then a merge give one line for each thread,
/// and a total of the merged graph gives one for all.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a total is asked for where it is wanted', () => ...);
/// ```
#[test]
fn a_total_is_asked_for_where_it_is_wanted() {
    let all: KnownLines = everything();
    let total = |number: i32| -> Graph {
        return Graph {
            is_total: true,
            ..thread_graph(number)
        };
    };
    let of_each: Graph = merged(0, vec![total(0), total(1)]);
    assert_eq!(
        keys(&drawn_lines(&of_each, &all)),
        [
            ["thread 0/User", "thread 0/System"],
            ["thread 1/User", "thread 1/System"]
        ]
    );
    let of_all: Graph = Graph {
        is_total: true,
        ..merged(0, vec![thread_graph(0), thread_graph(1)])
    };
    let lines: Vec<Drawn> = drawn_lines(&of_all, &all);
    assert_eq!(
        keys(&lines),
        [[
            "thread 0/User",
            "thread 0/System",
            "thread 1/User",
            "thread 1/System"
        ]]
    );
    assert!(lines[0].is_total);
    // The menu still has to know what the total is made of.
    assert_eq!(lines_before_a_total(&of_all, &all).len(), 4);
}

/// A settings file can ask for a total that means nothing,
/// and then the lines stay.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('temperatures have no total', () => ...);
/// ```
#[test]
fn temperatures_have_no_total() {
    let all: KnownLines = everything();
    for keys_of_lines in [&["chip/one", "chip/two"][..], &["thread 0/User", "gone"]] {
        let asked: Graph = Graph {
            is_total: true,
            ..graph(0, keys_of_lines)
        };
        let lines: Vec<Drawn> = drawn_lines(&asked, &all);
        assert!(lines.iter().all(|drawn| return !drawn.is_total));
        assert!(!lines.is_empty());
    }
}

/// The time the processor waits is no use of it,
/// so a total leaves it out.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a total leaves out what is no part of it', () => ...);
/// ```
#[test]
fn a_total_leaves_out_what_is_no_part_of_it() {
    let mut waiting: Line = thread(0, "Waiting");
    waiting.adds_up_to = None;
    let mut lines: Vec<Line> = whole_thread(0);
    lines.push(waiting);
    let all: KnownLines = known(lines);
    let asked: Graph = Graph {
        is_total: true,
        ..graph(0, &["thread 0/User", "thread 0/Waiting", "thread 0/System"])
    };
    assert_eq!(
        keys(&drawn_lines(&asked, &all)),
        [["thread 0/User", "thread 0/System"]]
    );
}

/// A sum needs several lines that add up to the same thing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('only what adds up can be added up', () => ...);
/// ```
#[test]
fn only_what_adds_up_can_be_added_up() {
    let user: Line = thread(0, "User");
    let other: Line = thread(1, "User");
    let heat: Line = line("chip", "one", Unit::Celsius, 0);
    let pool: Line = space("tank");
    let mut waiting: Line = thread(0, "Waiting");
    waiting.adds_up_to = None;
    let add = |lines: &[&Line]| -> bool {
        let drawn: Vec<Drawn> = lines.iter().map(|one| return Drawn::single(one)).collect();
        return add_up(&drawn);
    };
    assert!(add(&[&user, &other]));
    assert!(add(&[&user, &other, &waiting]));
    assert!(!add(&[&user, &waiting]));
    assert!(!add(&[&user]));
    assert!(!add(&[&heat, &heat]));
    assert!(!add(&[&user, &other, &pool]));
    assert!(!add(&[]));
}

/// A graph can be merged with its own copy,
/// and with a total that has the same line in it.
/// A sum would count that line twice.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('no line is added up twice', () => ...);
/// ```
#[test]
fn no_line_is_added_up_twice() {
    let all: KnownLines = everything();
    let total: Graph = Graph {
        is_total: true,
        ..thread_graph(0)
    };
    for (first, count) in [(thread_graph(0), 4), (total, 3)] {
        let both: Graph = Graph {
            is_total: true,
            ..merged(9, vec![first, thread_graph(0)])
        };
        let lines: Vec<Drawn> = drawn_lines(&both, &all);
        assert!(have_a_line_twice(&lines) && !add_up(&lines));
        // Both graphs keep their lines.
        assert_eq!(lines.len(), count);
    }
    assert!(!have_a_line_twice(&drawn_lines(&thread_graph(0), &all)));
}
