//! What:
//!     The controls of `what_fits_together.rs`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! describe('whyNotMerge', () => { ... });
//! ```

/// Everything of the file under test;
/// `super` is that file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as underTest from './what_fits_together.ts';
/// ```
use super::*;
/// Lines for tests.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { line, space, thread } from './lines_for_tests.ts';
/// ```
use crate::lines_for_tests::{
    line,
    space,
    thread,
};

/// Lines of one graph share one scale,
/// and a person reads why others cannot join.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('only graphs of one unit can be merged', () => ...);
/// ```
#[test]
fn only_graphs_of_one_unit_can_be_merged() {
    let heat: Line = line("chip", "one", Unit::Celsius, 0);
    let speed: Line = line("disk", "Read", Unit::BytesPerSecond, 0);
    assert_eq!(why_not_merge(&[]).as_deref(), Some("select two or more"));
    assert_eq!(
        why_not_merge(&[vec![&heat]]).as_deref(),
        Some("select two or more")
    );
    assert_eq!(why_not_merge(&[vec![&heat], vec![&heat]]), None);
    assert_eq!(
        why_not_merge(&[vec![&heat], vec![&speed]]).as_deref(),
        Some("temperatures and speeds don't mix")
    );
}

/// A greyed-out command says why.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('what cannot be added up has a reason', () => ...);
/// ```
#[test]
fn what_cannot_be_added_up_has_a_reason() {
    let user: Line = thread(0, "User");
    let heat: Line = line("chip", "one", Unit::Celsius, 0);
    let pool: Line = space("tank");
    let why = |lines: &[&Line]| -> Option<String> {
        let drawn: Vec<Drawn> = lines.iter().map(|one| return Drawn::single(one)).collect();
        return why_not_add_up(&drawn);
    };
    assert_eq!(why(&[&user, &thread(0, "System")]), None);
    assert_eq!(
        why(&[&user, &user]).as_deref(),
        Some("has the same line twice")
    );
    assert_eq!(why(&[&user]).as_deref(), Some("only one line"));
    assert_eq!(
        why(&[&heat, &heat]).as_deref(),
        Some("temperatures don't add up")
    );
    assert_eq!(
        why(&[&user, &pool]).as_deref(),
        Some("these have no sum together")
    );
}
