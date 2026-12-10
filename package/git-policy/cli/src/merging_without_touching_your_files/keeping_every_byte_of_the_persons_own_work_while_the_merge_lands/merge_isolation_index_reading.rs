//! What:
//!  The index read the way a merge's recovery needs it:
//!  the entries that differ from a commit,
//!  and how each stands against the old and the new side of a change.
//! Why:
//!  A staged version of a path the merge replaces has no other name,
//! so it must never be written over;
//! the
//!  straight completion and the settling of a moved branch read the same list and compare each path with the two
//!  sides it knows,
//! and the reading lives in a file of its own so the file that installs a merge stays readable.
//!
//!  Both reads are two faces of one body:
//! the awaited one a task of the runtime calls,
//! and the synchronous one a caller outside it keeps,
//!  which enters the runtime once.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const staged = await indexEntries({ place, root, oid }); const standings = changes.map((change) => standingOfIndex(entryOf(staged, change.path), change, change));
//! ```

use monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::lazy_runtime::run_on_runtime;
use crate::combining_two_versions_of_the_same_file::the_record_and_the_words_of_a_merge_in_isolation::merge_isolation_changes::{
    Change,
    parse_raw_changes,
};
use crate::combining_two_versions_of_the_same_file::the_record_and_the_words_of_a_merge_in_isolation::merge_isolation_recovery_place::RecoveryPlace;
use crate::merging_without_touching_your_files::keeping_every_byte_of_the_persons_own_work_while_the_merge_lands::merge_isolation_the_merges_paths_judged::Standing;
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::why_a_file_step_failed::RecoveryError;
use crate::running_the_real_git_program::the_word_a_typed_line_names_and_running_git_for_it::transaction_git_awaiting::run_git_checked_awaiting;
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitRequest;
use std::collections::HashMap;
use std::path::Path;

/// What:
///  How the index stands at each changed path,
///  against the two sides of the change.
/// Why:
///   The index is where a person's staged work lives,
/// and a staged version of a path the merge replaces has no other
///  name,
/// so writing the merge's entry over it would discard it with no copy
///  (`doc/planning/cli-git-merge-and-repair-route-findings-on-main.md`;
/// a cross-vendor review of the second round).
///  An entry equal to the old side is the branch's,
/// one equal to the new side is the merge's,
/// and anything else is
///  someone's staged work.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function indexStandings({ place, root, oldOid, changes }): Promise<Standing[]>;
/// ```
pub fn index_standings(
    place: &RecoveryPlace,
    root: &Path,
    old_oid: &str,
    changes: &[Change],
) -> Result<Vec<Standing>, RecoveryError> {
    return match run_on_runtime(index_standings_awaiting(place, root, old_oid, changes)) {
        Ok(found) => found,
        Err(refusal) => Err(RecoveryError(format!("{refusal}"))),
    };
}

/// What:
///  The same standings,
/// awaited by a caller that is itself a task of the runtime.
/// Why:
///   The synchronous face enters the runtime around the index read,
/// which a task cannot do.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function indexStandings({ place, root, oldOid, changes }): Promise<Standing[]>;
/// ```
pub async fn index_standings_awaiting(
    place: &RecoveryPlace,
    root: &Path,
    old_oid: &str,
    changes: &[Change],
) -> Result<Vec<Standing>, RecoveryError> {
    let staged: Vec<Change> = index_entries_awaiting(place, root, old_oid).await?;
    // One pass over the index records builds the map every changed path is then looked up in, so the index is read once
    //  for all of them rather than walked once per change (`AGENTS.md` `RG2`: both lists grow with the repository).
    let entries: HashMap<&[u8], &Change> = entries_by_path(staged.as_slice());
    let mut found: Vec<Standing> = Vec::with_capacity(changes.len());
    for change in changes {
        monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::collected_elements_looked_at::note_looked_at(1);
        found.push(standing_of_index(
            entries.get(change.path.as_slice()).copied(),
            change,
            change,
        ));
    }
    return Ok(found);
}

/// What:
///  Records of one kind by the path each one names.
/// Why:
///   Every changed path asks a list of records which one is its own;
///  the records are unbounded like the change list,
///  so the question is answered from a map built in one pass (`AGENTS.md` `RG2`)
///  instead of a walk over the records per path.
///  Both `diff-index --cached` and a `diff-tree` between two commits report each path once,
///  so a repeated path would be a malformed answer and not a pair to choose from.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const entries = new Map(staged.map((entry) => [entry.path, entry]));
/// ```
pub fn entries_by_path(staged: &[Change]) -> HashMap<&[u8], &Change> {
    let mut entries: HashMap<&[u8], &Change> = HashMap::with_capacity(staged.len());
    for entry in staged {
        monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::collected_elements_looked_at::note_looked_at(1);
        entries.insert(entry.path.as_slice(), entry);
    }
    return entries;
}

/// What:
///  The index entries that differ from a commit,
///  one per path.
/// Why:
///   Both the straight completion and the settling of a moved branch read the same list and compare each path with
///  the two sides it knows,
/// so the reading is one function.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// parseRawChanges(await git(['diff-index', '--cached', '-z', '--raw', oldOid, '--']));
/// ```
pub fn index_entries(
    place: &RecoveryPlace,
    root: &Path,
    old_oid: &str,
) -> Result<Vec<Change>, RecoveryError> {
    return match run_on_runtime(index_entries_awaiting(place, root, old_oid)) {
        Ok(found) => found,
        Err(refusal) => Err(RecoveryError(format!("{refusal}"))),
    };
}

/// What:
///  The same staged records,
/// awaited by a caller that is itself a task of the runtime.
/// Why:
///  `index_entries` enters the runtime around the read,
/// which a task cannot do.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function indexEntries({ place, root, oldOid }): Promise<Change[]>;
/// ```
pub async fn index_entries_awaiting(
    place: &RecoveryPlace,
    root: &Path,
    old_oid: &str,
) -> Result<Vec<Change>, RecoveryError> {
    let request: GitRequest = GitRequest::new(
        root,
        &[
            "diff-index",
            "--cached",
            "-z",
            "--raw",
            "--no-renames",
            "--no-abbrev",
            old_oid,
            "--",
        ],
    );
    let output = match run_git_checked_awaiting(&place.git, &request).await {
        Ok(done) => done,
        Err(error) => return Err(RecoveryError(error.to_string())),
    };
    return parse_raw_changes(output.stdout.as_slice()).map_err(RecoveryError);
}

/// What:
///  How one index entry stands against the old and the new side of a change.
/// Why:
///   An entry equal to the old side is the branch's (or the merge's,
/// for the settling of a moved branch),
/// one equal to
///  the new side is the end state,
/// and anything else is someone's staged work,
/// which has no other name and must never be written
///  over.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function standingOfIndex(entry, old, next): Standing; // absent or equal to old ? 'old' : equal to next ? 'new' : 'foreign'
/// ```
pub fn standing_of_index(
    entry: Option<&Change>,
    old: &Change,
    next: &Change,
) -> Standing {
    let Some(found) = entry else {
        return Standing::Old;
    };
    if found.new_mode == next.new_mode && found.new_oid == next.new_oid {
        return Standing::New;
    }
    if found.new_mode == old.old_mode && found.new_oid == old.old_oid {
        return Standing::Old;
    }
    return Standing::Foreign;
}

/// The reading's own controls weigh the pass they measure.
#[cfg(test)]
#[path = "merge_isolation_index_reading_tests.rs"]
mod tests;
