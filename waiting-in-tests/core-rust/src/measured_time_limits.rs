//! What:
//!  Holds the one place that holds a measured time to a limit.
//! Why:
//!  A measured time prints in the ordinary suite and fails only in an optimized build,
//!  where speed is what the test is for (D184 in `package/music-player/design/decisions.md`).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function holdToTheLimit(took: number, limit: number, what: string): void;
//! ```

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
/// `hold_to_the_limit` prints the time and,
/// in an optimized build,
/// fails the test when `took` reaches `limit`.
/// `cfg!(debug_assertions)` is true in the build of the ordinary suite and false in an optimized build.
/// Why:
/// one place decides where a time counts,
/// so no test needs a second,
/// guessed limit for unoptimized code.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function holdToTheLimit(took: Duration, limit: Duration, what: string): void
/// ```
pub fn hold_to_the_limit(
    took: Duration,
    limit: Duration,
    what: &str,
) {
    hold_to_the_limit_when(!cfg!(debug_assertions), took, limit, what);
    return;
}

/// What:
/// `hold_to_the_limit_when` is `hold_to_the_limit` with whether the build is optimized given,
/// so both its failing and its passing side are tested in an ordinary build.
/// Why:
/// the failing side belongs only to an optimized build,
/// and a test of it runs in the ordinary suite.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function holdToTheLimitWhen(optimized: boolean, took: Duration, limit: Duration, what: string): void
/// ```
pub(crate) fn hold_to_the_limit_when(
    optimized: bool,
    took: Duration,
    limit: Duration,
    what: &str,
) {
    println!("TIME {what}: {took:?}, limit {limit:?} in a release build");
    if !optimized {
        return;
    }
    assert!(
        took < limit,
        "{what} took {took:?}, over its limit of {limit:?}"
    );
}
