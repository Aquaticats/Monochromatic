//! What:
//!  The lines the origin cleanup prints,
//!  and the rule that decides when a blocked record speaks.
//! Why:
//!  The project decided the look prints one line when it destroys a snapshot and one when a record's reason changes,
//!  and stays silent while nothing changed
//!  (`doc/decision/cli-git-zfs-clone-worktree-records-seven-answers.md`,
//!  "How often a pending origin cleanup speaks").
//!  The reason is the code and the detail a person acts on:
//!  the two counts for a dependency,
//!  the mark for a deferral,
//!  the errno for a refusal,
//!  and the record's own words for an unproved identity.
//!  A record's bytes are never printed,
//!  because the record holds another slot's path.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! console.error(lineOfADestruction(name));
//! if (reasonChanged(previous, next)) console.error(lineOfABlock(next, detail));
//! ```

use crate::removing_a_worktree_clone_and_settling_what_it_leaves::reading_and_writing_the_record_of_an_owed_snapshot_cleanup::origin_cleanup_record::{
    CleanupBlock,
    OriginCleanupRecord,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::reading_and_writing_the_record_of_an_owed_snapshot_cleanup::origin_cleanup_refusal::CleanupRefusal;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::reading_and_writing_the_record_of_an_owed_snapshot_cleanup::origin_cleanup_words::BlockReason;
use std::path::Path;

/// What:
///  The line one destroyed snapshot prints.
/// Why:
///  It names the snapshot that is gone and what the checkout kept,
///  which is the whole report the project decided outlives the cleanup.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// lineOfADestruction('pool/checkout@git-worktree-clone-origin-4f0c…');
/// ```
pub fn line_of_a_destruction(snapshot: &str) -> String {
    return format!(
        "the origin cleanup destroyed the snapshot `{snapshot}`; the checkout keeps every other snapshot it holds, and this line is the whole report of that destruction."
    );
}

/// What:
///  The line one blocked record prints when its reason changed.
/// Why:
///  A person reads which snapshot is pinned,
///  why,
///  and where the record that holds the cleanup stands.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// lineOfABlock(record, detail);
/// ```
pub fn line_of_a_block(
    record: &OriginCleanupRecord,
    path: &Path,
    detail: &str,
) -> String {
    let reason: &str = match record.block {
        Some(held) => held.reason.clause(),
        None => "blocked",
    };
    return format!(
        "the origin cleanup of the snapshot `{}` is not finished: {reason} ({detail}); the record at {} keeps the work, a later worktree command tries it again, and nothing expires it.",
        record.full_snapshot_name(),
        path.display()
    );
}

/// What:
///  The line one record this reader refuses prints.
/// Why:
///  The project decided a record that cannot be read is refused and named,
///  and nothing is changed or destroyed on its word.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// lineOfARefusal(name, refusal, path);
/// ```
pub fn line_of_a_refusal(
    name: &str,
    refusal: &CleanupRefusal,
    path: &Path,
) -> String {
    return format!(
        "the origin cleanup record `{name}` cannot be used, so nothing was destroyed: {}",
        refusal.message(path)
    );
}

/// Later worktree commands can only process a readable, private cleanup record.
const REPAIR_RECORD: &str = "Correct the reported problem with the record or its folder. A later successful worktree command can then retry the cleanup.";

/// What:
///  The line for a destroyed snapshot whose cleanup record could not be removed.
/// Why:
///  The snapshot was destroyed before the record removal was refused,
///  so the line names the destruction and keeps the actual refusal instead of claiming nothing was destroyed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// lineOfARecordLeftAfterDestruction(snapshot, path, refusal.words());
/// ```
pub(crate) fn line_of_a_record_left_after_destruction(
    snapshot: &str,
    path: &Path,
    said: &str,
) -> String {
    return format!(
        "the origin snapshot `{snapshot}` was destroyed, but its cleanup record at {} could not be removed ({said}). {REPAIR_RECORD}",
        path.display()
    );
}

/// What:
///  The line for an absent snapshot whose cleanup record could not be removed.
/// Why:
///  No snapshot was destroyed by this attempt,
///  and the record's own refusal does not prove that the snapshot stays.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// lineOfARecordLeftAfterAbsence(path, refusal.words());
/// ```
pub(crate) fn line_of_a_record_left_after_absence(
    path: &Path,
    said: &str,
) -> String {
    return format!(
        "the origin cleanup found the snapshot it named already absent, but its cleanup record at {} could not be removed ({said}). {REPAIR_RECORD}",
        path.display()
    );
}

/// State the observed blocker independently of whether this command could record it.
pub(crate) fn the_blocked_attempt(
    snapshot: &str,
    reason: BlockReason,
    detail: &str,
) -> String {
    return format!(
        "the origin cleanup of the snapshot `{snapshot}` is not finished because {} ({detail}).",
        reason.clause()
    );
}

/// What:
///  The line for a blocked attempt whose updated cleanup record could not be written.
/// Why:
///  The snapshot is still pinned or marked and the record on disk stands as it was,
///  so the line keeps the true block and names the write failure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// lineOfABlockWhoseRecordCouldNotBeWritten(snapshot, reason, detail, path, refusal.words());
/// ```
pub(crate) fn line_of_a_block_whose_record_could_not_be_written(
    snapshot: &str,
    reason: BlockReason,
    detail: &str,
    path: &Path,
    said: &str,
) -> String {
    return format!(
        "{} Its updated record at {} could not be written ({said}). {REPAIR_RECORD}",
        the_blocked_attempt(snapshot, reason, detail),
        path.display()
    );
}

/// What:
///  The outcome line for an attempt that found its snapshot already absent.
/// Why:
///  An absence proof destroyed no snapshot,
///  and a later record failure must not claim a destruction this attempt did not make.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// lineOfAnAbsentSnapshotAttempt();
/// ```
pub(crate) fn line_of_an_absent_snapshot_attempt() -> String {
    return String::from(
        "the origin cleanup found the snapshot it named already absent, so this attempt destroyed no snapshot.",
    );
}

/// What:
///  Whether one record's reason differs from the one before it,
///  which is when a blocked record prints.
/// Why:
///  The reason is the code and the detail together:
///  one clone becoming two prints,
///  the same count read again does not,
///  and a record that goes from blocked to destroyed prints the destruction's line instead.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const speaks = reasonChanged(previous, next);
/// ```
pub fn the_reason_changed(
    previous: Option<&OriginCleanupRecord>,
    next: &OriginCleanupRecord,
) -> bool {
    let before: Option<CleanupBlock> = match previous {
        Some(held) => held.block,
        None => None,
    };
    return before != next.block;
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "origin_cleanup_lines_tests.rs"]
mod tests;
