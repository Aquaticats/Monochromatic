//! What:
//!     The controls of `names_of_graphs.rs`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! describe('nextCopy', () => { ... });
//! ```

/// Everything of the file under test;
/// `super` is that file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as underTest from './names_of_graphs.ts';
/// ```
use super::*;
/// Lines and graphs for tests.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { known, line } from './lines_for_tests.ts';
/// ```
use crate::lines_for_tests::{
    known,
    line,
};
/// What a number counts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type Unit } from '@monochromatic-dev/system-monitor';
/// ```
use monochromatic_system_monitor::Unit;

/// `#[test]` marks a test.
/// `assert_eq!` fails when the two differ,
/// like `expect(a).toEqual(b)`.
#[test]
fn a_copy_has_a_number_behind_its_name() {
    assert_eq!(original_and_number("processor#2"), Some(("processor", 2)));
    assert_eq!(original_and_number("a#b#17"), Some(("a#b", 17)));
    for no_copy in [
        "processor",
        "#2",
        "a#1",
        "a#0",
        "a#02",
        "a#+2",
        "a#x",
        "a#",
        "a#99999999999",
    ] {
        assert_eq!(original_and_number(no_copy), None, "{no_copy}");
    }
}

/// A folder can be called like a copy.
#[test]
fn a_name_the_readings_know_is_no_copy() {
    let all: KnownLines = known(vec![
        line("space", "backup#2", Unit::Bytes, 1),
        line("disk#3", "read", Unit::BytesPerSecond, 2),
    ]);
    assert_eq!(original_of("space/backup#2", &all), "space/backup#2");
    assert_eq!(original_of("space/backup#2#2", &all), "space/backup#2");
    assert_eq!(original_of("disk#3", &all), "disk#3");
    assert_eq!(original_of("disk#3#2", &all), "disk#3");
    assert_eq!(original_of("other#2", &all), "other");
    assert_eq!(original_of("other", &all), "other");
}

#[test]
fn a_new_name_is_one_that_nothing_has() {
    let mut used: HashSet<String> = HashSet::from(["a#2".to_string(), "merged/1".to_string()]);
    assert_eq!(next_copy("a", &mut used), "a#3");
    assert_eq!(next_copy("a", &mut used), "a#4");
    assert_eq!(next_copy("b", &mut used), "b#2");
    assert_eq!(next_merged(&mut used), "merged/2");
    assert_eq!(next_merged(&mut used), "merged/3");
    assert!(is_merged("merged/3") && !is_merged("merged"));
}
