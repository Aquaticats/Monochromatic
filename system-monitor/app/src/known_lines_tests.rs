//! What:
//!     The controls of `known_lines.rs`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! describe('KnownLines', () => { ... });
//! ```

/// Everything of the file under test;
/// `super` is that file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as underTest from './known_lines.ts';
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

/// A line is found by its key,
/// and its position is the one of its readings.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a line is found by its key', () => ...);
/// ```
#[test]
fn a_line_is_found_by_its_key() {
    let all: KnownLines = known(vec![
        line("a", "one", Unit::Bytes, 0),
        line("b", "two", Unit::Bytes, 0),
    ]);
    assert_eq!(all.position("b/two"), Some(1));
    assert_eq!(
        all.get("b/two").map(|found| return found.name.as_str()),
        Some("two")
    );
    assert_eq!(all.position("gone"), None);
    assert_eq!(all.all().len(), 2);
}

/// A line that is alone in its first graph goes by the title of it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('the lines of a first graph are counted', () => ...);
/// ```
#[test]
fn the_lines_of_a_first_graph_are_counted() {
    let all: KnownLines = known(whole_thread(0));
    assert_eq!(all.count_in("thread 0"), 2);
    assert_eq!(all.count_in("thread 1"), 0);
}
