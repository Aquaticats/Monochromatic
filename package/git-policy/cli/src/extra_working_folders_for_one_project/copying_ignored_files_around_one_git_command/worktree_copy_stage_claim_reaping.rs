//! What:
//!  The judging of stage claims and their temporaries,
//! and the removal of the stages that interrupted copies left behind.
//! Why:
//!  A claim is the record that a stage may exist.
//! A claim whose owner is dead and whose stage no journal adopted is reaped,
//! and a stage some other command of this wrapper is filling is never reaped at all,
//! whoever the claim's owner line names:
//! the marker of the one command copying into that destination says so,
//! and a marker whose command died holds nothing.
//! A
//!  stage a copy left is a private directory this wrapper made,
//! while a stage an add left is removed only when the record of
//!  the object its creation made proves that object still stands there and holds nothing the record cannot account for
//!  (`worktree_copy_stage_made_object.rs`,
//! `worktree_copy_stage_entries_the_record_accounts_for.rs`),
//! or,
//! when that record is absent because a plain copy fills the stage,
//! when the record of the process that made the stage proves that process gone
//! (`worktree_copy_stage_maker_standing.rs`).
//! Every arm that removes looks at what stands at the name first:
//! a link,
//! a folder of another account and a path that is not its own canonical path are kept and named.
//! A stage a record does
//!  not prove is reported and never removed,
//! and the claim stays so that the next command reports it again;
//! a stage that cannot be removed is kept and named too,
//! and the pass goes on.
//! What an interrupted `git worktree add` settles to lives beside this file,
//! and is named here so one import path reaches both.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const verdicts = await judgeStageOwners(commonDir);
//! const notices = await reapJudgedStages(commonDir, verdicts);
//! ```

use crate::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_atomic_write::temporary_writer_token;
use crate::waits_logs_names_and_checksums_used_everywhere::the_failure_and_the_item_names_of_ignored_file_copies::worktree_copy_error::{
    WorktreeCopyError,
    raw_failure,
    raw_failure_of,
};
use crate::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_journal::journal_root;
use crate::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_journal_names_and_shapes::TEMPORARY_SUFFIX;
use crate::waits_logs_names_and_checksums_used_everywhere::the_failure_and_the_item_names_of_ignored_file_copies::worktree_copy_owner::token_owner_is_dead;
use crate::extra_working_folders_for_one_project::copying_ignored_files_around_one_git_command::worktree_copy_recovery_destinations::RecoveryDestinations;
use crate::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_repository_path::js_order;
use crate::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_stage_claim::claim_names;
/// What one pass does with the stage of one dead claim,
/// which lives beside this file so this one stays under the line limit.
use crate::extra_working_folders_for_one_project::copying_ignored_files_around_one_git_command::worktree_copy_stage_claim_reaping_of_a_claim::reap_the_stage_of_one_claim;
use crate::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_stage_claim_swept_files::remove_dead_temporaries;
use crate::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_stage_claim_swept_files::remove_records_nothing_claims;
use std::path::{
    Path,
    PathBuf,
};

/// Which claim owners were found dead,
/// decided before anything is removed:
/// the type lives in a file of its own (`worktree_copy_stage_claim_owner_verdicts.rs`),
/// and this file names it from there.
use crate::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_stage_claim_owner_verdicts::StageVerdicts;
use crate::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_stage_claim_record::read_claim;

/// The suffix of the file one write is made in before its own temporary takes its name:
/// a write cut off inside it leaves this rather than a temporary the sweep already knows.
pub(crate) const SCRATCH_SUFFIX: &str = ".partial";

/// What:
///  The writer's owner token in the name of the file one write was making,
/// or nothing for a name of another shape.
/// Why:
///   A write makes `<temporary>.<random>.partial` first,
/// so the temporary's own name,
/// with the writer in it,
/// is what the sweep judges before removing it;
/// a name of another shape names no writer and counts as a dead one's.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const token = scratchWriterToken(name); // stem before the last dot, parsed as a temporary name
/// ```
fn scratch_writer_token(name: &str) -> Option<String> {
    let stem: &str = name.strip_suffix(SCRATCH_SUFFIX)?;
    let (temporary, _unique) = stem.rsplit_once('.')?;
    return temporary_writer_token(temporary).map(str::to_string);
}

/// What:
///  Order two listed temporaries by name the way JavaScript's default sort does.
/// Why:
///   Which temporary is judged first,
/// and so which refusal is reported first,
/// must not depend on the directory's order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// temporaries.sort(([left], [right]) => compareJs(left, right))
/// ```
fn by_temporary_name(
    left: &(String, PathBuf),
    right: &(String, PathBuf),
) -> std::cmp::Ordering {
    return js_order(&left.0, &right.0);
}

