//! What:
//!  How much work one run of a rule did on its allow list,
//!  for the controls that pin the cost of a lookup.
//! Why:
//!  A cost has no test of its own,
//!  and a control that timed one would read this machine's load rather than the code,
//!  so a control counts the entries a question walked instead and fails when the index is gone.
//!  Test builds only,
//!  so a release artifact carries no counter and no branch on one.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! let entriesWalked = 0; // one per entry a question read, and none when an index answers it
//! ```

/// Import the cell the counter lives in.
use std::cell::Cell;
// What: one counter per thread, because the test runner runs several tests at once in one process.
// Why: a counter shared between tests would add two tests' entries together and make both controls meaningless.
thread_local! {
    /// The entries of a list that a question read one by one.
    static ENTRIES_WALKED: Cell<usize> = const { Cell::new(0) };
}

/// Count one entry a question read.
pub(crate) fn note_entry() {
    ENTRIES_WALKED.with(|count| return count.set(count.get() + 1));
}

/// Count the entries one caller was handed to walk.
pub(crate) fn note_entries(count: usize) {
    ENTRIES_WALKED.with(|walked| return walked.set(walked.get() + count));
}

/// How many entries this thread walked.
pub(crate) fn entries_walked() -> usize {
    return ENTRIES_WALKED.with(|count| return count.get());
}

/// Start one control from nothing counted.
pub(crate) fn reset() {
    ENTRIES_WALKED.with(|count| return count.set(0));
}
