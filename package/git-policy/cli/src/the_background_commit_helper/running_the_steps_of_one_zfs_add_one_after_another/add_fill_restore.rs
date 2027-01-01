//! What:
//!  The fill's restore:
//!  whether it still has to run,
//!  the reset of the clone to the commit the caller asked for,
//!  the write of the paths a conversion rule reaches,
//!  and the check of every path those runs wrote.
//! Why:
//!  The clone is a snapshot of a checkout that may hold uncommitted edits and
//!  whose `HEAD` may not be the commit this add checks out,
//!  so the tree must be made equal to Git's own checkout of that commit before any name is published
//!  (`doc/planning/cli-git-zfs-dirty-main-restore-on-rung-1-design.md`,
//!  "The restore" steps 6 to 8).
//!  A resume must not run it twice:
//!  the publication takes the private index's name away,
//!  so a Git run pointed at the gone private name would read an empty index
//!  (`doc/planning/cli-git-zfs-dirty-main-restore-on-rung-1-design.md`,
//!  "What a resume finds").
//!  `add_fill.rs` runs the fill in order and would go over the file-size limit carrying the restore,
//!  and the reset runs through the btrfs rung's own `restore_dirty`,
//!  so nothing here re-implements a reset.
//!  The conversion write is `add_fill_conversion_write.rs`'s,
//!  because Git owns what a rule makes of a file,
//!  and the check is `add_fill_post_restore_check.rs`'s,
//!  because a command another session runs in the slot writes the same tree.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! if (theRestoreStillRuns(adminPath, cloneRoot, alreadyExchanged)) restoreTheClone(input);
//! ```

use super::add_route_report::end_step_with;
use crate::waits_logs_names_and_checksums_used_everywhere::recording_where_worktree_add_spent_its_time::add_timing_steps::begin_step;
use crate::extra_working_folders_for_one_project::what_one_zfs_add_asks_the_pool_proves_and_writes_down::add_fill_input_and_result::FillInput;
use crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::add_index::{
    PENDING_INDEX_NAME,
    pending_stands,
    published_stands,
};
use crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::add_route_git::RouteGit;
use crate::running_the_real_git_program::deciding_whether_one_worktree_is_clean_enough_to_copy_from::worktree_clean_content_attribute_sources::ConversionEnvironment;
use crate::running_the_real_git_program::deciding_whether_one_worktree_is_clean_enough_to_copy_from::worktree_clean_content_attribute_sources::for_context;
use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_dirty_restore::restore_dirty_carrying;
use crate::extra_working_folders_for_one_project::filling_one_worktree_from_the_whole_source_and_reading_the_worktrees_already_there::worktree_ladder_target::Target;
use crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::debug_and_warning_lines_on_standard_error::debug;
use super::add_proof_clean_removes_record::publish_clean_removes;
use super::add_proof_origin_restore_records::publish_restore_changes;
use super::add_fill_conversion_write::{
    read_the_conversion_fence,
    write_the_conversion_paths,
};
use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_clone_conversion_fence::Fence;
use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_dirty_restore_stage_git_questions::{
    StageQuestions,
    stage_questions,
};
use super::add_fill_restore_clone_changes::clone_changed_since_questions;
use super::add_fill_post_restore_check::check_the_written_paths;
use crate::extra_working_folders_for_one_project::filling_one_worktree_from_the_whole_source_and_reading_the_worktrees_already_there::worktree_snapshot_source::SnapshotSource;
use crate::linux_file_and_disk_calls::the_names_a_trash_shares_and_the_manifest_it_records::worktree_trash_manifest::TrashManifest;
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitContext;
use monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::side_by_side_threads::run_beside_caller;
use std::os::unix::ffi::OsStrExt;
use std::path::Path;

/// Tag used for diagnostics from this module.
const TAG: &str = "addFillRestore";

