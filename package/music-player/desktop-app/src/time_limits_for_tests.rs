//! Holds the time a test took to a limit,
//! but only in the build a person runs.
//!
//! The ordinary suite runs unoptimized code beside other tests,
//! on machines that others use at the same time.
//! A time taken there says how busy the machine was and not how fast the player is
//! (three red release jobs on 2026-12-26).
//! So the ordinary suite prints the time and goes on.
//! A run of the speed tests alone,
//! in a release build,
//! fails when a limit is passed.
//! What does not depend on the machine,
//! such as how many songs were gone through,
//! is counted and checked in every build.
//!
//! A test that waits for something another thread does gives up only after `A_HANG`:
//! on two processors with eight tests at once,
//! waits of five and of sixty seconds ended before the work they waited for did.
//! The decision is D184 in `design/decisions.md`.

/// The length of a time.
/// What:
/// `Duration` is a span,
/// not a point on a clock (sibling:
/// `Instant`).
/// Why:
/// both what a test took and what it may take are spans.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Duration = number; // milliseconds
/// ```
use std::time::Duration;

/// What:
/// `A_HANG` is how long a test waits for something that has to come before it says that it never came.
/// Why:
/// it only ends a test that would wait for ever,
/// so it is far beyond the sixty seconds that were once too short and says nothing about how fast the player is.
/// A test that checks that nothing comes has a short wait of its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const A_HANG = 300_000; // milliseconds
/// ```
pub(crate) const A_HANG: Duration = Duration::from_secs(300);

/// What:
/// `hold_to_the_limit` prints the time and,
/// in a release build,
/// fails the test when `took` reaches `limit`.
/// `cfg!(debug_assertions)` is true in the build of the ordinary suite and false in a release build.
/// Why:
/// one place decides where a time counts,
/// so no test needs a second,
/// guessed limit for unoptimized code.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function holdToTheLimit(took: number, limit: number, what: string): void
/// ```
pub(crate) fn hold_to_the_limit(
    took: Duration,
    limit: Duration,
    what: &str,
) {
    println!("TIME {what}: {took:?}, limit {limit:?} in a release build");
    if cfg!(debug_assertions) {
        return;
    }
    assert!(
        took < limit,
        "{what} took {took:?}, over its limit of {limit:?}"
    );
}