/// What:
///  Judges the owner of every stage claim and every temporary in the journal root,
/// and changes nothing.
/// Why:
///   A command that refuses an item of another namespace older than the patience must refuse before it changes anything,
/// so every
///  owner is judged first,
/// once (sol-1 round 3,
/// P1 C),
/// and the sweep acts on the verdicts without judging again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const verdicts = await judgeStageOwners(commonDir); // throws on an expired foreign item, before any removal
/// ```
pub fn judge_stage_owners(common_dir: &Path) -> Result<StageVerdicts, WorktreeCopyError> {
    let root: PathBuf = journal_root(common_dir);
    let mut verdicts: StageVerdicts = StageVerdicts::default();
    for name in claim_names(root.as_path())? {
        let claim: PathBuf = root.join(name.as_str());
        let Some((_container, owner)) = read_claim(claim.as_path())? else {
            continue;
        };
        // A live owner's claim is its running add or copy; a claim whose owner cannot be judged is kept, too.
        if token_owner_is_dead(owner.as_deref(), claim.as_path())? {
            verdicts.record_dead_claim(name.as_str());
        }
    }
    // `match` treats an absent root as having nothing to remove.
    let listing = match std::fs::read_dir(root.as_path()) {
        Ok(listing) => listing,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(verdicts),
        Err(error) => return Err(raw_failure(&error)),
    };
    // In name order, so which temporary is judged first (and which refusal is reported first) does not depend on the directory's order.
    let mut temporaries: Vec<(String, PathBuf)> = Vec::new();
    for listed in listing {
        let entry: std::fs::DirEntry = listed.map_err(raw_failure_of)?;
        let name: String = entry.file_name().to_string_lossy().into_owned();
        if name.ends_with(TEMPORARY_SUFFIX) || name.ends_with(SCRATCH_SUFFIX) {
            temporaries.push((name, entry.path()));
        }
    }
    temporaries.sort_by(by_temporary_name);
    for (name, path) in temporaries {
        // The name is `<item>.<writer>.<unique>.tmp`; a name of another shape has no writer and counts as a dead one's.
        let writer: Option<String> = match scratch_writer_token(name.as_str()) {
            Some(token) => Some(token),
            None => temporary_writer_token(name.as_str()).map(str::to_string),
        };
        if token_owner_is_dead(writer.as_deref(), path.as_path())? {
            verdicts.record_dead_temporary(name.as_str());
        }
    }
    return Ok(verdicts);
}

/// What:
///  Accepts a finished action,
/// or one that found its directory absent,
/// and reports every other failure.
/// Why:
///   A root that was never created holds nothing to make durable,
/// while any other refusal means the durable state is
///  unknown.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// try { await action(); } catch (e) { if (e.code !== 'ENOENT') throw e; }
/// ```
pub fn absent_is_fine(outcome: std::io::Result<()>) -> Result<(), WorktreeCopyError> {
    // `match` on the failure kind: only absence is accepted.
    match outcome {
        Ok(()) => return Ok(()),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(()),
        Err(error) => return Err(raw_failure(&error)),
    }
}

/// What:
///  Removes every stage container that a dead owner's claim names and no journal does,
/// then those claims,
/// and says what it
///  removed.
/// Why:
///   A claim whose owner still runs belongs to an add or a copy between claiming and journaling,
/// so it is left whole;
///  a claimed container no journal names,
/// whose owner is dead,
/// was abandoned by a process that died.
/// A stage a copy left is removed whenever it is a private directory;
/// a stage an add left is removed only when the
///  record of the object its creation made proves that object stands there and holds nothing the record cannot account
///  for (`worktree_copy_stage_made_object.rs`),
/// and is otherwise reported and kept,
/// so nothing a person added there
///  after the kill is lost and the claim goes on naming the folder.
/// The removals are published and not flushed:
/// what they settle is the wrapper's own bookkeeping of a command that died,
/// its absence costs a repeated notice and never a byte of a person's,
/// and native Git flushes nothing for the worktree add they serve,
/// while a flush of the journal root is a commit of the whole btrfs filesystem on the
///  path of every command of the repository
/// (`SPEC.md`,
/// "Local durability follows what the remote already holds").
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const notices = await reapAbandonedStages(commonDir);
/// ```
pub fn reap_abandoned_stages(common_dir: &Path) -> Result<Vec<String>, WorktreeCopyError> {
    return reap_judged_stages(
        common_dir,
        &judge_stage_owners(common_dir)?,
        &RecoveryDestinations::EveryDestination,
    );
}

/// `reap_abandoned_stages` on verdicts that were made before the command changed anything;
/// a claim or a temporary that the verdicts
///  do not name as dead is left whole.
pub fn reap_judged_stages(
    common_dir: &Path,
    verdicts: &StageVerdicts,
    destinations: &RecoveryDestinations<'_>,
) -> Result<Vec<String>, WorktreeCopyError> {
    let root: PathBuf = journal_root(common_dir);
    let names: Vec<String> = claim_names(root.as_path())?;
    let mut notices: Vec<String> = Vec::new();
    if !names.is_empty() {
        for name in names {
            let claim: PathBuf = root.join(name.as_str());
            let Some((destination, _owner)) = read_claim(claim.as_path())? else {
                continue;
            };
            // A live owner's claim is its running add or copy; a claim whose owner cannot be judged is kept, too.
            if !verdicts.names_dead_claim(name.as_str()) {
                continue;
            }
            reap_the_stage_of_one_claim(
                common_dir,
                root.as_path(),
                claim.as_path(),
                destination.as_path(),
                destinations,
                &mut notices,
            )?;
        }
    }
    remove_dead_temporaries(root.as_path(), verdicts)?;
    remove_records_nothing_claims(root.as_path())?;
    // A claim this command moved aside leaves the record of its destination unread by every sweep, because a record of
    // an add is read through the claim beside it; settling that record is what still names the worktree.
    notices.extend(
        crate::extra_working_folders_for_one_project::copying_ignored_files_around_one_git_command::worktree_copy_records_that_name_a_worktree::settle_records_without_a_claim(
            root.as_path(),
        )?,
    );
    return Ok(notices);
}

/// Controls of the reaping against a command still filling a stage,
/// against what stands at a stage's name,
/// and against a record whose claim cannot be looked up.
#[cfg(test)]
#[path = "worktree_copy_stage_reaping_of_a_filled_stage_tests.rs"]
mod tests;
