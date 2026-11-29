//! What:
//!  The counts of work the crate's cost controls read,
//!  one counter for each cost a round measured.
//! Why:
//!  Each of these paths reads unbounded input,
//!  and a control that timed one would read this machine's load rather than the code,
//!  so the control counts the work the path did and fails when that work grows with the input squared.
//!  Test builds only,
//!  so a release artifact carries no counter and no branch on one.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! let foldedNodes = 0; let askedRuns = 0; let hostIndexes = 0;
//! ```

/// Import the cell the counters live in.
use std::cell::Cell;

// What: one counter per thread, because the test runner runs several tests at once in one process.
// Why: a counter shared between tests would add two tests' work together and make both controls meaningless.
thread_local! {
    /// The paragraph nodes the prose fold visited.
    static FOLDED_NODES: Cell<usize> = const { Cell::new(0) };
    /// The prose runs the break-point questions stepped over.
    static ASKED_RUNS: Cell<usize> = const { Cell::new(0) };
    /// The prose runs the searches for a break point's own run compared.
    static SEARCHED_RUNS: Cell<usize> = const { Cell::new(0) };
    /// The host position indexes a projection built.
    static HOST_INDEXES: Cell<usize> = const { Cell::new(0) };
    /// The host bytes those indexes were built over.
    static HOST_INDEX_BYTES: Cell<usize> = const { Cell::new(0) };
    /// The walks of one node's subtree any rule asked for.
    static SUBTREE_WALKS: Cell<usize> = const { Cell::new(0) };
}

/// Count one node a prose fold visited.
pub(crate) fn note_folded_node() {
    FOLDED_NODES.with(|count| return count.set(count.get() + 1));
}

/// How many nodes the prose folds of this thread visited.
pub(crate) fn folded_nodes() -> usize {
    return FOLDED_NODES.with(|count| return count.get());
}

/// Count one prose run a break-point question stepped over.
pub(crate) fn note_asked_run() {
    ASKED_RUNS.with(|count| return count.set(count.get() + 1));
}

/// How many prose runs the break-point questions of this thread stepped over.
pub(crate) fn asked_runs() -> usize {
    return ASKED_RUNS.with(|count| return count.get());
}

/// Count one prose run a search for the run at an offset compared.
pub(crate) fn note_searched_run() {
    SEARCHED_RUNS.with(|count| return count.set(count.get() + 1));
}

/// How many prose runs the searches of this thread compared.
///  A search that read every run from the first one counts one per run,
///  so a question answered by a whole-paragraph scan shows in this count.
pub(crate) fn searched_runs() -> usize {
    return SEARCHED_RUNS.with(|count| return count.get());
}

/// Count one walk of one node's subtree.
pub(crate) fn note_subtree_walk() {
    SUBTREE_WALKS.with(|count| return count.set(count.get() + 1));
}

/// How many subtree walks the rules of this thread asked for.
pub(crate) fn subtree_walks() -> usize {
    return SUBTREE_WALKS.with(|count| return count.get());
}

/// Count one host position index a projection built,
///  and the bytes it was built over.
pub(crate) fn note_host_index(bytes: usize) {
    HOST_INDEXES.with(|count| return count.set(count.get() + 1));
    HOST_INDEX_BYTES.with(|count| return count.set(count.get() + bytes));
}

/// How many host bytes the indexes of this thread were built over.
pub(crate) fn host_index_bytes() -> usize {
    return HOST_INDEX_BYTES.with(|count| return count.get());
}

/// How many host position indexes the projections of this thread built.
pub(crate) fn host_indexes() -> usize {
    return HOST_INDEXES.with(|count| return count.get());
}

/// Start one control from nothing counted.
pub(crate) fn reset() {
    FOLDED_NODES.with(|count| return count.set(0));
    ASKED_RUNS.with(|count| return count.set(0));
    SEARCHED_RUNS.with(|count| return count.set(0));
    HOST_INDEXES.with(|count| return count.set(0));
    HOST_INDEX_BYTES.with(|count| return count.set(0));
    SUBTREE_WALKS.with(|count| return count.set(0));
}