/// What:
///  Whether the fill's restore still has to run.
/// Why:
///  The restore edits the private index and the tree,
///  and the publication takes that index's name away,
///  so a resume that finds the worktree's own index already standing was past the restore and must not run it again:
///  a restored tree needs no second restore,
///  and a Git run pointed at the gone private name would read an empty index
///  (`doc/planning/cli-git-zfs-dirty-main-restore-on-rung-1-design.md`,
///  "What a resume finds",
///  the rows for a mounted clone with the real-name index and for the saved pointer).
///  A run resumed after the exchange is past the restore for the same reason.
pub(super) fn the_restore_still_runs(
    admin_path: &Path,
    clone_root: &Path,
    already_exchanged: bool,
) -> bool {
    if already_exchanged || published_stands(admin_path) {
        return false;
    }
    // The restore only runs against a private name that stands.
    return pending_stands(admin_path) || clone_root.join(".git").is_dir();
}

/// What:
///  Read the conversion fence of the source and the Git a restore works with.
/// Why:
///  `run_beside_caller` hands its thread one state,
///  and the read takes two.
fn read_the_fence((source, context): (&SnapshotSource, &GitContext)) -> Result<Fence, String> {
    return read_the_conversion_fence(source, context);
}

/// What:
///  The untracked paths the clone still holds.
/// Why:
///  The questions were asked before the leave-out moved paths into its trash,
///  and only paths still standing are what the clean is about to remove;
///  a path the leave-out took stays explained by its trash.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const present = untracked.filter((path) => lstatSync(join(cloneRoot, path), { throwIfNoEntry: false }));
/// ```
fn untracked_still_present(
    clone_root: &Path,
    untracked: &[Vec<u8>],
) -> Vec<Vec<u8>> {
    return untracked
        .iter()
        .filter(|path| {
            let full = clone_root.join(std::ffi::OsStr::from_bytes(path));
            return match std::fs::symlink_metadata(full) {
                Ok(_) => true,
                Err(error) => error.kind() != std::io::ErrorKind::NotFound,
            };
        })
        .cloned()
        .collect();
}

/// What:
///  The restore itself:
///  list what the clean removes,
///  set aside what a writer left,
///  and reset the clone to the commit;
///  it answers what was kept.
/// Why:
///  It is the caller's half of `run_beside_caller`,
///  so it takes its state in one value.
///
/// # Errors
/// The clean,
/// the reset or its own proof refused.
fn restore_and_name_what_was_kept(
    (input, target, fresh_proof, carried, questions_before): (
        &FillInput<'_>,
        &Target,
        bool,
        Option<TrashManifest>,
        Option<StageQuestions>,
    )
) -> Result<Option<TrashManifest>, String> {
    // What: what the clean is about to remove is asked and written down before the clean runs.
    //  `?` returns at once when Git or the record refuses, with the clone as it was.
    // Why:  An add cut off anywhere after the clean can then be shown untouched: `git status` names no empty folder,
    //  and the clean removes one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (freshProof) publishCleanRemoves(home, slot, nonce, stageQuestions(...).untracked);
    // ```
    input.stops.hold("restore")?;
    let clean_list = begin_step("zfsCleanList");
    // A look that fails proves nothing about the clone (a folder replaced by a link is one such case), so Git is asked again.
    let still_true: Option<StageQuestions> = match questions_before {
        Some(found) => match clone_changed_since_questions(input, &found) {
            Ok(false) => Some(found),
            Ok(true) => None,
            Err(error) => {
                debug(
                    TAG,
                    format!("the clone's earlier questions are asked again ({error})").as_str(),
                );
                None
            }
        },
        None => None,
    };
    let mut questions: StageQuestions = end_step_with(
        clean_list,
        match still_true {
            Some(found) => Ok(found),
            None => stage_questions(input.context, target, input.clone_root),
        },
    )?;
    let untracked: Vec<Vec<u8>> =
        untracked_still_present(input.clone_root, questions.untracked.as_slice());
    if fresh_proof {
        end_step_with(
            begin_step("zfsFillRecords"),
            publish_clean_removes(input.home, input.slot, input.nonce, untracked.as_slice()),
        )?;
    }
    let conversion: ConversionEnvironment = for_context(input.context);
    let mut runner: RouteGit<'_> = RouteGit {
        real_git: input.real_git,
        overlay: input.overlay,
    };
    let (with_kept, tracked_files_stand): (Option<TrashManifest>, bool) = end_step_with(
        begin_step("zfsRestore"),
        super::add_fill_keep_the_writers_files::set_aside_who_wrote(
            input,
            carried,
            untracked.as_slice(),
            questions.ignored.as_slice(),
        ),
    )?;
    // Git's answer about the tracked files is older than this look: a file moved aside or deleted since has to be written again.
    questions.tracked_agrees = questions.tracked_agrees && tracked_files_stand;
    end_step_with(
        begin_step("zfsRestore"),
        restore_dirty_carrying(
            input.source,
            target,
            input.clone_root,
            &mut runner,
            input.context,
            &conversion,
            Some(&questions),
        ),
    )?;
    return Ok(with_kept);
}

