//! What:
//!     The controls of `graph_names.rs`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! describe('titleOf', () => { ... });
//! ```

/// Everything of the file under test;
/// `super` is that file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as underTest from './graph_names.ts';
/// ```
use super::*;
/// Lines for tests.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { known, line, wholeThread } from './lines_for_tests.ts';
/// ```
use crate::lines_for_tests::{
    known,
    line,
    whole_thread,
};
/// What a number counts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type Unit } from '@monochromatic-dev/system-monitor';
/// ```
use monochromatic_system_monitor::Unit;

/// Two network cards with two directions each,
/// and a sensor.
fn lines() -> KnownLines {
    return known(vec![
        line("wlan0", "Down", Unit::BytesPerSecond, 0),
        line("wlan0", "Up", Unit::BytesPerSecond, 0),
        line("eth0", "Down", Unit::BytesPerSecond, 0),
        line("eth0", "Up", Unit::BytesPerSecond, 0),
        line("disk", "Composite", Unit::Celsius, 0),
    ]);
}

/// Some of these lines as a graph draws them.
fn drawn<'a>(
    all: &'a KnownLines,
    positions: impl IntoIterator<Item = usize>,
) -> Vec<Drawn<'a>> {
    return positions
        .into_iter()
        .map(|position| return Drawn::single(&all.all()[position]))
        .collect();
}

/// The total of some of them.
fn total(
    all: &KnownLines,
    positions: std::ops::Range<usize>,
) -> Drawn<'_> {
    return Drawn {
        lines: all.all()[positions].iter().collect(),
        is_total: true,
    };
}

/// A graph as it starts has the title of its first graph.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a graph that was never changed keeps its title', () => ...);
/// ```
#[test]
fn a_graph_that_was_never_changed_keeps_its_title() {
    let all: KnownLines = lines();
    let card: Vec<Drawn> = drawn(&all, 0..2);
    assert_eq!(title_of(&card, &all), "Title of wlan0");
    assert_eq!(name_of(&card[0], &card, &all), "Down");
    // The only line of a graph needs no name of its own.
    assert_eq!(title_of(&drawn(&all, [4]), &all), "Title of disk");
}

/// A line taken out of its graph says where it is from.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a single line says where it is from', () => ...);
/// ```
#[test]
fn a_single_line_says_where_it_is_from() {
    let all: KnownLines = lines();
    assert_eq!(title_of(&drawn(&all, [1]), &all), "Title of wlan0: Up");
}

/// A merged graph names what it holds,
/// and each of its lines says whose it is.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a merged graph names what it holds', () => ...);
/// ```
#[test]
fn a_merged_graph_names_what_it_holds() {
    let all: KnownLines = lines();
    let both: Vec<Drawn> = drawn(&all, 0..4);
    assert_eq!(title_of(&both, &all), "Title of wlan0, eth0");
    let names: Vec<String> = both
        .iter()
        .map(|one| return name_of(one, &both, &all))
        .collect();
    assert_eq!(
        names,
        [
            "Title of wlan0: Down",
            "Title of wlan0: Up",
            "Title of eth0: Down",
            "Title of eth0: Up"
        ]
    );
    let with_a_sensor: Vec<Drawn> = drawn(&all, 3..5);
    assert_eq!(
        name_of(&with_a_sensor[1], &with_a_sensor, &all),
        "Title of disk"
    );
}

/// A total always says that it is one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a total says so', () => ...);
/// ```
#[test]
fn a_total_says_so() {
    let all: KnownLines = known((0..5).flat_map(whole_thread).collect());
    let of_two: Vec<Drawn> = vec![total(&all, 0..2), total(&all, 2..4)];
    assert_eq!(title_of(&of_two[..1], &all), "Title of thread 0 total");
    assert_eq!(
        name_of(&of_two[1], &of_two, &all),
        "Title of thread 1 total"
    );
    assert_eq!(title_of(&of_two, &all), "Title of thread 0, 1");
    assert_eq!(
        title_of(&[total(&all, 0..4)], &all),
        "Total of Title of thread 0, 1"
    );
    assert_eq!(
        title_of(&[total(&all, 0..10)], &all),
        "Total of Title of thread 0, 1 and 3 more"
    );
}

/// A title lists three graphs at most.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('many graphs are counted', () => ...);
/// ```
#[test]
fn many_graphs_are_counted() {
    let all: KnownLines = known((0..5).flat_map(whole_thread).collect());
    assert_eq!(
        title_of(&drawn(&all, 0..10), &all),
        "Title of thread 0, 1 and 3 more"
    );
    assert_eq!(
        title_of(&drawn(&all, 0..6), &all),
        "Title of thread 0, 1, 2"
    );
}

/// Titles that differ in one word share the others,
/// which leaves room for a value beside them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('titles share the words they have in common', () => ...);
/// ```
#[test]
fn titles_share_the_words_they_have_in_common() {
    for (titles, text) in [
        (&["Thread 1", "Thread 12"][..], "Thread 1, 12"),
        (&["Thread 1 clock", "Thread 2 clock"], "Thread 1, 2 clock"),
        (&["nvme0n1 temp", "sda temp"], "nvme0n1, sda temp"),
        (&["nvme0n1", "sda"], "nvme0n1, sda"),
        (&["Processor", "Thread 1"], "Processor, Thread 1"),
        (
            &["Memory 1 temp", "Thread 1 clock"],
            "Memory 1 temp, Thread 1 clock",
        ),
        (
            &["Thread 1", "Thread 2", "Thread 3", "Thread 4"],
            "Thread 1, 2 and 2 more",
        ),
        (
            &["a clock", "b clock", "c clock", "d clock"],
            "a clock, b clock and 2 more",
        ),
        (&["same", "same"], "same, same"),
    ] {
        assert_eq!(listed(titles), text);
    }
}

/// A small graph leaves out only what its title says already.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('short names leave out what the title says', () => ...);
/// ```
#[test]
fn short_names_leave_out_what_the_title_says() {
    for (title, names, short) in [
        (
            "Thread 1, 12",
            &["Thread 1: User", "Thread 12: User"][..],
            &["1: User", "12: User"][..],
        ),
        (
            "Thread 1, 12",
            &["Thread 1 total", "Thread 12 total"],
            &["1 total", "12 total"],
        ),
        // "54 degrees at 1" says nothing under a title without the word.
        (
            "Memory temp",
            &["Sensor 1", "Sensor 2"],
            &["Sensor 1", "Sensor 2"],
        ),
        // The last word stays, or nothing would be left.
        (
            "Memory",
            &["Memory", "Memory bus"],
            &["Memory", "Memory bus"],
        ),
        ("wlan0", &["Down", "Up"], &["Down", "Up"]),
    ] {
        let whole: Vec<String> = names.iter().map(|name| return name.to_string()).collect();
        assert_eq!(short_names(&whole, title), short);
    }
}
