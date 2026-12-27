//! What:
//!  Counts the work a keystroke and an index build do while the crate's tests run.
//! Why:
//!  D184 holds that a time decides nothing in the ordinary suite,
//!  because the computers that run it are shared and loaded unpredictably.
//!  What does not depend on the machine is counted instead:
//!  normalized titles tested,
//!  postings recorded or copied,
//!  and text entries copied.
//!  The module is compiled into test builds only,
//!  so the released search carries no counter and no branch on one.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! let trackTitlesTested = 0;
//! let postingsRecorded = 0;
//! let textEntriesCopied = 0;
//! ```

/// Import the cell type that holds one counter per thread.
/// What:
///     `Cell<usize>` is a whole-number box that can be read and replaced through a shared reference,
///     with no lock (its siblings `AtomicUsize` and `Mutex<usize>` allow several threads at once).
/// Why:
///     each test thread counts its own work,
///     so another test running in the same process cannot change this test's figures.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a module-level number per worker thread
/// ```
use std::cell::Cell;

// What:     `thread_local! { ... }` declares one set of values for each thread that uses them.
//           Each `static` below is a counter with its own name.
// Why:      Nextest gives each test its own process, and `cargo test` shares one process between
//           several test threads; a counter per thread stays correct in both.
//
// In TS you'd write (pseudocode):
// ```ts
// const counters = new WeakMap<Thread, { titles: number; postings: number; copied: number }>();
// ```
thread_local! {
    /// Normalized track titles tested against a query or ranked for an answer.
    static TRACK_TITLES_TESTED: Cell<usize> = const { Cell::new(0) };
    /// Postings recorded,
    /// pushed into a bucket or copied into a merged part.
    static POSTINGS_RECORDED: Cell<usize> = const { Cell::new(0) };
    /// Text arena entries copied into another arena.
    static TEXT_ENTRIES_COPIED: Cell<usize> = const { Cell::new(0) };
}

/// What:
///  The counts one operation collected on this thread.
/// Why:
///  a test reads all three after one call and compares them with the same call at a larger library size.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Counts = { trackTitlesTested: number; postingsRecorded: number; textEntriesCopied: number };
/// ```
#[derive(Debug)]
pub(crate) struct Counts {
    /// Normalized track titles tested.
    pub(crate) track_titles_tested: usize,
    /// Postings recorded,
    /// pushed or copied.
    pub(crate) postings_recorded: usize,
    /// Text arena entries copied.
    pub(crate) text_entries_copied: usize,
}

/// What:
///  `reset` sets every counter of this thread back to zero.
/// Why:
///  one test measures several operations one after another,
///  and each operation must start from zero.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function reset() { trackTitlesTested = 0; postingsRecorded = 0; textEntriesCopied = 0; }
/// ```
pub(crate) fn reset() {
    // Zero each thread-local counter through its own `Cell`.
    TRACK_TITLES_TESTED.with(|count| return count.set(0));
    POSTINGS_RECORDED.with(|count| return count.set(0));
    TEXT_ENTRIES_COPIED.with(|count| return count.set(0));
}

/// What:
///  `note_track_title_tested` counts one normalized track title tested.
/// Why:
///  every query scan and every one-character answer ranking tests titles of the library's bucket members,
///  so this count shows how the work grows with the library.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function noteTrackTitleTested() { trackTitlesTested += 1; }
/// ```
pub(crate) fn note_track_title_tested() {
    // Add one to this thread's tested-title count.
    TRACK_TITLES_TESTED.with(|count| return count.set(count.get() + 1));
}

/// What:
///  `note_postings_recorded` counts one bucket posting recorded,
///  pushed or copied.
/// Why:
///  building the index prepares every word-start key and moves it into a part's buckets,
///  and a tail merge copies those postings into one merged part.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function notePostingsRecorded() { postingsRecorded += 1; }
/// ```
pub(crate) fn note_postings_recorded() {
    // Add one to this thread's posting count.
    POSTINGS_RECORDED.with(|count| return count.set(count.get() + 1));
}

/// What:
///  `note_text_entries_copied` counts `entries` text arena entries copied into another arena.
/// Why:
///  a merged part copies every source track's path and normalized title into new arenas,
///  and that copy grows with the library unless a copy is repeated for each track.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function noteTextEntriesCopied(entries: number) { textEntriesCopied += entries; }
/// ```
pub(crate) fn note_text_entries_copied(entries: usize) {
    // Add the copied entry count to this thread's total.
    TEXT_ENTRIES_COPIED.with(|count| return count.set(count.get() + entries));
}

/// What:
///  `counts` reads all three counters of this thread.
/// Why:
///  a test compares complete count records before and after one operation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function counts(): Counts { return { trackTitlesTested, postingsRecorded, textEntriesCopied }; }
/// ```
pub(crate) fn counts() -> Counts {
    // Read each thread-local counter and build the record.
    return Counts {
        track_titles_tested: TRACK_TITLES_TESTED.with(|count| return count.get()),
        postings_recorded: POSTINGS_RECORDED.with(|count| return count.get()),
        text_entries_copied: TEXT_ENTRIES_COPIED.with(|count| return count.get()),
    };
}