/// What:
///  Reset the clone to the commit the caller asked for,
///  through the btrfs rung's own restore against the private index,
///  write the paths a conversion rule reaches through Git,
///  and check every path those runs wrote.
/// Why:
///  The clone is a snapshot of a checkout that may hold uncommitted edits and
///  whose `HEAD` may not be the commit this add checks out,
///  so the tree must be made equal to Git's own checkout of that commit before any name is published
///  (`doc/planning/cli-git-zfs-dirty-main-restore-on-rung-1-design.md`,
///  "The restore" steps 6 to 8).
///  The restore runs only once the private index stands,
///  and it reads and writes
///  that file rather than the worktree's own,
///  so no run touches a name the worktree does not hold yet.
///  The reset leaves a path whose file still matches its entry,
///  so the paths a conversion rule reaches are written through Git after it,
///  and the check that follows refuses a path another session wrote there,
///  while these steps ran.
///  The conversion fence is read on a thread beside the restore,
///  because the reads need only the source and the Git context and write nothing;
///  a refusal of the restore answers first once the scope has waited for the read,
///  and a refusal of the read answers after a restore that succeeded.
///
/// # Errors
/// The restore refused:
/// the clean,
/// the reset or its own proof;
/// or the conversion write or the post-restore check refused.
pub(super) fn restore_the_clone(
    input: &FillInput<'_>,
    fresh_proof: bool,
    carried: Option<TrashManifest>,
    questions_before: Option<StageQuestions>,
) -> Result<Option<TrashManifest>, String> {
    let target: Target = Target {
        admin: input.admin_path.to_path_buf(),
        index: Some(input.admin_path.join(PENDING_INDEX_NAME)),
        pointer: input.pointer.to_vec(),
        commit: input.capture.head.clone(),
        differs: false,
        line: String::new(),
    };
    // The thread cannot be refused into silence: `run_beside_caller` reads here, before the restore, where it cannot start.
    let (read, restored): (
        std::thread::Result<Result<Fence, String>>,
        Result<Option<TrashManifest>, String>,
    ) = {
        let entered = begin_step("zfsRestoreBesideConversionFence");
        let (read, restored) = run_beside_caller(
            ((input.source, input.context), read_the_fence),
            (
                (input, &target, fresh_proof, carried, questions_before),
                restore_and_name_what_was_kept,
            ),
        );
        end_step_with(entered, (read, restored))
    };
    let with_kept: Option<TrashManifest> = restored?;
    let fence: Fence = match read {
        Ok(answer) => answer?,
        Err(payload) => std::panic::resume_unwind(payload),
    };
    let written: usize = end_step_with(
        begin_step("zfsConversions"),
        write_the_conversion_paths(
            input.source,
            input.context,
            (input.admin_path, input.clone_root),
            (input.hash_length, input.capture.index.mtime),
            fence,
        ),
    )?;
    let checked: usize = end_step_with(
        begin_step("zfsCheckWrites"),
        check_the_written_paths((input.admin_path, input.clone_root), input.hash_length),
    )?;
    if fresh_proof {
        end_step_with(
            begin_step("zfsFillRecords"),
            publish_restore_changes(
                input.home,
                input.slot,
                input.nonce,
                input.clone_root,
                input.admin_path,
                input.hash_length,
            ),
        )?;
    }
    debug(
        TAG,
        format!(
            "restored {} to {}: wrote {written} converted paths through Git and checked {checked} written paths",
            input.clone_root.display(),
            input.capture.head
        )
        .as_str(),
    );
    return Ok(with_kept);
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "add_fill_restore_tests.rs"]
mod tests;
