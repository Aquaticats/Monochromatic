//! What:
//!  Which forwarded invocations the linked-worktree ignored-state copy applies to,
//!  and the runs that answer them:
//!  the plain start of real Git,
//!  the settled run that copies around it,
//!  and the removal a subvolume destroy answers.
//! Why:
//!  A command that creates a worktree must copy the ignored state once real Git returns,
//!  and a command run from a linked worktree must first recover a copy a dead process left;
//!  replacing the process with Git would drop both duties,
//!  so these invocations run Git as a child.
//!  No lock is held:
//!  concurrent commands never wait for one another.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! await runGitWithWorktreeCopy({ args, gitPath, identity, command, environment });
//! ```

/// Import the record written before a typed removal and the ending after it.
/// What:
///     `before_a_typed_removal` and `after_a_typed_removal` stand around one run of real Git.
/// Why:
///     Git stops part way at a folder without the write bit and ends the registration all the same.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { beforeATypedRemoval, afterATypedRemoval } from './aTypedRemoval';
/// ```
use crate::what_happens_when_you_type_a_command::reading_a_typed_command_and_deciding_what_runs::a_typed_removal_and_what_git_leaves_of_it::{
    after_a_typed_removal,
    before_a_typed_removal,
};
use crate::running_the_real_git_program::what_a_finished_command_hands_back_and_what_a_forward_carries::a_finished_command::ForwardedRun;
/// Where the landing a run serves writes the step it is inside.
use crate::waits_logs_names_and_checksums_used_everywhere::recording_the_write_the_program_is_stuck_in::current_step_record::CurrentStepRecord;
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::hooks_off::StartOwner;
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitContext;
use crate::running_the_real_git_program::the_repository_locations_and_worktree_command_plans_of_one_command::worktree_command_facts::CopyFacts;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_force::RemovalForce;
use crate::what_happens_when_you_type_a_command::reading_a_typed_command_and_deciding_what_runs::worktree_copy_forward_outcome::{
    common_directory,
    run_plain_of,
};
use crate::what_happens_when_you_type_a_command::reading_a_typed_command_and_deciding_what_runs::worktree_copy_forward_settled_run::run_settled;
// What:     `use crate::what_happens_when_you_type_a_command::reading_a_typed_command_and_deciding_what_runs::worktree_copy_forward_the_name_a_removal_freed::{ServedAnswer,
//           the_folder_a_served_removal_left};` imports what a served invocation answered, who
//           answered for the name a removal freed, and the line a folder that no removal of this
//           program left makes the command answer with.
// Why:      A removal this program performed looked at the freed name itself, and a removal Git
//           performed did not, so the two facts travel with the answer instead of being guessed
//           again from the disk.
//
// In TS you'd write (pseudocode):
// ```ts
// import { type ServedAnswer, theFolderAServedRemovalLeft } from './worktree_copy_forward_the_name_a_removal_freed';
// ```
#[cfg(unix)]
use crate::what_happens_when_you_type_a_command::reading_a_typed_command_and_deciding_what_runs::worktree_copy_forward_the_name_a_removal_freed::{
    ServedAnswer,
    the_folder_a_served_removal_left,
};
// What:     `use crate::what_happens_when_you_type_a_command::reading_a_typed_command_and_deciding_what_runs::worktree_copy_forward_the_removal_a_command_serves::
//           {a_typed_removal_of_git_work_refused, remove_by_subvolume};` imports the two answers a
//           removal asks before Git may take a worktree: the refusal of a typed removal whose
//           destroy would leave Git work named by nothing, and the removal this route performs by
//           destroying a subvolume.
// Why:      Both steps answer the two spellings of one removal, so they moved to a file of their
//           own and `run_served` still asks them here, at the places it asked them from.
//
// In TS you'd write (pseudocode):
// ```ts
// import { aTypedRemovalOfGitWorkRefused, removeBySubvolume } from './worktree_copy_forward_the_removal_a_command_serves';
// ```
use crate::running_the_real_git_program::the_repository_locations_and_worktree_command_plans_of_one_command::worktree_identity::WorktreeIdentity;
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_clears_the_pool::clear_the_pool_of_a_removed_worktree;
use crate::the_background_commit_helper::ending_the_service_of_a_worktree_a_removal_took_away::worktree_removal_stops_units::{
    WorktreeAboutToGo,
    before_removal,
    stop_units_of_removed_worktree,
};
use crate::extra_working_folders_for_one_project::reading_attribute_files_and_proving_removal_cleanliness::the_slots_cleanliness::TheLiveCleanliness;
#[cfg(target_os = "linux")]
use crate::what_happens_when_you_type_a_command::reading_a_typed_command_and_deciding_what_runs::worktree_copy_forward_the_removal_a_command_serves::{
    a_typed_removal_of_git_work_refused,
    remove_by_subvolume,
};
use crate::extra_working_folders_for_one_project::copying_ignored_files_around_one_git_command::worktree_removal_of_a_bound_clone_types::{
    BoundSlotRemovalAnswer,
    TheSlotRemoval,
};
use std::ffi::OsString;
use std::path::Path;

