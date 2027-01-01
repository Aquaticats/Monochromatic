//! What:
//! The deadline a control can force a listing to reach after a chosen number of checks.
//! Why:
//! Keeping the count beside the operations that arm it and consume it makes its lifetime visible.
//! Other test threads and the next unarmed listing still get the ordinary clock.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // failpoints-listing-clock.ts
//! let nextChecks: number | undefined;
//! ```

/// What:
/// `Cell` holds a count each test thread can replace or take.
/// Why:
/// A listing owns the count once it starts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// let nextChecks: number | undefined;
/// ```
use std::cell::Cell;

thread_local! {
    /// How many deadline checks the next listing's own clock lets pass before it reads as past its deadline,
    /// when a control armed one (`arm_listing_clock_after_checks`),
    /// or `None` on an ordinary run.
    static LISTING_CLOCK_CHECKS: Cell<Option<usize>> = const { Cell::new(None) };
}

/// What:
/// `pub(crate) fn arm_listing_clock_after_checks(checks: usize)` makes the next listing's own clock let this many deadline
/// checks pass,
/// and read as past its deadline from then on.
/// Why:
/// The listing's bound cannot be reached from outside without a scope of thousands of threads or a read that stalls in the
/// kernel (`AGENTS.md` rule `NLG` bans the first and no test can produce the second),
/// so a control owns the clock instead:
/// two checks cut the listing before it reads one member,
/// and three cut it after the first member of a group.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function armListingClockAfterChecks(checks: number): void
/// ```
pub(crate) fn arm_listing_clock_after_checks(checks: usize) {
    LISTING_CLOCK_CHECKS.with(|slot| {
        slot.set(Some(checks));
    });
}

/// What:
/// `pub(crate) fn take_listing_clock() -> Option<usize>` takes the count a control armed,
/// and `None` when none was armed.
/// Why:
/// The listing takes the count once when it starts,
/// so one arm reaches one listing and a listing that never used it cannot arm the next one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function takeListingClock(): number | undefined
/// ```
pub(crate) fn take_listing_clock() -> Option<usize> {
    return LISTING_CLOCK_CHECKS.with(Cell::take);
}
