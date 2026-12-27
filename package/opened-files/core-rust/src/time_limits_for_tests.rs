//! Holds the limit a test waits for something another thread does,
//! so a missing answer ends only a test that would wait for ever.
//!
//! The Windows and Linux test files share this one limit.
//! A test that waits for something that has to come gives up only after `A_HANG`:
//! on two processors with eight tests at once,
//! waits of five and of sixty seconds ended before the work they waited for did.
//! A test that checks that nothing comes has a short wait of its own.
//! The decision is D184 in `package/music-player/design/decisions.md`.

/// The length of a time.
/// What:
/// `Duration` is a span,
/// not a point on a clock (sibling:
/// `Instant`).
/// Why:
/// the limit is a span.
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
/// so it is far beyond the sixty seconds that were once too short and says nothing about how fast the crate is.
/// A test that checks that nothing comes has a short wait of its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const A_HANG = 300_000; // milliseconds
/// ```
pub(crate) const A_HANG: Duration = Duration::from_secs(300);
