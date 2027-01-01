//! What:
//!  The ignored-state copy an interrupted `git worktree add` still owes,
//! made by the first command run in the worktree it fills,
//! under the bound one command holds for work it did not start.
//! Why:
//!  An add records the destination,
//! the source and the selection before real Git runs,
//! because the copy that fills the new worktree can be cut off at any instruction:
//! the stage is still being filled,
//! the stage is whole and no journal names it,
//! or the installation never ran.
//! Left alone,
//! the worktree stays unfilled and the person must remove it and add it again,
//! losing their own work in it;
//! so the first command run in that worktree stages from the recorded source and installs under the journal,
//! when the destination is still the registration the add made and its checkout is whole.
//! A command in another worktree never makes it and prints nothing about it:
//! the copy costs what the source's ignored tree costs,
//! and that command gains nothing from it,
//! while `git monochromatic-git-policy-cli doctor` names the worktree with the way on.
//! Nothing the worktree holds is overwritten:
//! the installation accepts an exact entry,
//! keeps and names an entry something wrote there after the copy claimed its stage,
//! and refuses a differing entry written there before that claim,
//! so a worktree a program wrote into still gets its copy.
//! A copy that cannot be made becomes the durable record of an unfilled worktree,
//! which every later command names,
//! rather than being staged again by each one.
//! How one such copy is made is in `worktree_copy_owed_copy_making_it.rs`,
//! and the fields its claim and records give are in `worktree_copy_owed_copy_records.rs`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const notices = await finishOwedWorktreeCopies({ commonDir, verdicts, context, stderr });
//! ```

use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitContext;
use crate::waits_logs_names_and_checksums_used_everywhere::text_time_and_records_written_like_javascript::compact_json_records::quote;
use crate::extra_working_folders_for_one_project::planning_a_worktree_add_and_what_git_made::worktree_add_binding_record::OwedSelection;
use crate::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_ceiling::CopyCeiling;
use crate::waits_logs_names_and_checksums_used_everywhere::the_failure_and_the_item_names_of_ignored_file_copies::worktree_copy_error::WorktreeCopyError;
use crate::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_journal::{
    journal_owner_is_dead,
    journal_root,
    read_pending_journals,
};
use crate::extra_working_folders_for_one_project::copying_ignored_files_around_one_git_command::worktree_copy_owed_copy_making_it::finish_one_owed_copy;
use crate::extra_working_folders_for_one_project::copying_ignored_files_around_one_git_command::worktree_copy_owed_copy_records::owed_add_of;
use crate::extra_working_folders_for_one_project::copying_ignored_files_around_one_git_command::worktree_copy_recovery_destinations::{
    RecoveryDestinations,
    Registration,
    destination_registration,
    finishes_destination,
};
use crate::extra_working_folders_for_one_project::copying_ignored_files_around_one_git_command::worktree_copy_stage_claim_owed_copy_elsewhere::copy_owed_to_another_worktree;
use crate::extra_working_folders_for_one_project::copying_ignored_files_around_one_git_command::worktree_copy_stage_claim_reaping::judge_stage_owners;
use crate::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_selection::CopySelection;
use crate::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_stage_claim::claim_names;
use crate::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_stage_claim_owner_verdicts::StageVerdicts;
use crate::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_stage_claim_record::read_claim;
use std::io::Write;
use std::path::{
    Path,
    PathBuf,
};

//region The pieces this pass reads from their own modules
use crate::extra_working_folders_for_one_project::copying_ignored_files_around_one_git_command::worktree_copy_owed_taking::remove_dead_taking_marks;

//endregion

