//! What:
//!  The synchronization of one created worktree with its source's ignored state:
//! the stage of that state,
//! its journal,
//!  the installation into the worktree the command registered,
//! and the notice naming what the copy left out.
//! Why:
//!  The destination of a copy is a path,
//! and the registration behind a path can be removed and replaced by another command
//!  between the moment real Git returned and the moment the first entry is written.
//! The binding the creating command proved is
//!  carried beside the staged payload and checked before staging and again before the first entry,
//! so a copy only ever writes into the worktree it was made for.
//! A command that ends its copy before it is whole leaves the destination to the person,
//!  who is told what to do there.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const copied = await synchronizeCreatedWorktreeNoting({ commonDir, sourceRoot, destinationRoot, binding, recorded, selection, notice });
//! ```

use crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::debug_and_warning_lines_on_standard_error::debug;
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitContext;
use crate::extra_working_folders_for_one_project::planning_a_worktree_add_and_what_git_made::worktree_add_binding_record::Binding;
use crate::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_ceiling::CopyCeiling;
use crate::waits_logs_names_and_checksums_used_everywhere::the_failure_and_the_item_names_of_ignored_file_copies::worktree_copy_error::{
    WorktreeCopyError,
    raw_failure_of,
};
use crate::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_journal::create_journal;
use crate::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_journal_names_and_shapes::PendingJournal;
use crate::extra_working_folders_for_one_project::copying_ignored_files_around_one_git_command::worktree_copy_notices::registration_changed;
use crate::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_selection::CopySelection;
use crate::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_stage::stage_ignored_snapshot_for;
use crate::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_stage_binding::verify_stage_binding;
use crate::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_stage_claim::claim_stage_for_add;
use crate::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_stage_claim_held_by_a_command::StageClaim;
use crate::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_stage_snapshot::StagedSnapshot;
use crate::extra_working_folders_for_one_project::copying_ignored_files_around_one_git_command::worktree_copy_transaction::{
    Outcome,
    SnapshotSource,
    complete_journal,
};
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  The claim this copy runs under:
/// the one the creating command recorded before real Git,
/// or,
/// when that could not be written,
/// one made here that still records the destination.
/// Why:
///   The record is what tells every other command that this worktree is being filled.
/// A claim that recorded no destination would hide a copy that is staging behind nothing,
/// so another command could stage its source's half-filled ignored state and never be told.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const claim = recorded ?? await claimStageForAdd({ commonDir, destinationRoot });
/// ```
fn claim_for_the_copy(
    recorded: Option<StageClaim>,
    common_dir: &Path,
    destination_root: &Path,
) -> Result<StageClaim, WorktreeCopyError> {
    return match recorded {
        Some(written) => Ok(written),
        None => claim_stage_for_add(common_dir, destination_root),
    };
}

/// What:
///  Stages,
/// journals and installs the ignored state of one newly created worktree.
/// Why:
///   The stage is removed if the journal cannot be created,
/// and a process that dies while staging leaves a claim,
///  so no stage survives without a record that recovery can act on.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function synchronizeCreatedWorktree({ commonDir, sourceRoot, destinationRoot, registeredRoots, gitPath }): Promise<number>;
/// ```
pub fn synchronize_created_worktree(
    context: &GitContext,
    common_dir: &Path,
    source_root: &Path,
    destination_root: &Path,
    registered_roots: &[PathBuf],
    selection: &CopySelection,
) -> Result<usize, WorktreeCopyError> {
    return synchronize_created_worktree_noting(
        context,
        common_dir,
        source_root,
        destination_root,
        registered_roots,
        selection,
        None,
        None,
        &CopyCeiling::unbounded(),
        &mut std::io::sink(),
        false,
    );
}

/// What:
///  Names the worktree of a copy that stopped at its ceiling,
/// with the copy's journal,
/// before that journal and its stage are removed.
/// Why:
///   A copy that ends leaves nothing but this record that names its worktree,
/// so it must be durable before the first removal begins;
/// and its name is the journal's,
/// which is the name the command that finishes that journal removes,
/// as this function's own doc on the write below says.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await rememberACopyThatStoppedAtItsCeiling({ commonDir, pending, destination, source, ceiling });
/// ```
pub(crate) fn remember_a_copy_that_stopped_at_its_ceiling(
    common_dir: &Path,
    pending: &PendingJournal,
    destination_root: &Path,
    source_root: &Path,
    ceiling: &CopyCeiling,
) -> Result<(), WorktreeCopyError> {
    // What: the record that names this worktree, written before the journal and the stage are removed.
    // Why: removing a stage costs as long as the tree it holds, and a kill or a failed removal inside it would
    // otherwise leave nothing that names the worktree, so the next command would call an unfilled worktree recovered;
    // the record must be durable before the first removal begins.
    // What: the record is named after this copy's journal rather than after the claim the add wrote.
    // Why: the journal outlives the claim (it is released before the ceiling is asked), and a kill after this record is
    // durable but before the journal's first removal leaves the journal whole in the staged phase. The next command
    // then installs that journal's stage, and the installation removes the record named after the journal it read
    // (`worktree_copy_transaction.rs`, the installation's own `forget_unfilled`). Under the claim's own name the
    // record would outlive a copy that installed, and every later command would say files are missing that are there.
    return crate::extra_working_folders_for_one_project::copying_ignored_files_around_one_git_command::worktree_copy_unfilled_record::remember_a_copy_that_ended(
        common_dir,
        pending.path.as_path(),
        destination_root,
        source_root,
        ceiling.stopped_sentence().as_str(),
        crate::extra_working_folders_for_one_project::copying_ignored_files_around_one_git_command::worktree_copy_unfilled_record_second_attempts::AnotherAttempt::Never,
    );
}

