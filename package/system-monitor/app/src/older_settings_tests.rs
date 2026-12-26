//! What:
//!     The controls of `older_settings.rs`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! describe('olderSettings', () => { ... });
//! ```

/// Everything of the file under test;
/// `super` is that file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as underTest from './older_settings.ts';
/// ```
use super::*;
/// Lines and graphs for tests.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { graph } from './lines_for_tests.ts';
/// ```
use crate::lines_for_tests::graph;
/// Reading a whole file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readSettings, type Settings } from './settings.ts';
/// ```
use crate::settings::{
    Settings,
    read_settings,
};
/// Writing one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { settingsText } from './settings_text.ts';
/// ```
use crate::settings_text::settings_text;

/// Two threads that build 3 merged are one line each,
/// and come apart into the threads with both lines.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('old merged threads look the same and come apart', () => ...);
/// ```
#[test]
fn old_merged_threads_look_the_same_and_come_apart() {
    let old: Graph = Graph {
        width: 5,
        is_stacked: true,
        span: Some(60),
        ..graph(
            3,
            &["thread/0/in-use", "thread/0/waiting", "thread/1/in-use"],
        )
    };
    let now: Graph = with_totals_as_they_are_now(old);
    assert_eq!((now.id, now.width, now.span), (3, 5, Some(60)));
    assert!(now.is_stacked && !now.is_total && now.lines.is_empty());
    assert_eq!(now.merged.len(), 3);
    assert_eq!(now.merged[0].lines, ["thread/0/user", "thread/0/system"]);
    assert!(now.merged[0].is_total && now.merged[0].is_stacked);
    assert_eq!(now.merged[1].lines, ["thread/0/waiting"]);
    assert!(!now.merged[1].is_total);
}

/// A graph with one old sum alone is the total of its two lines.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('an old sum alone is a total', () => ...);
/// ```
#[test]
fn an_old_sum_alone_is_a_total() {
    let now: Graph = with_totals_as_they_are_now(graph(0, &["processor/in-use"]));
    assert!(now.is_total && now.merged.is_empty());
    assert_eq!(now.lines, ["processor/user", "processor/system"]);
}

/// Everything else stays as it is.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('other graphs stay', () => ...);
/// ```
#[test]
fn other_graphs_stay() {
    let other: Graph = graph(0, &["memory/programs", "memory/zfs-cache"]);
    assert_eq!(with_totals_as_they_are_now(other.clone()), other);
}

/// A whole file of build 3 opens without a mistake,
/// and what is written afterwards says the same.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a file of build 3 opens', () => ...);
/// ```
#[test]
fn a_file_of_build_3_opens() {
    let old: &str = r#"# mine
span_seconds = 120
used_space = "amount"

# my two threads
[[graph]]
lines = ["thread/0/in-use", "thread/1/in-use"]
width_percent = 50
height_percent = 20
stacked = true

[[graph]]
lines = ["thread/2/user", "thread/2/system"]
width_percent = 20
height_percent = 10
stacked = true
"#;
    let opened: Settings = read_settings(old).expect("the file is right");
    assert_eq!(opened.span, 120);
    assert_eq!(opened.graphs.len(), 2);
    assert_eq!(opened.graphs[0].merged.len(), 2);
    let saved: String = settings_text(&opened, old);
    assert!(saved.starts_with("# mine\n"), "{saved}");
    assert!(saved.contains("# my two threads"), "{saved}");
    assert!(!saved.contains("in-use"), "{saved}");
    assert_eq!(read_settings(&saved), Ok(opened));
}
