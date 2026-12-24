//! A count,
//! for tests,
//! of the tracks the current thread has gone through
//!
//! What:
//!     each place that goes through a whole list of tracks tells this counter how many it went through.
//! Why:
//!     the controller's thread also fills the ring the sound plays from,
//!     so no step of it may go through the whole library (rule DSK:
//!     count the work,
//!     do not only time it).
//!     Outside the test build nothing is counted.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! let walked = 0; export const noteWalked = (count: number) => { walked += count; };
//! ```

#[cfg(test)]
/// What:
///     `thread_local!` is a macro that gives every thread its own copy of the variable inside it,
///     and `Cell<u64>` is a box around an unsigned 64-bit number (not `u32`,
///     which a million tracks walked
///     a few thousand times would overflow,
///     and not `usize`,
///     whose width depends on the computer)
///     that can be changed through a shared reference.
/// Why:
///     a test reads what its own thread walked,
///     whatever the other threads do meanwhile.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// let walked = 0; // one per worker
/// ```
mod counter {
    /// What:
    ///     `use std::cell::Cell;` brings in `Cell`,
    ///     the standard library's box whose content
    ///     can be replaced through a shared reference.
    /// Why:
    ///     the counter is changed from functions that only borrow things.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // Built in, so there is nothing to import: let walked = 0;
    /// ```
    use std::cell::Cell;

    thread_local! {
        /// The tracks this thread has gone through.
        pub(super) static WALKED: Cell<u64> = const { Cell::new(0) };
    }
}

/// What:
///     `note(count)` adds `count` tracks to this thread's counter in a test build,
///     and does nothing in any other build.
/// Why:
///     every walk over a list reports itself here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function note(count: number): void
/// ```
pub(crate) fn note(count: usize) {
    // What:     `#[cfg(test)]` keeps the next statement only in a test build.
    //           `.with(|walked| ...)` hands this thread's box to the closure, `.get()` reads it and `.set(...)` writes it.
    //           `count as u64` widens the number.
    // Why:      count this walk.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // walked += count;
    // ```
    #[cfg(test)]
    counter::WALKED.with(|walked| return walked.set(walked.get() + count as u64));
    // What:     `#[cfg(not(test))]` keeps the next statement only outside tests; `let _ = count;` reads the number and drops it.
    // Why:      the parameter counts as used, so the compiler does not warn.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // // nothing
    // ```
    #[cfg(not(test))]
    let _ = count;
}

/// What:
///     `taken()` returns what this thread has counted and starts again at zero.
/// Why:
///     a test measures one step of the controller at a time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function taken(): number
/// ```
#[cfg(test)]
pub(crate) fn taken() -> u64 {
    // What:     `.replace(0)` writes zero and returns what was there; this last line has no `;`, so it is the result.
    // Why:      read and reset in one step.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const was = walked; walked = 0; return was;
    // ```
    return counter::WALKED.with(|walked| return walked.replace(0));
}