/// What:
///  Whether the copy applies to an invocation.
/// Why:
///   Linked worktrees and bare repositories always take the lifecycle (recovery,
/// creation);
///  the main checkout only when it creates a worktree and has paths to hand over,
/// so its other commands keep their plain forwarding and cost no filesystem reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// identity.kind !== 'outside-worktree' && (identity.kind !== 'main-worktree' || (creates && paths.length > 0))
/// ```
pub fn copy_applies(
    identity: &WorktreeIdentity,
    creates: bool,
) -> bool {
    return copy_applies_with(identity, creates, false);
}

/// What:
///  Whether the copy applies to an invocation,
/// when a `git worktree add` or `git worktree remove` that the ladder serves may also run in the main checkout.
/// Why:
///   The ladder snapshots or clones from the creating worktree,
/// and the main checkout is one;
/// a removal is served from any checkout.
/// A creating command from the main checkout takes the lifecycle whatever the configuration names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// copyApplies(identity, creates) || (servesLadder && identity.kind === 'main-worktree')
/// ```
pub fn copy_applies_with(
    identity: &WorktreeIdentity,
    creates: bool,
    serves_ladder: bool,
) -> bool {
    // `match` on the repository shape; the main checkout takes the lifecycle when the command creates a worktree
    // or the ladder serves it.
    match identity {
        WorktreeIdentity::OutsideWorktree => return false,
        WorktreeIdentity::MainWorktree {
            ..
        } => {
            return serves_ladder || creates;
        }
        WorktreeIdentity::LinkedWorktree {
            ..
        }
        | WorktreeIdentity::BareRepository {
            ..
        } => {
            return true;
        }
    }
}

/// What:
///  Runs the forwarded Git command,
/// settling the ignored-state copy around it when one applies.
/// Why:
///   Git's status is the answer unless the copy failed:
/// a copy failure after a successful Git is status 2,
///  after a failed Git it keeps Git's status,
/// and a failure of the lifecycle itself is status 2,
/// each with its message.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await runGitWithWorktreeCopy({ args, gitPath, identity, command, environment });
/// ```
pub fn run_forwarded_git(
    real_git: &Path,
    arguments: &[OsString],
    overlay: &[(OsString, OsString)],
    copy: Option<&CopyFacts>,
    forced_arm: &dyn crate::the_parts_that_run_as_root_and_the_scans_they_make::the_values_and_refusals_of_a_holder_answer_and_the_forced_removal_seam::the_holders_a_forced_removal_hands_over::TheHoldersAForceEnds,
) -> ForwardedRun {
    return run_forwarded_git_with_its_own_steps(
        real_git,
        arguments,
        overlay,
        copy,
        TheRunsOwnSteps {
            the_bound_slots_removal:
                &crate::extra_working_folders_for_one_project::copying_ignored_files_around_one_git_command::worktree_removal_of_a_bound_clone::the_removal_of_a_bound_clone,
            stop_units: &stop_units_of_removed_worktree,
        },
        forced_arm,
    );
}

/// What:
///  The two steps the settled run takes around Git:
///  the removal of a slot a whole managed clone is bound to,
///  which runs before Git,
///  and the stop of a removed worktree's units,
///  which runs after a removal that ended well.
/// Why:
///  Both are this run's own wiring,
///  and a control must reach both without the machine's ZFS device and without the session manager:
///  the removal's step reads a pool,
///  and the stop needs a bus,
///  so each is handed in.
///  The steps belong to one value,
///  so a caller cannot pass the two in the wrong order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const steps: TheRunsOwnSteps = { theBoundSlotsRemoval, stopUnits };
/// ```
pub struct TheRunsOwnSteps<'a> {
    /// What a removal of a slot a whole managed clone is bound to does,
    /// which answers nothing for every other removal.
    pub the_bound_slots_removal: &'a dyn Fn(&TheSlotRemoval<'_>) -> Option<BoundSlotRemovalAnswer>,
    /// The stop of a removed worktree's units,
    /// which is asked only after a removal ended well.
    pub stop_units: &'a dyn Fn(&WorktreeAboutToGo),
}

