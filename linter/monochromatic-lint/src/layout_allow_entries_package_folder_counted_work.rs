//! What:
//!  How much work one read did on the names a gap could have left beside a folder and on the names the package folder holds,
//!  for the controls that pin the cost.
//! Why:
//!  The gap is bounded only by the list file's four mebibytes,
//!  so the read must stay linear in the line,
//!  and a control that timed it would read this machine's load rather than the code,
//!  so a control counts the names the file system was asked about and the listings of the package folder,
//!  and fails when either grows with the gap or with the number of lines.
//!  Test builds only,
//!  so a release artifact carries no counter and no branch on one.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! let candidateNames = 0;
//! let folderListings = 0;
//! ```

/// Import the cell the counters live in.
use std::cell::Cell;
// What: one counter per thread, because the test runner runs several tests at once in one process.
// Why: a counter shared between tests would add two tests' work together and make both controls meaningless.
thread_local! {
    /// The names of a written folder that one read asked the file system about.
    static CANDIDATE_NAMES: Cell<usize> = const { Cell::new(0) };
    /// The times a read listed a folder to learn the longest name it holds.
    static FOLDER_LISTINGS: Cell<usize> = const { Cell::new(0) };
    /// The times a read listed a folder to learn whether it holds a module file.
    static MODULE_FILE_LISTINGS: Cell<usize> = const { Cell::new(0) };
    /// The names a reading built out of a written folder text.
    static OFFERED_NAMES: Cell<usize> = const { Cell::new(0) };
}

/// Count one name a read asked the file system about.
pub(crate) fn note_candidate_name() {
    CANDIDATE_NAMES.with(|count| return count.set(count.get() + 1));
}

/// How many names the reads of this thread asked the file system about.
pub(crate) fn candidate_names() -> usize {
    return CANDIDATE_NAMES.with(|count| return count.get());
}

/// Count one name a reading built out of a written folder text.
pub(crate) fn note_offered_name() {
    OFFERED_NAMES.with(|count| return count.set(count.get() + 1));
}

/// How many names the readings of this thread built out of a written folder text.
pub(crate) fn offered_names() -> usize {
    return OFFERED_NAMES.with(|count| return count.get());
}

/// Count one listing of a folder for the longest name it holds.
pub(crate) fn note_folder_listing() {
    FOLDER_LISTINGS.with(|count| return count.set(count.get() + 1));
}

/// How many times the reads of this thread listed a folder for the longest name it holds.
pub(crate) fn folder_listings() -> usize {
    return FOLDER_LISTINGS.with(|count| return count.get());
}

/// Count one listing of a folder for whether it holds a module file.
pub(crate) fn note_module_file_listing() {
    MODULE_FILE_LISTINGS.with(|count| return count.set(count.get() + 1));
}

/// How many times the reads of this thread listed a folder for whether it holds a module file.
pub(crate) fn module_file_listings() -> usize {
    return MODULE_FILE_LISTINGS.with(|count| return count.get());
}

/// Start one control from nothing counted.
pub(crate) fn reset() {
    CANDIDATE_NAMES.with(|count| return count.set(0));
    FOLDER_LISTINGS.with(|count| return count.set(0));
    MODULE_FILE_LISTINGS.with(|count| return count.set(0));
    OFFERED_NAMES.with(|count| return count.set(0));
}