/// What:
///  Stages one source's ignored state,
/// installs it into one created worktree,
/// and writes a notice naming the entries the user could not read.
/// Why:
///   The notice goes to the writer the lifecycle holds for the person;
/// the count of copied entries is the result.
/// A `recorded` claim is the record the creating command wrote before real Git ran,
/// which names the stage this copy fills;
/// without one the claim is made here,
/// after Git,
/// so an interruption before it is unrecorded.
/// The `binding` is the registration real Git made for the destination;
/// every write is checked against it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function synchronizeCreatedWorktreeNoting({ commonDir, sourceRoot, destinationRoot, registeredRoots, selection, recorded, binding, notice }): Promise<number>;
/// ```
pub fn synchronize_created_worktree_noting(
    context: &GitContext,
    common_dir: &Path,
    source_root: &Path,
    destination_root: &Path,
    registered_roots: &[PathBuf],
    selection: &CopySelection,
    recorded: Option<StageClaim>,
    binding: Option<&Binding>,
    ceiling: &CopyCeiling,
    notice: &mut dyn std::io::Write,
    keep_existing_differences: bool,
) -> Result<usize, WorktreeCopyError> {
    let started: std::time::Instant = std::time::Instant::now();
    let claim: StageClaim = claim_for_the_copy(recorded, common_dir, destination_root)?;
    // The claim's own name is what a record of a copy that ended before its journal exists is published under, and the
    // claim is released once the journal names the stage, so its name is kept here. A record of a copy that ends after
    // the journal exists is published under the journal's own name instead, which is the name the command that finishes
    // that journal reads and removes.
    let claim_name: PathBuf = claim.path.clone();
    // What: the instant this machine wrote this copy's claim on its stage, read before the claim is released below.
    // Why: the installation keeps a destination entry something wrote after this moment, and the claim file is the only
    //  record of it that is gone once the journal names the stage.
    let claim_moment: Option<std::time::SystemTime> =
        crate::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_stage_claim::claim_moment(claim.path.as_path());
    // The registration is checked before the stage costs anything, so a worktree that was removed or replaced meanwhile
    // stops the copy before a byte is staged for it.
    if let Some(bound) = binding
        && let Err(reason) = verify_stage_binding(common_dir, bound)
    {
        // The record stays, so the next command reports the destination this copy did not fill.
        return Err(registration_changed(destination_root, reason.as_str()));
    }
    // `match` on staging: a failure has already removed its container, so only the claim is left to settle.
    let snapshot: StagedSnapshot = match stage_ignored_snapshot_for(
        context,
        source_root,
        claim.container(),
        registered_roots,
        selection,
        binding,
        ceiling,
    ) {
        Ok(snapshot) => snapshot,
        Err(error) => {
            // The claim and its record stay: the destination is not filled, and the next command must see that. The record
            //  says whether a later command may try the same copy again: the ceiling every such command holds does not
            //  move, and every other cause is the world's, which the person may have mended by then.
            crate::extra_working_folders_for_one_project::copying_ignored_files_around_one_git_command::worktree_copy_unfilled_record::remember_a_copy_that_ended(
                common_dir,
                claim_name.as_path(),
                destination_root,
                source_root,
                error.0.as_str(),
                crate::extra_working_folders_for_one_project::copying_ignored_files_around_one_git_command::worktree_copy_unfilled_record_second_attempts::another_attempt_of(ceiling),
            )?;
            return Err(error);
        }
    };
    // What: the entries this stage left out, written inside the container the journal now names.
    // Why: the lines belong to the person, and a command that finishes this copy after a kill reads them from here and
    // says the same ones this command would have; the record goes with the container, so nothing outlives the copy.
    crate::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_stage_left_out::record_stage_left_out(
        snapshot.stage_container.as_path(),
        &snapshot,
    )?;
    // The registration went into the container before the payload did (`stage_ignored_snapshot_for`), so a recovery
    // checks the pair the copy was made for and not the path alone, and a container killed while staging is provably this
    // copy's own.
    let staged_done: std::time::Duration = started.elapsed();
    let journaling: std::time::Instant = std::time::Instant::now();
    let pending: PendingJournal = match create_journal(common_dir, destination_root, &snapshot) {
        Ok(pending) => pending,
        Err(error) => {
            // A failed removal replaces the journal failure, as the incumbent's cleanup throws its own error there.
            std::fs::remove_dir_all(snapshot.stage_container.as_path()).map_err(raw_failure_of)?;
            // As above: the record of the unfilled destination outlives this command.
            return Err(error);
        }
    };
    debug(
        "worktreeCopyTransaction",
        format!(
            "journal created in {} ms after the stage at {} ms",
            journaling.elapsed().as_millis(),
            staged_done.as_millis()
        )
        .as_str(),
    );
    // The journal names the stage from here on, so the claim has done its work.
    claim.release()?;
    // The last check before the first entry is written: staging takes minutes, and the registration it was staged for
    // can be gone by now. The journal and stage stay pending, so the next command's recovery reports them.
    if let Some(bound) = binding
        && let Err(reason) = verify_stage_binding(common_dir, bound)
    {
        return Err(registration_changed(destination_root, reason.as_str()));
    }
    let staged_after: std::time::Duration = started.elapsed();
    // The last moment before installation: a command that finishes a copy it did not start stops here too, rather than
    //  installing a tree that cost more than its ceiling. The copy has ended, so its journal and its stage go now: a second
    //  command would stage the same tree again and stop at the same ceiling.
    if ceiling.reached()
        || crate::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_ceiling_control_switch::the_bound_has_passed_before_the_installation(
        )
    {
        remember_a_copy_that_stopped_at_its_ceiling(
            common_dir,
            &pending,
            destination_root,
            source_root,
            ceiling,
        )?;
        crate::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_journal_removal::remove_pending_journal(&pending)?;
        return Err(ceiling.stopped_error());
    }
    let staged: StagedSnapshot = snapshot.clone();
    let outcome: Outcome = complete_journal(
        pending,
        &SnapshotSource::Staged(&staged),
        ceiling,
        claim_moment,
        keep_existing_differences,
    )?;
    debug(
        "worktreeCopyTransaction",
        format!(
            "settled {} entries in {} ms: stage and journal {} ms, install and completion {} ms",
            snapshot.entries.len(),
            started.elapsed().as_millis(),
            staged_after.as_millis(),
            (started.elapsed() - staged_after).as_millis()
        )
        .as_str(),
    );
    return match outcome {
        Outcome::Installed(installed) => {
            let copied: usize = installed.copied;
            // What: the record an earlier attempt at this same copy left under the claim's own name.
            // Why: the installation keeps its record under the journal's name and forgets that one when it completes,
            // so a record a failed attempt wrote under the claim's name would outlive a copy that succeeded and keep
            // promising files that are there.
            crate::extra_working_folders_for_one_project::copying_ignored_files_around_one_git_command::worktree_copy_unfilled_record::forget_unfilled(
                claim_name.as_path(),
            )?;
            // What: the lines naming every set of entries this copy left out.
            // Why: the person learns what the new worktree does not hold and why, and a closed standard error leaves
            // nowhere to print, while the log line of the stage still names the entries.
            let left: crate::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_stage_left_out::StagedLeftOut = {
                crate::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_stage_left_out::StagedLeftOut {
                    unreadable: snapshot.unreadable.clone(),
                    uncopiable: snapshot.uncopiable.clone(),
                    unsettled: snapshot.unsettled.clone(),
                    other_file_system: snapshot.other_file_system.clone(),
                    mount_table_unreadable: snapshot.mount_table_unreadable.clone(),
                }
            };
            // What: the lines this finished copy says: the entries the worktree wrote after its claim and kept, and what
            //       the staging left out.
            // Why: the copy finished, so no record of a missing file names those entries, and these lines are the one
            //       place the person learns what the worktree holds and what it does not.
            for line in
                crate::extra_working_folders_for_one_project::copying_ignored_files_around_one_git_command::worktree_copy_lines_of_a_finished_copy::the_lines_a_finished_copy_says(
                    destination_root,
                    source_root,
                    &installed,
                    &left,
                )
            {
                // The same writer and the same silence for every line.
                let _written = notice.write_all(line.as_bytes());
            }
            Ok(copied)
        }
        Outcome::Ended(error) => Err(error),
    };
}

/// Synchronization controls stay out of the release executable.
#[cfg(test)]
#[path = "worktree_copy_synchronize_tests.rs"]
mod tests;
