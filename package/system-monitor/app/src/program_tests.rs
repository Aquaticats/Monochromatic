//! What:
//!     The controls of `program.rs`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! describe('waitForTheFirstLook', () => { ... });
//! ```

/// Everything of the file under test;
/// `super` is that file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as underTest from './program.ts';
/// ```
use super::*;

/// How long the window waits in these tests.
const A_SHORT_WAIT: Duration = Duration::from_millis(50);

/// A look that never ends holds the window up for as long as it may and no longer than that.
/// How much later the computer goes on is up to the computer,
/// so the upper limit is the one of the program itself.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a look that is stuck does not keep the window closed', () => ...);
/// ```
#[test]
fn a_look_that_is_stuck_does_not_keep_the_window_closed() {
    // The sender stays alive under this name, as that of a stuck thread does.
    let (_stuck, first_look) = channel();
    let began: Instant = Instant::now();
    assert!(!wait_for_the_first_look(&first_look, A_SHORT_WAIT));
    let waited: Duration = began.elapsed();
    assert!(waited >= A_SHORT_WAIT, "{waited:?}");
    assert!(waited < LONGEST_WAIT, "{waited:?}");
}

/// A look that is over already holds nothing up.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a look that is over is not waited for', () => ...);
/// ```
#[test]
fn a_look_that_is_over_is_not_waited_for() {
    let (has_looked, first_look) = channel();
    has_looked.send(()).expect("the receiver is still there");
    let began: Instant = Instant::now();
    assert!(wait_for_the_first_look(&first_look, LONGEST_WAIT));
    let waited: Duration = began.elapsed();
    assert!(waited < LONGEST_WAIT, "{waited:?}");
}