/// What:
///  Which of an add's ignored-state copies a selection is,
/// or nothing when the selection names paths a record cannot hold.
/// Why:
///   The record has room for the two listings a source can have,
/// so a command whose copy takes named paths records no
///  copy and its worktree is named instead of filled from the wrong set.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const owed = owedSelectionOf(selection); // 'ignored' | 'main-checkout' | undefined
/// ```
pub fn owed_selection_of(selection: &CopySelection) -> Option<OwedSelection> {
    return match selection {
        CopySelection::Ignored => Some(OwedSelection::Ignored),
        CopySelection::MainCheckout => Some(OwedSelection::MainCheckout),
        CopySelection::Paths(_) => None,
    };
}
/// What:
///  Makes every copy an interrupted add still owes into the worktree this command runs in,
/// on the dead owners the verdicts named.
/// Why:
///   A live owner's add is running and its copy with it,
/// so only a dead owner's records are finished here;
/// the judgement is the sweep's own,
/// taken before anything is changed.
/// A copy into another worktree stays owed,
///  says nothing here,
///  and is named by `doctor`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const notices = await finishOwedWorktreeCopies({ commonDir, verdicts, context, stderr });
/// ```
pub fn finish_owed_worktree_copies(
    common_dir: &Path,
    verdicts: &StageVerdicts,
    destinations: &crate::extra_working_folders_for_one_project::copying_ignored_files_around_one_git_command::worktree_copy_recovery_destinations::RecoveryDestinations<'_>,
    ceiling: &CopyCeiling,
    context: &GitContext,
    stderr: &mut dyn Write,
) -> Result<Vec<String>, WorktreeCopyError> {
    let root: PathBuf = journal_root(common_dir);
    remove_dead_taking_marks(root.as_path())?;
    let names: Vec<String> = claim_names(root.as_path())?;
    if names.is_empty() {
        return Ok(Vec::new());
    }
    let mut journaled: Vec<PathBuf> = Vec::new();
    for pending in read_pending_journals(common_dir)? {
        journaled.push(pending.journal.stage_container);
    }
    let mut notices: Vec<String> = Vec::new();
    for name in names {
        if !verdicts.names_dead_claim(name.as_str()) {
            continue;
        }
        let claim: PathBuf = root.join(name.as_str());
        let Some((container, _owner)) = read_claim(claim.as_path())? else {
            continue;
        };
        let Some(add) = owed_add_of(claim.as_path(), container.as_path()) else {
            continue;
        };
        // The copy fills one worktree, and the command that runs in it is the one that waits: a command in another
        // worktree does not pay for the source's ignored state, says nothing about it, and leaves the claim whole.
        if !finishes_destination(destinations, add.destination.as_path()) {
            // What: the next claim, because this command neither copies into that worktree nor settles its claim.
            // Why: the reaping that follows this pass decides the stage, and a claim settled here would lose the only
            // record that names the folder a person is told to remove.
            continue;
        }
        // An add whose own snapshot was swapped into place owes no copy: the snapshot carried the source's whole
        // ignored state. The sweep settles the stage and records that kill left, whoever runs, so this pass says
        // nothing about a copy that no command could make.
        if crate::extra_working_folders_for_one_project::copying_ignored_files_around_one_git_command::worktree_copy_swapped_add_settlement::is_a_completed_exchange(
            claim.as_path(),
            add.container.as_path(),
        )? {
            continue;
        }
        // The same answer where a kill removed the record of the object the stage's creation made before this
        // command read the claim: the completion marker is the add's own record that it finished, so the file to
        // copy is already in the worktree and no command may name it missing.
        if crate::extra_working_folders_for_one_project::copying_ignored_files_around_one_git_command::worktree_copy_interrupted_add_settlement::the_add_finished(
            claim.as_path(),
        ) {
            continue;
        }
        let journaled_here: bool = journaled.contains(&add.container);
        if let Some(notice) =
            finish_one_owed_copy(common_dir, &add, journaled_here, ceiling, context, stderr)?
        {
            notices.push(notice);
        }
    }
    return Ok(notices);
}

/// What:
///  The lines `doctor` prints about the ignored-state copies interrupted adds still owe,
///  read from every worktree's records without making a copy or changing anything.
/// Why:
///  A command run in another worktree stays silent about them,
///  so `doctor` is where a person reads which worktrees are short of their source's ignored state,
///  and that the first command run in each worktree makes its copy.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function doctorUnfinishedCopiesReport(commonDir: string): string;
/// ```
pub(crate) fn doctor_unfinished_copies_report(common_dir: &Path) -> String {
    let root: PathBuf = journal_root(common_dir);
    let mut destinations: Vec<PathBuf> = Vec::new();
    let Ok(verdicts) = judge_stage_owners(common_dir) else {
        return String::new();
    };
    for name in claim_names(root.as_path()).unwrap_or_default() {
        if !verdicts.names_dead_claim(name.as_str()) {
            continue;
        }
        let claim: PathBuf = root.join(name.as_str());
        let Ok(Some((container, _owner))) = read_claim(claim.as_path()) else {
            continue;
        };
        let Some(add) = owed_add_of(claim.as_path(), container.as_path()) else {
            continue;
        };
        if !copy_owed_to_another_worktree(
            common_dir,
            claim.as_path(),
            add.record.as_path(),
            &RecoveryDestinations::NoWorktree,
        ) {
            continue;
        }
        destinations.push(add.destination);
    }
    for pending in read_pending_journals(common_dir).unwrap_or_default() {
        if !matches!(journal_owner_is_dead(&pending), Ok(true)) {
            continue;
        }
        if destination_registration(common_dir, pending.journal.destination_root.as_path())
            != Registration::Unregistered
        {
            destinations.push(pending.journal.destination_root);
        }
    }
    destinations.sort();
    destinations.dedup();
    let mut report: String = String::new();
    for destination in destinations {
        let shown: String = quote(destination.to_string_lossy().as_ref());
        report.push_str(
            format!(
                "git monochromatic-git-policy-cli doctor: the ignored-state copy an interrupted `git worktree add` owed {shown} is still owed; the first command run in that worktree makes it.\n"
            )
            .as_str(),
        );
    }
    return report;
}

/// Owed-copy controls stay out of the release executable.
#[cfg(test)]
#[path = "worktree_copy_owed_copy_tests.rs"]
mod tests;
