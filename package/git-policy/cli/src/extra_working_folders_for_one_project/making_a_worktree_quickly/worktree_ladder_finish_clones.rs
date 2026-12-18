//! What:
//!  The clone rung's serving step:
//! the copies,
//! the fence beside them,
//! the index written under a name of its own,
//! the write step through Git and the moment the index takes the worktree's name.
//! Why:
//!  The module that binds an add to the directories Git made is under the line limit,
//! and this is the one rung whose steps are reordered around a concurrency
//! (`doc/planning/cli-git-clone-rung-conversion-fence.md`,
//! option B).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const line = serveClones(source, fence, plan, bound, runGit, context); // throws the reason
//! ```

use crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::debug_and_warning_lines_on_standard_error::warn;
use monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::how_many_jobs_may_run_together::HostResources;
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitContext;
use crate::waits_logs_names_and_checksums_used_everywhere::recording_where_worktree_add_spent_its_time::add_timing_steps::{
    begin_step,
    end_step,
};
use crate::extra_working_folders_for_one_project::planning_a_worktree_add_and_what_git_made::worktree_add_binding::{
    Bound,
    verify_association,
};
#[cfg(feature = "measurement-routes")]
use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_clone::{
    Cloned,
    clone_tracked_files,
};
use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_clone::{
    ClonedBytes,
    clone_tracked_bytes_beside,
    leftover_report,
};
use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_clone_conversion_beside_the_clone::{
    fence_beside_the_clone,
    install_beside_the_clone,
};
use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_clone_index::PendingIndex;
use crate::running_the_real_git_program::the_repository_locations_and_worktree_command_plans_of_one_command::worktree_command_facts::AddPlan;
use crate::extra_working_folders_for_one_project::filling_one_worktree_from_the_whole_source_and_reading_the_worktrees_already_there::worktree_ladder_target::{
    Target,
    apply_difference_with_index,
    prepare_target,
};
use crate::extra_working_folders_for_one_project::filling_one_worktree_from_the_whole_source_and_reading_the_worktrees_already_there::worktree_snapshot_source::SnapshotSource;
use crate::running_the_real_git_program::what_one_ignored_file_copy_is_handed_and_answers::worktree_copy::{
    GitRunner,
    GitStatus,
};
use std::path::Path;

/// Import the tag every line of this folder's ladder work carries.
use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_ladder_finish_binding::TAG;

