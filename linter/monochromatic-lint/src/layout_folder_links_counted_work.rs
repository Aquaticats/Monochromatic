//! What:
//!  How much work one run of the folder rule did,
//!  for the controls that pin a cost.
//! Why:
//!  A cost has no test of its own,
//!  and a control that timed one would read this machine's load rather than the code,
//!  so a control counts the work instead and fails when the walk or the index is done more often,
//!  or when a walk reaches an entry its own uses do not need.
//!  Test builds only,
//!  so a release artifact carries no counter and no branch on one.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! let reverseIndexes = 0;
//! let walks = 0;
//! let reached = 0;
//! ```

/// Import the cell the counters live in.
use std::cell::Cell;
// What: one counter per thread, because the test runner runs several tests at once in one process.
// Why: a counter shared between tests would add two tests' work together and make both controls meaningless;
// the siblings a reader might expect are a plain `static` and a lock, and neither keeps the tests apart.
thread_local! {
    /// The times the reverse index of the searched graph was built.
    static REVERSE_INDEXES: Cell<usize> = const { Cell::new(0) };
    /// The times one group's uses were read backwards to their shortest routes.
    static WALKS: Cell<usize> = const { Cell::new(0) };
    /// The entries one walk reached on its way to the routes it answers.
    static REACHED: Cell<usize> = const { Cell::new(0) };
}

/// Count one building of the reverse index.
pub(crate) fn note_reverse_index() {
    REVERSE_INDEXES.with(|count| return count.set(count.get() + 1));
}

/// Count one backward walk from a group.
pub(crate) fn note_walk() {
    WALKS.with(|count| return count.set(count.get() + 1));
}

/// Count one entry a walk reached.
pub(crate) fn note_reach() {
    REACHED.with(|count| return count.set(count.get() + 1));
}

/// How many reverse indexes this thread built.
pub(crate) fn reverse_indexes() -> usize {
    return REVERSE_INDEXES.with(|count| return count.get());
}

/// How many backward walks this thread ran.
pub(crate) fn walks() -> usize {
    return WALKS.with(|count| return count.get());
}

/// How many entries the walks of this thread reached.
pub(crate) fn reached() -> usize {
    return REACHED.with(|count| return count.get());
}

/// Start one control from nothing counted.
pub(crate) fn reset() {
    REVERSE_INDEXES.with(|count| return count.set(0));
    WALKS.with(|count| return count.set(0));
    REACHED.with(|count| return count.set(0));
}
