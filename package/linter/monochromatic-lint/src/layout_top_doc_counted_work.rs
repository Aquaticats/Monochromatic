//! What:
//!  How much work one run of the near-miss search did,
//!  for the control that pins its cost.
//! Why:
//!  A cost has no test of its own,
//!  and a control that timed one would read this machine's load rather than the code,
//!  so a control counts the doc lines the search read instead and fails when one line is read once per line after it.
//!  Test builds only,
//!  so a release artifact carries no counter and no branch on one.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! let linesRead = 0;
//! ```

/// Import the cell the counter lives in.
use std::cell::Cell;
// What: one counter per thread, because the test runner runs several tests at once in one process.
// Why: a counter shared between tests would add two tests' work together and make both controls meaningless;
// the siblings a reader might expect are a plain `static` and a lock, and neither keeps the tests apart.
thread_local! {
    /// The doc lines the near-miss search read.
    static LINES_READ: Cell<usize> = const { Cell::new(0) };
}

/// Count one doc line the search read.
pub(crate) fn note_line() {
    LINES_READ.with(|count| return count.set(count.get() + 1));
}

/// How many doc lines the search read on this thread.
pub(crate) fn lines_read() -> usize {
    return LINES_READ.with(|count| return count.get());
}

/// Start one control from nothing counted.
pub(crate) fn reset() {
    LINES_READ.with(|count| return count.set(0));
}