/// What:
///  The clone rung:
/// copy the tracked files into the destination,
/// have the fence answer,
/// write the index under a name of its own,
/// apply the tree difference,
/// write through Git every path the fence left to it,
/// and give the index the worktree's own name.
/// Why:
///   The destination is filled in place;
/// an error removes nothing:
/// the entries the run created stay,
/// are reported,
/// and Git's own checkout completes the worktree and overwrites the tracked ones.
/// The fence's two shapes put the same steps in a different order
/// (`CloneFence`):
/// beside the copies,
///  nothing is installed until the fence has answered,
///  the seed it hands the install holds no stat data for the paths Git still has to write,
///  and it is published under the worktree's own name only after that write;
/// before the copies,
///  option A′ of the fence's report,
///  every copied path is proven and the index may vouch for all of them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function serveClones(args): Promise<string>; // the checkout line; throws a reason
/// ```
pub(super) fn serve_clones(
    source: &SnapshotSource,
    fence: crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_clone_conversion_beside_the_clone::CloneFence,
    plan: &AddPlan,
    bound: &Bound,
    run_git: &mut dyn GitRunner,
    context: &GitContext,
    entries: Option<Vec<crate::running_the_real_git_program::deciding_whether_one_worktree_is_clean_enough_to_copy_from::worktree_clean_stat_verdicts::StatEntry>>,
) -> Result<String, String> {
    verify_association(bound)?;
    let target: Target = prepare_target(source, plan, context, bound)?;
    let (created, decided, pending): (
        Vec<crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_clone_paths::Created>,
        crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_clone_conversion_fence::Fence,
        Option<PendingIndex>,
    ) = clone_with_the_fence((
        source,
        fence,
        target.admin.as_path(),
        bound,
        context,
        entries,
    ))?;
    let mut index_file: Option<std::path::PathBuf> = None;
    if let Some(held) = pending.as_ref() {
        index_file = Some(held.path_in().to_path_buf());
    }
    let applied: Result<(), String> = match verify_association(bound) {
        Ok(()) => apply_difference_with_index(
            (source, &target, plan.destination.as_path(), run_git),
            index_file.as_deref(),
        ),
        Err(reason) => Err(reason),
    };
    if let Err(reason) = applied {
        // What:
        //  Complete the worktree with Git's own checkout against the index this rung wrote under its own name.
        // Why:
        //  The two-tree update refuses an entry the fence left to Git (`error: Entry 'extra.txt' not uptodate. Cannot
        //  merge.`), because that entry holds no stat data and the update verifies the entries of the paths it is about to
        //  change. Git's own `reset --hard` against the same file is the checkout the rung owes: the file holds the source's
        //  entries, so a path the target tree lacks is a tracked-then-deleted one there and the reset removes it, and a path
        //  Git must write is checked out because its entry is not up to date. The index gains the worktree's name only after
        //  that run, so a kill inside it leaves no index that could vouch for a path Git had not written; the ladder's own
        //  fallback then runs the same checkout against the published index, whose entries describe what is on disk.
        //  The run is silent because that fallback prints Git's line.
        let Some(waits) = pending else {
            // A fence that decided before the copies installed its index under the worktree's own name, so the ladder's
            // fallback runs against that file and removes what the target tree lacks by itself.
            return Err(reason);
        };
        let settled: GitStatus =
            crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_ladder_finish_git_checkout::checkout_like_git_with(
                (plan, bound, run_git),
                Some(waits.path_in()),
                true,
            );
        if !settled.succeeded() {
            warn(
                TAG,
                format!(
                    "monochromatic-git-policy-cli: {}",
                    leftover_report(created.as_slice(), plan.destination.as_path())
                )
                .as_str(),
            );
            waits.discard(&bound.admin);
            return Err(reason);
        }
        waits.publish(&bound.admin)?;
        return Err(reason);
    }
    if !decided.git_writes.is_empty() {
        let write_entered: bool = begin_step("writeConversions");
        let mut pending_index = None;
        if let Some(held) = pending.as_ref() {
            pending_index = Some(held.path_in());
        }
        let written: Result<(), String> = match pending_index {
            Some(index) => {
                crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_clone_conversion_fence_write::checkout_index_through_the_index_at(
                    (target.admin.as_path(), plan.destination.as_path(), context),
                    index,
                    decided.git_writes.as_slice(),
                    source.clean.hash_length,
                )
            }
            None => crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_clone_conversion_fence_write::write_through_git(
                target.admin.as_path(),
                plan.destination.as_path(),
                context,
                decided.git_writes.as_slice(),
                source.clean.hash_length,
            ),
        };
        end_step(write_entered);
        if let Err(reason) = written {
            discard_the_pending_index(pending, &bound.admin);
            return Err(reason);
        }
    }
    // What:
    //  The index takes the worktree's own name here, after the last write this rung makes through Git.
    // Why:
    //  A published index whose entry holds the clean form of the source's bytes makes `git status` refresh the entry instead of
    //  reporting the path (issue 6323), so a kill between the publication and the write left a worktree that vouched for
    //  bytes Git had not written. Written under a name of its own and published here, the file is not the worktree's index
    //  while that window is open, and a kill there leaves no index at all: the unfinished shape the recovery already names.
    if let Some(held) = pending {
        held.publish(&bound.admin)?;
    }
    return Ok(target.line);
}