/// What:
///  The same run with the steps it takes around Git given.
///  `TheRunsOwnSteps` is the removal and the stop a control answers itself.
/// Why:
///   The removal's step reads a pool and the stop reaches the session manager,
///  both of which only the release path may do;
///  the controls hand in their own,
/// so a change that drops either wiring fails there
///  rather than only in the worktree-removal tests that share the path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await runForwardedGit({ args, gitPath, copy, steps });
/// ```
pub fn run_forwarded_git_with_its_own_steps(
    real_git: &Path,
    arguments: &[OsString],
    overlay: &[(OsString, OsString)],
    copy: Option<&CopyFacts>,
    steps: TheRunsOwnSteps<'_>,
    forced_arm: &dyn crate::the_parts_that_run_as_root_and_the_scans_they_make::the_values_and_refusals_of_a_holder_answer_and_the_forced_removal_seam::the_holders_a_forced_removal_hands_over::TheHoldersAForceEnds,
) -> ForwardedRun {
    #[cfg(unix)]
    {
        if let Some(facts) = copy {
            // The instance of a removed worktree is a hash of a directory the removal deletes, so it is named first.
            let about: Option<WorktreeAboutToGo> = units_of_worktree_about_to_go(facts);
            let served: ServedAnswer = run_served(
                real_git,
                arguments,
                overlay,
                facts,
                steps.the_bound_slots_removal,
                forced_arm,
            );
            // Only a removal that ended well can have taken the worktree; the stop checks that its Git directory is gone.
            if let Some(gone) = about.as_ref()
                && served.the_removal_ended_well()
            {
                (steps.stop_units)(gone);
                // The pool of a worktree is named from the same registration the removal deleted, and nothing of the repository looks at it again once the worktree is gone.
                clear_the_pool_of_a_removed_worktree(
                    gone.common_dir.as_path(),
                    gone.git_dir.as_path(),
                );
            }
            // A removal that ended well tells chromapm the folder is gone, after its answer.
            if served.the_removal_ended_well()
                && let Some(target) = facts.removal_target.as_deref()
                && let Some(common) = facts
                    .common_dir
                    .as_deref()
                    .or(common_directory(&facts.identity))
            {
                crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_forgets_the_folder::forget_the_removed_folder(
                    target,
                    common,
                );
            }
            // A removal that reported success promises a folder that is gone, and Git's own walk can be beaten by a
            // program of this wrapper writing into the worktree after its add returned: a write whose own directories are
            // made again puts the folder back (issue 6298). So the name the person asked to be free is looked at once more
            // after a removal that ended well, what stands there is taken, and a folder that stays fails the command with
            // the one line that names it and what ends it. That look is owed only where Git performed the removal: a removal
            // this program performed took it itself and reported what it left, a volume someone else put inside the worktree
            // included, so a folder standing there is what its own report said and not a writer nothing accounts for.
            if let Some(report) = the_folder_a_served_removal_left(facts, &served) {
                return ForwardedRun::Failed {
                    stderr: format!("{report}\n"),
                    code: crate::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::an_engine_failure_exit_code::ENGINE_FAILURE_EXIT_CODE,
                };
            }
            return served.run;
        }
    }
    // UNTESTED ON WINDOWS: no gate compiles or runs this branch (the crate does not build for Windows; README, Requirements).
    #[cfg(not(unix))]
    {
        let _ = copy;
        let _ = steps;
    }
    return run_plain_of(StartOwner::Person, real_git, arguments, overlay);
}

/// What:
///  Runs Git the wrapper starts for its own work,
/// with the report a forwarded run gives.
/// Why:
///   A step the wrapper substitutes for part of the person's command (the fetch of a pull that merges) is still the
/// wrapper's own Git:
/// it takes the wrapper's options,
/// and its failure is reported like any other run of this route.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await runGitWithWrapperOptions({ args, gitPath });
/// ```
pub fn run_wrapper_own_git(
    real_git: &Path,
    arguments: &[OsString],
    overlay: &[(OsString, OsString)],
) -> ForwardedRun {
    return run_plain_of(StartOwner::Wrapper, real_git, arguments, overlay);
}

