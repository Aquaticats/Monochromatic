//! The write plan and outcome shapes of one own-file write.
//!
//! What:
//! `WritePlan` says which records to append and which complete set to write anew,
//! and `WriteOutcome` reports the file position after a successful write.
//! Why:
//! the shapes live apart from the writing steps so each file stays under the code-line budget.

/// Import the live record shape a plan carries.
use crate::appended_records::Record;
/// What:
///     `LazyCell<T, F>` is a box for a value made by the function `F` the first time someone reads it,
///     and kept from then on (its sibling `OnceCell` is filled from outside,
///     `LazyLock` works across threads).
/// Why:
///     The list of every live record is as long as the library,
///     and only a write that makes the file anew reads it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// let value: T | undefined; const get = () => value ??= make();
/// ```
use std::cell::LazyCell;

/// What:
/// `WritePlan` says which records to append and which complete set to write anew.
/// Why:
/// the same writer either adds a batch or writes the whole file under the next number.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type WritePlan = { append: Record[]; all: () => Record[]; rewriteDue: boolean };
/// ```
pub(crate) struct WritePlan<'a> {
    /// Records added by this write when appending.
    pub(crate) append: &'a [Record],
    /// Every live record when the file is written anew,
    /// collected only when such a write reads it,
    /// so that adding a batch costs the batch and not the library.
    /// `Box<dyn FnOnce() -> ...>` is any function that can be called once.
    pub(crate) all: LazyCell<Vec<Record>, Box<dyn FnOnce() -> Vec<Record> + 'a>>,
    /// Whether the more-than-half rewrite rule is due.
    pub(crate) rewrite_due: bool,
}

/// What:
/// `WriteOutcome` reports the file position after a successful write.
/// Why:
/// the caller updates its in-memory record counts and result lists from it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type WriteOutcome = { fileNumber: bigint; recordsWritten: bigint };
/// ```
pub(crate) struct WriteOutcome {
    /// Number of the file that now holds the written records.
    pub(crate) file_number: u64,
}