/// What:
///  Copy the tracked files and get the fence's answer,
/// in the order the rung's fence shape names,
/// and write the index the fence's answer allows,
/// under a name of its own when the worktree's name must wait for Git's write.
/// Why:
///   The order is the option.
/// In the shipped shape the copies and the fence's remaining reads (`git ls-tree` and the decision) run together,
/// the join is taken whatever the copy's answer was,
/// and the index is installed from a seed that holds no stat data for a path Git still has to write,
///  so no step between the copy and Git's write records such a path clean;
/// the attributes and the decline were decided before any copy,
/// so a declined source never reaches this step;
/// a fence that ends the rung leaves no index at all,
///  and Git's own checkout writes the whole worktree.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function cloneWithTheFence(args): Promise<[Created[], Fence, PendingIndex?]>; // throws a reason
/// ```
pub(super) fn clone_with_the_fence(
    (source, fence, admin_path, bound, context, entries): (
        &SnapshotSource,
        crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_clone_conversion_beside_the_clone::CloneFence,
        &Path,
        &Bound,
        &GitContext,
        Option<Vec<crate::running_the_real_git_program::deciding_whether_one_worktree_is_clean_enough_to_copy_from::worktree_clean_stat_verdicts::StatEntry>>,
    )
) -> Result<
    (
        Vec<crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_clone_paths::Created>,
        crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_clone_conversion_fence::Fence,
        Option<PendingIndex>,
    ),
    String,
>{
    return match fence {
        #[cfg(feature = "measurement-routes")]
        crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_clone_conversion_beside_the_clone::CloneFence::BeforeTheClone(
            decided,
        ) => {
            let cloned: Cloned = clone_tracked_files(source, &bound.destination, &bound.admin)?;
            Ok((cloned.into_created(), decided, None))
        }
        crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_clone_conversion_beside_the_clone::CloneFence::Beside(held) => {
            // What:
            //  A source with uncommitted changes clones the paths its proof settles and lets Git write the rest.
            // Why:
            //  The index such a rung writes cannot be the source's, so the partial clone builds it from the tree and
            //  installs it under the fence's waiting name itself; the copies, the fence beside them and the write step
            //  after the tree difference are the whole rung's own.
            if source.dirty.is_some() {
                let part = crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_clone_partial::clone_the_unchanged(
                    crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_clone_partial::PartialClone {
                        context,
                        source,
                        entries,
                        destination: &bound.destination,
                        admin: &bound.admin,
                        admin_path,
                        fence: held,
                        host: HostResources::read(),
                    },
                );
                let (cloned, decided, pending): (
                    crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_clone_partial::PartCloned,
                    crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_clone_conversion_fence::Fence,
                    PendingIndex,
                ) = part?;
                return Ok((cloned.created, decided, Some(pending)));
            }
            let beside_entered: bool = begin_step("conversionBesideTheClone");
            let (cloned, answered): (
                ClonedBytes,
                Option<Result<crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_clone_conversion_fence::Fence, String>>,
            ) = clone_tracked_bytes_beside(
                source,
                entries,
                &bound.destination,
                fence_beside_the_clone(source, context, held),
            )?;
            end_step(beside_entered);
            // A fence's reason, or a pool that would not run it, ends the rung here before any index exists: Git's own
            // checkout writes the worktree.
            let decided: crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_clone_conversion_fence::Fence = match answered {
                Some(Ok(decided)) => decided,
                Some(Err(reason)) => return Err(reason),
                None => return Err(String::from("the fence beside the copies answered nothing")),
            };
            let pending: PendingIndex = install_beside_the_clone(
                (&bound.admin, admin_path),
                source,
                &decided,
                cloned.stats(),
            )?;
            Ok((cloned.into_created(), decided, Some(pending)))
        }
    };
}

/// What:
///  Remove the index this rung wrote under its own name,
/// so the record of what is on disk is Git's checkout's to write.
/// Why:
///   A rung that ends before the publication leaves the file behind,
/// and nothing but this run knows it is not the worktree's index;
/// the removal checks the identity,
///  so a name another process took stays.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// if (pending) pending.discard(admin);
/// ```
fn discard_the_pending_index(
    pending: Option<PendingIndex>,
    admin: &std::fs::File,
) {
    if let Some(held) = pending {
        held.discard(admin);
    }
}