/// What:
///  The worktree a plain `git worktree remove` names,
/// as its commit service units know it.
/// Why:
///   The units of a removed worktree are stopped once the removal ended (`worktree_removal_stops_units.rs`),
/// and the name they have is made from the registration the removal deletes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const about = facts.removePlan && beforeRemoval(commonDir, facts.removePlan);
/// ```
#[cfg(unix)]
fn units_of_worktree_about_to_go(facts: &CopyFacts) -> Option<WorktreeAboutToGo> {
    let plan = facts.remove_plan.as_ref()?;
    let common_dir: &Path = common_directory(&facts.identity)?;
    return before_removal(common_dir, plan);
}

/// What:
///  Serve the invocation the way the copy applies to it:
/// a removal by subvolume destroy when every condition holds,
/// else the settled run with Git as a child.
/// Why:
///   The two ways end in the same `ServedAnswer`,
/// so what follows a removal is written once,
///  and the answer says which of them removed the worktree:
/// a removal this program performed looked at the freed name itself.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// (await theBoundSlotsRemoval(facts)) ?? (await removeBySubvolume(facts)) ?? (await runSettled(facts));
/// ```
#[cfg(unix)]
fn run_served(
    real_git: &Path,
    arguments: &[OsString],
    overlay: &[(OsString, OsString)],
    facts: &CopyFacts,
    the_bound_slots_removal: &dyn Fn(&TheSlotRemoval<'_>) -> Option<BoundSlotRemovalAnswer>,
    forced_arm: &dyn crate::the_parts_that_run_as_root_and_the_scans_they_make::the_values_and_refusals_of_a_holder_answer_and_the_forced_removal_seam::the_holders_a_forced_removal_hands_over::TheHoldersAForceEnds,
) -> ServedAnswer {
    // The ZFS clone route serves one `git worktree add` on the design's checkout
    // dataset, and answers nothing for every other command or checkout
    // (`doc/planning/cli-git-zfs-worktree-implementation-plan.md`, step 10).
    // A route that answers serves the whole add, so this return ends the run before the settled run below, the ladder
    // that run builds and the separate ignored-file copy that ladder performs: the clone's own tree carries the
    // source's ignored files as the snapshot it was made from carried them, so nothing copies them again
    // (`SPEC.md`, "The clone route's repair and its watches, reached by the add's end"). An add the route declines
    // falls through and gets that copy exactly as every other add does.
    #[cfg(target_os = "linux")]
    if facts.creates
        && facts.add_plan.is_some()
        && let Some(finished) =
            crate::the_background_commit_helper::running_the_steps_of_one_zfs_add_one_after_another::run_a_zfs_add(real_git, arguments, overlay, facts)
    {
        return ServedAnswer::with_the_name_open(finished);
    }
    // The Git work a typed removal would leave named by nothing is asked before anything of this route is chosen,
    // so a mounted bound copy meets the same question before the bound route takes it,
    // the planned route of an ordinary worktree asks it itself,
    // and the answer of an unmounted or resumed bound copy stays the bound route's own.
    if let Some(refusal) = a_typed_removal_of_git_work_refused(real_git, overlay, facts) {
        return refusal;
    }
    // What: the hold that pauses the service's copy of the worktree between its package folders.
    // Why:  it lives until this served run returns, covering both the removal this program performs and a fallback to
    //       Git, and the kernel drops it when the command process ends.
    #[cfg(target_os = "linux")]
    let _copy_pause: Option<crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_own_service_identity::CopyPause> =
        match (facts.removal_target.as_deref(), facts.common_dir.as_deref()) {
            (Some(target), Some(common)) => Some(
                crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_own_service_identity::CopyPause::hold_prewarm_records(
                    common,
                    target,
                ),
            ),
            _ => None,
        };
    // The refusal reads the worktree the command names whatever its options, which is the target the planner took from
    // every spelling Git accepts, and the common directory the command's repository has (`SPEC.md`, "Removal of a ZFS
    // worktree clone"). The steps are handed in, so a control reaches this refusal without opening the machine's pool.
    #[cfg(target_os = "linux")]
    if let (Some(target), Some(common)) =
        (facts.removal_target.as_deref(), facts.common_dir.as_deref())
    {
        // Git reads the worktree's own files only while the command carries no force, and this route answers before Git
        //  runs, so the same proof is made here through the Git this very command would have started.
        let context: GitContext = GitContext {
            real_git: real_git.to_path_buf(),
            overlay: overlay.to_vec(),
            global_prefix: Vec::new(),
            common_dir: Some(common.to_path_buf()),
            step_record: CurrentStepRecord::nothing(),
        };
        let cleanliness: TheLiveCleanliness<'_> = TheLiveCleanliness {
            context: &context,
        };
        if let Some(answer) = the_bound_slots_removal(&TheSlotRemoval {
            target,
            common_dir: common,
            force: RemovalForce::of_count(facts.removal_force),
            cleanliness: &cleanliness,
            forced_arm,
            compare_clone_cleanup: &crate::the_background_commit_helper::running_the_steps_of_one_zfs_add_one_after_another::add_proof_compare_clone_removal_cleanup::clear_the_compare_clone_before_a_removal,
        }) {
            // What:     the refusal the bound slot's removal answered, marked as one that looked at no freed name,
            //           because a removal that did not finish freed none.
            // Why:      the ending is a failure, so the look and the status that follows it answer nothing here.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return withTheNameOpen({ kind: 'failed', stderr: answer.stderr, code: answer.code });
            // ```
            return ServedAnswer::with_the_name_open(ForwardedRun::Failed {
                stderr: answer.stderr,
                code: answer.code,
            });
        }
    }
    // Outside a worktree the wrapper still records ignored entries before handing the command to Git.
    if matches!(facts.identity, WorktreeIdentity::OutsideWorktree) {
        if let (Some(target), Some(common)) =
            (facts.removal_target.as_deref(), facts.common_dir.as_deref())
        {
            record_the_removal_git_will_perform(
                real_git,
                &facts.removal_settings,
                overlay,
                common,
                target,
            );
        }
        let removal =
            before_a_typed_removal(facts.common_dir.as_deref(), facts.removal_target.as_deref());
        let ran: ForwardedRun = run_plain_of(StartOwner::Person, real_git, arguments, overlay);
        return ServedAnswer::with_the_name_open(after_a_typed_removal(removal, ran));
    }
    // The worktree this command planned a removal of can be gone before Git is started for it: the commit service of this
    // repository removes a landed one in its own round, and another command of this repository removes one sooner. The
    // removal the person asked for is then the state, and Git's own sentence for a name no registration holds is the
    // failure of a removal that had happened (issue 6648). The answer is made before Git starts, because a forwarded Git
    // writes to this process's own standard error and a line it wrote cannot be unsaid.
    if let Some(answered) =
        crate::what_happens_when_you_type_a_command::reading_a_typed_command_and_deciding_what_runs::worktree_removal_already_the_state::the_removal_is_already_the_state(facts)
    {
        return answered;
    }
    #[cfg(target_os = "linux")]
    if let Some(served) =
        crate::what_happens_when_you_type_a_command::reading_a_typed_command_and_deciding_what_runs::worktree_removal_of_a_folder_whose_registration_is_gone::remove_a_folder_whose_registration_is_gone(
            real_git, overlay, facts,
        )
    {
        return served;
    }
    #[cfg(target_os = "linux")]
    if let Some(served) = remove_by_subvolume(real_git, overlay, facts) {
        return served;
    }
    if facts.remove_plan.is_none()
        && let (Some(target), Some(common)) =
            (facts.removal_target.as_deref(), facts.common_dir.as_deref())
    {
        record_the_removal_git_will_perform(
            real_git,
            &facts.removal_settings,
            overlay,
            common,
            target,
        );
    }
    // The record of a removal is written before Git starts.
    let removal =
        before_a_typed_removal(facts.common_dir.as_deref(), facts.removal_target.as_deref());
    let ran: ForwardedRun = run_settled(real_git, arguments, overlay, facts);
    return ServedAnswer::with_the_name_open(after_a_typed_removal(removal, ran));
}

/// Forwarding-run controls stay out of the release executable.
/// What:
///  Record the ignored entries of a removal this command hands to Git.
/// Why:
///  The copy route and the direct forward both reach Git for an ordinary directory,
///  and the deletion record belongs before either starts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// recordTheRemovalGitWillPerform(realGit, settings, overlay, common, target);
/// ```
pub(super) fn record_the_removal_git_will_perform(
    real_git: &Path,
    settings: &[OsString],
    overlay: &[(OsString, OsString)],
    common: &Path,
    target: &Path,
) {
    let context: GitContext = GitContext {
        real_git: real_git.to_path_buf(),
        overlay: overlay.to_vec(),
        global_prefix: settings.to_vec(),
        common_dir: Some(common.to_path_buf()),
        step_record: CurrentStepRecord::nothing(),
    };
    crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_deletions_when_git_removes_a_registered_worktree::record_the_entries_a_removal_git_performs_takes(
        &context,
        common,
        target,
    );
}

#[cfg(test)]
#[path = "worktree_copy_forward_tests.rs"]
mod tests;
