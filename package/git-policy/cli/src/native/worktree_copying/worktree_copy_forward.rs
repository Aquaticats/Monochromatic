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

/// Where the landing a run serves writes the step it is inside.
use crate::current_step_record::CurrentStepRecord;
use crate::hooks_off::StartOwner;
use crate::transaction_git::GitContext;
use crate::worktree_clone_removal_proof_and_plan::removal_force::RemovalForce;
use crate::worktree_command_facts::CopyFacts;
/// The ending every run of this route reports,
/// re-exported here so a caller keeps naming one module for the route's answers.
pub use crate::worktree_copy_forward_outcome::ForwardedRun;
use crate::worktree_copy_forward_outcome::{
    common_directory,
    run_plain_of,
};
use crate::worktree_copy_forward_settled_run::run_settled;
// What:     `use crate::worktree_copy_forward_the_name_a_removal_freed::{ServedAnswer,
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
use crate::worktree_copy_forward_the_name_a_removal_freed::{
    ServedAnswer,
    the_folder_a_served_removal_left,
};
use crate::worktree_copying::the_slots_cleanliness::TheLiveCleanliness;
use crate::worktree_identity::WorktreeIdentity;
use crate::worktree_removal_clears_the_pool::clear_the_pool_of_a_removed_worktree;
use crate::worktree_removal_of_a_bound_clone::{
    BoundSlotRemovalAnswer,
    TheSlotRemoval,
};
use crate::worktree_removal_stops_units::{
    WorktreeAboutToGo,
    before_removal,
    stop_units_of_removed_worktree,
};
use std::ffi::OsString;
use std::path::Path;

/// What:
///  Whether the copy applies to an invocation.
/// Why:
///   Linked worktrees and bare repositories always take the lifecycle (recovery,
/// creation);
///  the main checkout only when it creates a worktree and has paths to hand over,
/// so its other commands
///  keep their plain forwarding and cost no filesystem reads.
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
/// when a `git worktree add` or `git worktree remove` that the ladder
///  serves may also run in the main checkout.
/// Why:
///   The ladder snapshots or clones from the creating worktree,
/// and the main checkout is one;
/// a removal is served from
///  any checkout.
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
    forced_arm: &dyn crate::foundation::the_holders_a_forced_removal_hands_over::TheHoldersAForceEnds,
) -> ForwardedRun {
    return run_forwarded_git_with_its_own_steps(
        real_git,
        arguments,
        overlay,
        copy,
        TheRunsOwnSteps {
            the_bound_slots_removal:
                &crate::worktree_removal_of_a_bound_clone::the_removal_of_a_bound_clone,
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
///  and a control must reach both without the machine's ZFS device and
///  without the session manager:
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
    forced_arm: &dyn crate::foundation::the_holders_a_forced_removal_hands_over::TheHoldersAForceEnds,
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
                    code: crate::an_engine_failure_exit_code::ENGINE_FAILURE_EXIT_CODE,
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
    forced_arm: &dyn crate::foundation::the_holders_a_forced_removal_hands_over::TheHoldersAForceEnds,
) -> ServedAnswer {
    // The ZFS clone route serves one `git worktree add` on the design's checkout
    // dataset, and answers nothing for every other command or checkout
    // (`doc/planning/cli-git-zfs-worktree-implementation-plan.md`, step 10).
    #[cfg(target_os = "linux")]
    if facts.creates
        && facts.add_plan.is_some()
        && let Some(finished) =
            crate::worktree_clone_add_route::run_a_zfs_add(real_git, arguments, overlay, facts)
    {
        return ServedAnswer::with_the_name_open(finished);
    }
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
    // A command that stands in no worktree has no ladder step and no ignored state to settle: the refusal above is the
    // whole of what this route owes it, and Git runs as it would have without the wrapper.
    if matches!(facts.identity, WorktreeIdentity::OutsideWorktree) {
        return ServedAnswer::with_the_name_open(run_plain_of(
            StartOwner::Person,
            real_git,
            arguments,
            overlay,
        ));
    }
    // The worktree this command planned a removal of can be gone before Git is started for it: the commit service of this
    // repository removes a landed one in its own round, and another command of this repository removes one sooner. The
    // removal the person asked for is then the state, and Git's own sentence for a name no registration holds is the
    // failure of a removal that had happened (issue 6648). The answer is made before Git starts, because a forwarded Git
    // writes to this process's own standard error and a line it wrote cannot be unsaid.
    if let Some(answered) =
        crate::worktree_removal_already_the_state::the_removal_is_already_the_state(facts)
    {
        return answered;
    }
    #[cfg(target_os = "linux")]
    if let Some(served) = remove_by_subvolume(real_git, overlay, facts) {
        return served;
    }
    // The forms of `git worktree remove` this program does not plan go on to real Git, whose own removal deletes a
    // commit only the worktree's `HEAD` names and an edit a mark hides without a word, so the question the two landed
    // routes ask is asked here too, before anything is handed over. A forced removal is the person's own instruction
    // and is left to Git as it always was.
    if let Some(refusal) = a_typed_removal_of_git_work_refused(real_git, overlay, facts) {
        return refusal;
    }
    return ServedAnswer::with_the_name_open(run_settled(real_git, arguments, overlay, facts));
}

/// What:
///  The refusal of a typed `git worktree remove` whose destroy would leave Git work named by nothing,
///  in the forms of the command this program does not plan,
///  or nothing when Git may have it.
/// Why:
///  The planned form asks through the removal itself.
///  Every other spelling of a removal reaches real Git,
///  whose own removal deletes a commit only the worktree's `HEAD` names and an edit a mark hides without a word,
///  and the decision holds for the person's own command as it does for the two landed routes.
///  A worktree Git itself would refuse is no question here:
///  this program answers nothing for a directory no registration names, and Git words that refusal itself.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const refusal = aTypedRemovalOfGitWorkRefused(realGit, overlay, facts); // ServedAnswer | undefined
/// ```
#[cfg(all(unix, target_os = "linux"))]
fn a_typed_removal_of_git_work_refused(
    real_git: &Path,
    overlay: &[(OsString, OsString)],
    facts: &CopyFacts,
) -> Option<ServedAnswer> {
    if facts.removal_force > 0 || facts.remove_plan.is_some() {
        return None;
    }
    let target: &Path = facts.removal_target.as_deref()?;
    let common: &Path = facts
        .common_dir
        .as_deref()
        .or(common_directory(&facts.identity))?;
    let registration = match crate::worktree_remove_registry::registered_worktree(common, target) {
        Ok(found) => found,
        Err(_reason) => return None,
    };
    let context: crate::transaction_git::GitContext = crate::transaction_git::GitContext {
        real_git: real_git.to_path_buf(),
        overlay: overlay.to_vec(),
        global_prefix: Vec::new(),
        common_dir: Some(common.to_path_buf()),
        step_record: CurrentStepRecord::nothing(),
    };
    let reason: String =
        crate::worktree_removal_git_work_it_would_destroy::git_work_it_would_destroy(
            &context,
            common,
            target,
            registration.admin.as_path(),
        )?;
    let report: String =
        crate::worktree_removal_git_work_it_would_destroy::typed_refusal(target, reason.as_str());
    // What:     the refusal, marked as one that looked at no freed name, because nothing was removed at all.
    // Why:      the status is the one every refusal of this wrapper uses, and nothing after it judges the name.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return withTheNameOpen({ kind: 'failed', stderr: report + '\n', code: REFUSED_EXIT_CODE });
    // ```
    return Some(ServedAnswer::with_the_name_open(ForwardedRun::Failed {
        stderr: format!("{report}\n"),
        code: crate::subvolume_command::REFUSED_EXIT_CODE,
    }));
}

/// What:
///  Remove the worktree a plain `git worktree remove` names by destroying its subvolume,
/// when every condition holds.
/// Why:
///   Git's own removal unlinks every file;
/// the destroy is one call.
/// `None` leaves the whole command to Git;
/// a removal
///  that destroyed the files but could not remove the registration fails the command with the repair steps and is never
///  handed to Git,
/// whose removal would find the worktree already gone.
///  A removal that finds the worktree and its registration gone already is answered before this function is asked
///  (`worktree_removal_already_the_state.rs`).
///  Every removal this function performs looks at the name it freed before it answers,
///  and the answer it returns says so,
///  so no later step reads the disk to learn that.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// facts.removePlan === undefined ? undefined : outcomeToServed(await removeSubvolumeWorktree(request))
/// ```
#[cfg(all(unix, target_os = "linux"))]
fn remove_by_subvolume(
    real_git: &Path,
    overlay: &[(OsString, OsString)],
    facts: &CopyFacts,
) -> Option<ServedAnswer> {
    use crate::worktree_remove::{
        RemoveOutcome,
        RemoveRequest,
        remove_subvolume_worktree,
    };
    use std::io::Write;
    let plan = facts.remove_plan.as_ref()?;
    let common_dir: &Path = common_directory(&facts.identity)?;
    let context: crate::transaction_git::GitContext = crate::transaction_git::GitContext {
        real_git: real_git.to_path_buf(),
        overlay: overlay.to_vec(),
        global_prefix: Vec::new(),
        common_dir: None,
        step_record: CurrentStepRecord::nothing(),
    };
    let outcome: crate::worktree_remove::RemoveOutcome =
        remove_subvolume_worktree(&RemoveRequest {
            context: &context,
            plan,
            common_dir,
            last_look: None,
        });
    match outcome {
        RemoveOutcome::LeftToGit => return None,
        RemoveOutcome::Removed | RemoveOutcome::DestroyedInPlace => {
            // Exact terminal output: the person runs a destroy that cannot be undone and accepts the risk that comes with it, which a forced removal words differently because nothing was checked for changes, and which a destroy made here words differently because nothing waits for the commit service then.
            let handed_over: bool = outcome == RemoveOutcome::Removed;
            let notice: &str = crate::worktree_remove::destroy_notice(plan.force, handed_over);
            let _closed = writeln!(std::io::stderr(), "{notice}");
            // What:     the success of a destroy this command made, marked as an answer that already covers the name it
            //           freed, because the removal looked at that name before it answered.
            // Why:      the caller reports it without a second look, which would read this very removal as a writer.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return withTheNameAnswered({ kind: 'ran', code: 0 });
            // ```
            return Some(ServedAnswer::with_the_name_answered(ForwardedRun::Ran(0)));
        }
        RemoveOutcome::RemovedAround(left) => {
            // The worktree is gone from Git's records and what was not this removal's stands where it was, so the command did
            // what it was asked and says the rest in the same breath: the path is still taken, and this is what frees it.
            let report: String =
                crate::worktree_removal_goes_around_a_foreign_volume::around_removal_report(
                    plan.target.as_path(),
                    left.as_slice(),
                );
            let _closed = writeln!(std::io::stderr(), "{report}");
            // What:     the success of a removal that left a volume standing, marked as an answer that already covers the
            //           name it freed: the folder standing there is what this very report just said.
            // Why:      a second look would name that folder a writer nothing accounts for, and fail a removal that did what
            //           the person asked.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return withTheNameAnswered({ kind: 'ran', code: 0 });
            // ```
            return Some(ServedAnswer::with_the_name_answered(ForwardedRun::Ran(0)));
        }
        RemoveOutcome::RemovedAroundNothingLeft => {
            // The destroy's line says a delete the commit service still has to make, and this path has none: the files went
            // one by one here, the volume that kept the root standing went away during that pass, and the empty root went
            // with one `rmdir`.
            let report: String =
                crate::worktree_removal_goes_around_a_foreign_volume::emptied_around_report(
                    plan.target.as_path(),
                );
            let _closed = writeln!(std::io::stderr(), "{report}");
            // What:     the success of a pass that found the volume gone, marked as an answer that already covers the freed
            //           name: the pass looked at that name and found nothing standing there.
            // Why:      the caller reports it without a second look at a name this command already proved free.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return withTheNameAnswered({ kind: 'ran', code: 0 });
            // ```
            return Some(ServedAnswer::with_the_name_answered(ForwardedRun::Ran(0)));
        }
        RemoveOutcome::Incomplete(report) => {
            // What:     the failure of a removal that could not finish, marked as one that looked at no freed name,
            //           because a removal that did not finish freed none.
            // Why:      the ending is a failure, so the look and the status that follows it answer nothing here.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return withTheNameOpen({ kind: 'failed', stderr: report + '\n', code: ENGINE_FAILURE_EXIT_CODE });
            // ```
            return Some(ServedAnswer::with_the_name_open(ForwardedRun::Failed {
                stderr: format!("{report}\n"),
                code: crate::an_engine_failure_exit_code::ENGINE_FAILURE_EXIT_CODE,
            }));
        }
        RemoveOutcome::Refused(report) => {
            // A refusal is not a failure of a step: nothing changed, and the status is the one every refusal of this wrapper
            // uses.
            // What:     the refusal, marked as one that looked at no freed name, because nothing was removed at all.
            // Why:      nothing after a failure judges the name the person named.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return withTheNameOpen({ kind: 'failed', stderr: report + '\n', code: REFUSED_EXIT_CODE });
            // ```
            return Some(ServedAnswer::with_the_name_open(ForwardedRun::Failed {
                stderr: format!("{report}\n"),
                code: crate::subvolume_command::REFUSED_EXIT_CODE,
            }));
        }
    }
}

/// Forwarding-run controls stay out of the release executable.
#[cfg(test)]
#[path = "worktree_copy_forward_tests.rs"]
mod tests;
