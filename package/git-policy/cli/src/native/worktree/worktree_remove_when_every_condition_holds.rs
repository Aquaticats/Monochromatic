//! What:
//!  Remove a worktree if every condition holds,
//!  and report how the attempt ended.
//!  The conditions are the ones Git's own unforced removal makes,
//!  plus the ones this program can answer for:
//!  the registration the directory belongs to and its lock,
//!  the condition that a process is not working in the worktree,
//!  the record a conversion leaves beside the worktree,
//!  the volumes below it that this program did not make,
//!  the `modules` folder a submodule's own repository stands in,
//!  the proof that it is clean,
//!  and the last look its caller takes.
//! Why:
//!   `LeftToGit` means Git has to do the removal and nothing was changed,
//!  so every condition is answered before one file is deleted,
//!  and each answer that leaves the removal to Git is a line in the journal.
//!  It is its own file because `worktree_remove.rs` reached the crate's length limit with it in,
//!  and because the ordered steps of one removal are one subject.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! async function removeWith(operations: RemoveOperations, request: RemoveRequest): Promise<RemoveOutcome>;
//! ```

// What:     `use crate::diagnostic_log::{debug, warn};` imports the two log sinks
//           this file writes to.
// Why:      A check that leaves the removal to Git is a debug line, and a report the
//           person must read is a warning.
//
// In TS you'd write (pseudocode):
// ```ts
// // No 1:1 equivalent — the package's own logger, called by tag.
// ```
use crate::diagnostic_log::{
    debug,
    warn,
};
// What:     `use crate::fs_beneath::handle_path;` imports the path of a directory this
//           removal holds open, taken from the descriptor rather than from a name.
// Why:      The clear of the pools ahead of an add acts on the held administrative
//           directory, so it cannot be pointed at another one by a rename.
//
// In TS you'd write (pseudocode):
// ```ts
// import { handlePath } from '../fs_beneath';
// ```
use crate::fs_beneath::handle_path;
// What:     `use crate::subvolume_remove_walk::Boundary;` imports the record of one
//           subvolume or mount point found below a directory.
// Why:      A volume this program did not make below the worktree decides whether the
//           removal goes around it.
//
// In TS you'd write (pseudocode):
// ```ts
// import { type Boundary } from '../subvolume_remove_walk';
// ```
use crate::subvolume_remove_walk::Boundary;
// What:     `use crate::worktree_removal_clears_the_ahead_pool::clear_the_pools_ahead_of_a_worktree;`
//           imports the clear of the snapshots one add made ahead of another.
// Why:      Those pools stand in the registration this removal empties after the
//           destroy, so they go first.
//
// In TS you'd write (pseudocode):
// ```ts
// import { clearThePoolsAheadOfAWorktree } from './worktree_removal_clears_the_ahead_pool';
// ```
use crate::worktree_removal_clears_the_ahead_pool::clear_the_pools_ahead_of_a_worktree;
// What:     `use crate::worktree_removal_goes_around_a_foreign_volume::volumes_below;`
//           imports the walk for the volumes below a worktree that this program did
//           not make.
// Why:      A tree that holds one is never given to Git, whose removal would delete
//           what is mounted at a mount point.
//
// In TS you'd write (pseudocode):
// ```ts
// import { volumesBelow } from './worktree_removal_goes_around_a_foreign_volume';
// ```
use crate::worktree_removal_goes_around_a_foreign_volume::volumes_below;
// What:     `use crate::worktree_removal_holds_the_worktree::{Held, confirm, hold, lock_state};`
//           imports the directories one removal holds open, the hold that opens them,
//           the look that compares them with the registration again, and the question
//           whether the registration is locked.
// Why:      A locked worktree is left to Git, and the hold is what makes every later
//           destroy and proof answer for the directories that were proved.
//
// In TS you'd write (pseudocode):
// ```ts
// import { confirm, hold, lockState, type Held } from './worktree_removal_holds_the_worktree';
// ```
use crate::worktree_removal_holds_the_worktree::{
    Held,
    confirm,
    hold,
    lock_state,
};
// What:     `use crate::worktree_removal_interrupted_destroy::{forget_destroy, record_destroy, record_destroyed};`
//           imports the record a destroy leaves before the kernel call, the line that
//           said the files left their path, and the removal of that record.
// Why:      A command killed between the destroy and the removal of the registration
//           leaves a state the next command finishes instead of one only
//           `git worktree prune` could.
//
// In TS you'd write (pseudocode):
// ```ts
// import { forgetDestroy, recordDestroy, recordDestroyed } from './worktree_removal_interrupted_destroy';
// ```
use crate::worktree_removal_interrupted_destroy::{
    forget_destroy,
    record_destroy,
    record_destroyed,
};
// What:     `use crate::worktree_removal_takes_its_pending_deletions::{VolumesBelow, take_the_pending_deletions_below};`
//           imports the move of the subvolumes this program left inside a worktree, and
//           the three answers it gives: clear, foreign volumes found, or unreadable.
// Why:      What this program left goes out before the destroy, and what another
//           program put there is gone around or left to Git.
//
// In TS you'd write (pseudocode):
// ```ts
// import { takeThePendingDeletionsBelow, type VolumesBelow } from './worktree_removal_takes_its_pending_deletions';
// ```
use crate::worktree_removal_takes_its_pending_deletions::{
    VolumesBelow,
    take_the_pending_deletions_below,
};
// What:     `use crate::worktree_remove_operations::{RemoveOperations, REMOVAL_OPTION};`
//           imports the seam the checks are answered through, and the name of the
//           mount option that lets a regular user destroy a subvolume.
// Why:      Every check here is asked of the operations it was handed, so a control
//           runs the same order on a stand-in, and the mount option is what its answer
//           about the destroy is compared with.
//
// In TS you'd write (pseudocode):
// ```ts
// import { REMOVAL_OPTION, type RemoveOperations } from './worktree_remove_operations';
// ```
use crate::worktree_remove_operations::{
    REMOVAL_OPTION,
    RemoveOperations,
};
// What:     `use crate::worktree_remove_outcome::RemoveOutcome;` imports the endings a
//           removal answers with.
// Why:      This file produces every one of them, and its caller reads which happened.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { RemoveOutcome } from './worktree_remove_outcome';
// ```
use crate::worktree_remove_outcome::RemoveOutcome;
// What:     `use crate::worktree_remove_registry::{Registration, registration_of};`
//           imports the record of which worktree registration a directory belongs to,
//           and the lookup that answers it.
// Why:      Everything this file does is done for one registration and no other.
//
// In TS you'd write (pseudocode):
// ```ts
// import { registrationOf, type Registration } from './worktree_remove_registry';
// ```
use crate::worktree_remove_registry::{
    Registration,
    registration_of,
};
// What:     `use crate::worktree_remove_clears_the_registration::finish;` imports the step
//           that clears a registration once the subvolume is gone.
// Why:      This file destroys the subvolume and hands the rest to that step, which the
//           around pass finishes a removal with too.
//
// In TS you'd write (pseudocode):
// ```ts
// import { finish } from './worktree_remove_clears_the_registration';
// ```
use crate::worktree_remove_clears_the_registration::finish;
// What:     `use crate::worktree_clean_a_removals_proof::the_registration_holds_a_submodule_repository;`
//           imports the one reading of the `modules` folder a worktree's own Git
//           directory may hold.
// Why:      Git refuses such a worktree before it reads any file, and the proof below
//           reads files, so the folder is asked for on the pass that makes no proof,
//           through the same reading the proof uses.
//
// In TS you'd write (pseudocode):
// ```ts
// import { theRegistrationHoldsASubmoduleRepository } from './worktree_clean_a_removals_proof';
// ```
use crate::worktree_clean_a_removals_proof::the_registration_holds_a_submodule_repository;
// What:     `use crate::worktree_removal_the_folder_a_removal_left::the_ending_of_a_finished_removal;`
//           imports the ending a removal of a subvolume worktree reports once its registration is
//           cleared.
// Why:      The name it freed is proved free there, because a program of this wrapper may be writing
//           into the worktree the destroy took.
//
// In TS you'd write (pseudocode):
// ```ts
// import { theEndingOfAFinishedRemoval } from './worktree_removal_the_folder_a_removal_left';
// ```
use crate::worktree_removal_the_folder_a_removal_left::the_ending_of_a_finished_removal;
// What:     `use crate::worktree_remove_process_report::a_process_working_in_the_worktree_report;`
//           imports the words a removal refused for a working process says.
// Why:      The refusal a process keeps the worktree by is read by the person who asked for the
//           removal, and its sentence lives beside its own reason.
//
// In TS you'd write (pseudocode):
// ```ts
// import { aProcessWorkingInTheWorktreeReport } from './worktree_remove_process_report';
// ```
use crate::worktree_remove_process_report::a_process_working_in_the_worktree_report;
// What:     `use crate::worktree_remove_reports::{...};` imports the words a removal
//           ends with: one report for a leftover conversion stage and its state, one for
//           a volume the registration holds, one for the snapshots ahead of an add, one
//           for the pending deletions, one for a registration that cannot be walked, and
//           one for a submodule's own repository the registration holds.
// Why:      A refusal is read by the person who asked for the removal, so its words are
//           one subject of their own and this file only chooses which to say.
//
// In TS you'd write (pseudocode):
// ```ts
// import { aSubmoduleRepositoryReport, leftoverStageReport, pendingDeletionReport, registrationVolumeReport, snapshotsAheadReport, stageState, unwalkableRegistrationReport } from './worktree_remove_reports';
// ```
use crate::worktree_remove_reports::{
    a_submodule_repository_report,
    leftover_stage_report,
    pending_deletion_report,
    snapshots_ahead_report,
    stage_state,
};
// What:     `use crate::worktree_remove_request_and_last_look::{RemoveRequest, TAG};`
//           imports what the removal was asked and the tag its log lines carry.
// Why:      Every check is answered for the plan the person named, and every line of
//           this subject writes the same tag.
//
// In TS you'd write (pseudocode):
// ```ts
// import { TAG, type RemoveRequest } from './worktree_remove_request_and_last_look';
// ```
use crate::worktree_remove_request_and_last_look::{
    RemoveRequest,
    TAG,
};
// What:     `use crate::worktree_process_inside::process_seen_working_inside;` imports the walk of
//           the process table that answers which process stands in a folder or holds a file open
//           there.
// Why:      A removal is the moment a running build, agent session or pager loses the folder it
//           stands in, and Git's own removal deletes it just the same, so the question is asked by
//           this route too and not only by the sweep that keeps a landed worktree.
//
// In TS you'd write (pseudocode):
// ```ts
// import { processSeenWorkingInside } from '../worktree_process_inside';
// ```
use crate::worktree_process_inside::process_seen_working_inside;
// What:     `use crate::worktree_removal_second_look::worktree_age;` imports how long ago the
//           worktree was made, as the record Git wrote when it added it says.
// Why:      A process whose working folder the kernel hides is judged by that age, so the walk needs
//           the same time the landed sweep gives it.
//
// In TS you'd write (pseudocode):
// ```ts
// import { worktreeAge } from '../worktree_removal_second_look';
// ```
use crate::worktree_removal_second_look::worktree_age;
// What:     `use std::path::{Path, PathBuf};` imports the borrowed path type and its
//           owned sibling. Their text siblings are `&str` and `String`, which cannot
//           hold a path that is not UTF-8.
// Why:      The target and the registration's directory are borrowed, and the path of a
//           conversion's copy beside the worktree is built here, which makes an owned
//           path.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { Path, PathBuf } from '../paths';
// ```
use std::path::{
    Path,
    PathBuf,
};

/// The last look before the destroy,
/// asked of a request its caller handed in.
#[path = "worktree_remove_last_look.rs"]
mod last_look;

/// What:
///  Remove the worktree if every condition holds;
/// report how it ended.
/// Why:
///   `LeftToGit` means Git has to do the removal,
/// and nothing was changed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function removeWith(operations: RemoveOperations, request: RemoveRequest): Promise<RemoveOutcome>;
/// ```
pub fn remove_with(
    operations: &dyn RemoveOperations,
    request: &RemoveRequest<'_>,
) -> RemoveOutcome {
    let target: &Path = request.plan.target.as_path();
    let registration: Registration =
        match registration_of(request.common_dir, target, request.plan.operand.as_os_str()) {
            Ok(found) => found,
            Err(reason) => {
                debug(
                    TAG,
                    format!("{} is not served ({reason}); Git decides", target.display()).as_str(),
                );
                return RemoveOutcome::LeftToGit;
            }
        };
    match lock_state(registration.admin.as_path()) {
        Ok(false) => {}
        Ok(true) => {
            debug(
                TAG,
                format!("{} is locked; Git decides", target.display()).as_str(),
            );
            return RemoveOutcome::LeftToGit;
        }
        Err(reason) => {
            debug(TAG, format!("{reason}; Git decides").as_str());
            return RemoveOutcome::LeftToGit;
        }
    }
    // A process standing in the worktree keeps it, on this route as on the sweep that keeps a landed one: a build, an
    // agent's session or a pager that stood there loses the folder and every file it holds at once, and the program fails
    // the moment it opens a file. The question is asked before anything is handed to Git or destroyed, because both of those
    // delete the tree, and it is asked for the two answers the kernel showed (`process_seen_working_inside`). A forced
    // removal is the person's own decision and asks nothing, exactly as it asks nothing about whether the worktree is clean.
    if !request.plan.force
        && let Some(working) = process_seen_working_inside(
            target,
            registration.admin.as_path(),
            Path::new(crate::process_use::PROC_ROOT),
            worktree_age(registration.admin.as_path()),
        )
    {
        let report: String =
            a_process_working_in_the_worktree_report(target, working.why().as_str());
        warn(TAG, report.as_str());
        return RemoveOutcome::Refused(report);
    }
    // The Git work a removal would leave named by nothing is asked before anything is handed to Git: a form this
    // removal does not serve goes on to real Git, whose own removal deletes a commit only the worktree's `HEAD` names
    // and an edit a mark hides without a word. An unforced removal is refused here, and the forced one is the person's
    // own instruction, which deletes the same set Git's own does.
    if !request.plan.force
        && let Some(reason) =
            crate::worktree_removal_git_work_it_would_destroy::git_work_it_would_destroy(
                request.context,
                request.common_dir,
                target,
                registration.admin.as_path(),
            )
    {
        let report: String = crate::worktree_removal_git_work_it_would_destroy::typed_refusal(
            target,
            reason.as_str(),
        );
        warn(TAG, report.as_str());
        return RemoveOutcome::Refused(report);
    }
    // A worktree this repository registers inside the one the person named goes with it: the destroy takes that
    // worktree's checkout and its own Git directory, so its tracked edit and the record that names it are then named by
    // nothing. Both landed routes ask this of the registrations they read as the destroy comes, and this route asks the
    // same reading (`worktree_removal_a_worktree_inside_keeps_the_outer_one.rs`). A forced removal is the person's own
    // instruction and asks nothing, as it asks nothing about the Git work above.
    if !request.plan.force
        && let Some(reason) = crate::worktree_removal_a_worktree_inside_keeps_the_outer_one::a_worktree_inside_keeps_the_outer_one(
            request.common_dir,
            target,
        )
    {
        let report: String = crate::worktree_removal_git_work_it_would_destroy::typed_refusal(
            target,
            reason.as_str(),
        );
        warn(TAG, report.as_str());
        return RemoveOutcome::Refused(report);
    }
    if !operations.is_subvolume_root(target) {
        debug(TAG, format!("{} is not a subvolume; Git removes it file by file unless a volume it did not make stands below it", target.display()).as_str());
    }
    // A conversion's copy beside the worktree is named by the journal in the registration this removal deletes, so a removal
    // now would leave it behind with nothing to find it by. The person finishes or discards it first. What proves the copy is
    // a conversion's is the record the conversion writes beside the worktree: a directory at that name without one is the
    // person's own, and refusing on the name alone would block the removal with nothing able to clear it.
    let converting: PathBuf = crate::worktree_convert::converting_path(target);
    if crate::worktree_convert_leftover_stage_record::recorded_stage_of(target).is_some() {
        let report: String = leftover_stage_report(
            target,
            converting.as_path(),
            stage_state(registration.admin.as_path(), target, converting.as_path()),
        );
        debug(TAG, report.as_str());
        return RemoveOutcome::Refused(report);
    }
    let subvolume: bool = operations.is_subvolume_root(target);
    let destroy: bool = subvolume && operations.removal_allowed(target);
    if subvolume && !destroy {
        debug(
            TAG,
            format!(
                "the mount of {} lacks {REMOVAL_OPTION}; the worktree is removed file by file",
                target.display()
            )
            .as_str(),
        );
    }
    // A tree that holds a subvolume or a mount point this program did not make is never given to Git: Git's own removal
    // deletes what is mounted at a mount point, and it unlinks the files of a nested worktree before the kernel can refuse
    // anything. The look is the one every route makes, and it changes nothing.
    let foreign: Vec<Boundary> = volumes_below(target);
    if !destroy && foreign.is_empty() {
        return RemoveOutcome::LeftToGit;
    }
    let held: Held = match hold(target, &registration) {
        Ok(held) => held,
        Err(reason) => {
            debug(TAG, format!("{reason}; Git decides").as_str());
            return RemoveOutcome::LeftToGit;
        }
    };
    // A removal of this very worktree that was cut short inside its pass is finished by the same unforced command, and a tree
    // a pass left is refused in words that match it: both answers come from the record an earlier pass wrote and from what Git
    // reports about the tree.
    let continuation: crate::worktree_remove_around::Continuation =
        crate::worktree_remove_around::continuation_of(
            request,
            target,
            &registration,
            &held,
            foreign.as_slice(),
        );
    // Git's own removal makes the cleanliness proof only when the person did not force it (`remove_worktree` in
    // `builtin/worktree.c`: `if (!force) check_clean_worktree(wt, av[0])`), and a forced removal deletes the worktree
    // it was given whatever it holds, so the destroy answers for the same set of files.
    if !request.plan.force
        && !continuation.resuming
        && let Err(reason) =
            operations.check_clean(request, registration.admin.as_path(), request.common_dir)
    {
        if foreign.is_empty() {
            debug(
                TAG,
                format!(
                    "{} is not proven clean ({reason}); Git decides",
                    target.display()
                )
                .as_str(),
            );
            return RemoveOutcome::LeftToGit;
        }
        // The state a worktree is in the moment it was added makes the stat fields of its entries prove nothing, by Git's own
        // racy rule (a whole-second modification time that is not older than the index's), and the proof then refuses a tree
        // Git itself finds unchanged. Git settles such an entry by comparing it with the commit, and so does this program's own
        // proof that reads the files: the state is proven the same way this repository proves a conversion's tree, and no
        // worktree is removed on a cleanliness that was never proven.
        match operations.check_clean_by_content(request, registration.admin.as_path(), request.common_dir) {
            Ok(()) => debug(TAG, format!("the stat fields of {} proved nothing and its files are the ones the index names; the proof holds by content", target.display()).as_str()),
            Err(by_content) => {
                return crate::worktree_remove_around::refusal_beside_a_volume(request, target, &registration, foreign.as_slice(), continuation, by_content.as_str());
            }
        }
    }
    if let Err(reason) = confirm(&held, &registration) {
        debug(TAG, format!("{reason}; Git decides").as_str());
        return RemoveOutcome::LeftToGit;
    }
    // Git's own removal refuses a worktree whose Git directory holds a `modules` folder before it reads any file
    // (`validate_no_submodules`, called from `check_clean_worktree` in `builtin/worktree.c` at Git `v2.56.1`), because that
    //  folder is where `git submodule update` puts each submodule's own repository. The proof above refuses that state on a
    //  fresh pass, and this route then leaves the removal to Git, whose own words refuse it; a pass that resumes one an
    //  earlier command cut short makes no proof, and nothing may be destroyed for a worktree Git would not have touched.
    if !request.plan.force
        && the_registration_holds_a_submodule_repository(registration.admin.as_path())
    {
        let report: String =
            a_submodule_repository_report(target, registration.admin.join("modules").as_path());
        warn(TAG, report.as_str());
        return RemoveOutcome::Refused(report);
    }
    // The volumes below the tree are the removal's own decision, and this is where it is taken:
    // what this program left
    //  for its commit service is moved out,
    //  and anything else is left where it stands.
    let goes_around: bool =
        match take_the_pending_deletions_below(request.common_dir, &held, target) {
            Ok(VolumesBelow::Clear) => {
                if !destroy {
                    return RemoveOutcome::LeftToGit;
                }
                false
            }
            Ok(VolumesBelow::Foreign(_found)) => true,
            Ok(VolumesBelow::Unreadable(reason)) => {
                // A tree that cannot be read proves nothing either way, and the destroy is refused by the kernel for a subvolume
                // that contains another one; Git is not given a tree this program could not look at.
                debug(
                    TAG,
                    format!("{reason}; the destroy is the kernel's own decision").as_str(),
                );
                if !destroy {
                    return RemoveOutcome::LeftToGit;
                }
                false
            }
            Err(reason) => {
                let report: String = pending_deletion_report(target, reason.as_str());
                warn(TAG, report.as_str());
                return RemoveOutcome::Refused(report);
            }
        };
    // The snapshots ahead of an add are this program's own and stand in the registration the removal empties after the
    // destroy, so they go first: a pool that cannot be taken stops the removal while nothing has happened.
    if let Err(reason) =
        clear_the_pools_ahead_of_a_worktree(request.common_dir, handle_path(&held.admin).as_path())
    {
        let report: String =
            snapshots_ahead_report(target, registration.admin.as_path(), reason.as_str());
        warn(TAG, report.as_str());
        return RemoveOutcome::Refused(report);
    }
    // Nothing this program does not own stands in the registration it is about to empty
    // (`worktree_removal_goes_around_a_foreign_volume.rs`).
    if let Err(report) =
        crate::worktree_removal_goes_around_a_foreign_volume::a_volume_it_cannot_take(
            target,
            &registration,
            &held,
        )
    {
        warn(TAG, report.as_str());
        return RemoveOutcome::Refused(report);
    }
    // The walk and the clear above took time, and the destroy names the held subvolume, so the names and the lock are looked
    // at once more: what the first look proved is what this destroy answers for, and a lock or a swap since it is Git's.
    if let Err(reason) = confirm(&held, &registration) {
        debug(TAG, format!("{reason}; Git decides").as_str());
        return RemoveOutcome::LeftToGit;
    }
    // The caller's own last look comes after the proof of cleanliness and after every check above it: a worktree a command
    // added inside this one, or a record written into its Git directory, can arrive while that proof runs, and a caller
    // that read them before it proved this one clean has read them too early. Nothing is changed when it refuses.
    if let Err(reason) = last_look::before_the_destroy(request, target) {
        return RemoveOutcome::Refused(reason);
    }
    // The proof of cleanliness above starts Git and walks every tracked file, and the caller's own last look came after
    // it: a commit made on a detached `HEAD`, or a file written behind an `assume-unchanged` mark, in that window is Git
    // work this destroy would leave named by nothing. An unforced removal may not destroy it, and a forced one is the
    // person's own `--force`, which deletes the same set Git's own does.
    if !request.plan.force
        && let Some(reason) =
            crate::worktree_removal_git_work_it_would_destroy::git_work_it_would_destroy(
                request.context,
                request.common_dir,
                target,
                registration.admin.as_path(),
            )
    {
        return RemoveOutcome::Refused(reason);
    }
    // The registrations were read before the proof of cleanliness started Git and walked every tracked file, and a
    // worktree a command added inside this one in that window goes with the destroy exactly as one that stood there when
    // the person's command began. Asking it again here is what keeps it, as it is on the sweep's own last look
    // (`worktree_landed_removal_last_look.rs`).
    if !request.plan.force
        && let Some(reason) = crate::worktree_removal_a_worktree_inside_keeps_the_outer_one::a_worktree_inside_keeps_the_outer_one(
            request.common_dir,
            target,
        )
    {
        return RemoveOutcome::Refused(reason);
    }
    // The entries this removal is about to take from the worktree are named in the repository's own log before anything of
    // them goes: a person whose ignored directory went with a worktree is told what stood there, and no command after the
    // removal could say it. The list is Git's own, so what the record names is what this removal takes.
    crate::worktree_removal_deletions::record_the_entries_a_removal_takes(
        request.context,
        request.common_dir,
        registration.admin.as_path(),
        target,
    );
    if goes_around {
        return crate::worktree_remove_around::go_around(request, &held, &registration);
    }
    // What is about to be destroyed is recorded before the kernel call, so a command killed between the destroy and the
    // removal of the registration leaves a state the next command can finish instead of one only `git worktree prune`
    // could. A record that cannot be written costs that finish and nothing else, so the destruction goes on.
    if let Err(reason) = record_destroy(
        request.common_dir,
        registration.id.as_os_str(),
        &held.admin_identity,
        target,
    ) {
        warn(TAG, format!("the destroy of {} is not recorded, so a command that dies before its registration is removed leaves it to `git worktree prune`: {reason}", target.display()).as_str());
    }
    // The subvolume is handed to the service when it can be: it is renamed inside the parent this removal holds, a durable record
    // names it, and the service's own call deletes it later, so the person waits for one rename and no kernel delete.
    let mut marked: bool = false;
    match operations.hand_over(
        request.context,
        request.common_dir,
        &held,
        target,
        registration.id.as_os_str(),
    ) {
        Ok(()) => debug(
            TAG,
            format!(
                "the subvolume of {} is recorded for the service's delete",
                target.display()
            )
            .as_str(),
        ),
        Err(why) => {
            debug(
                TAG,
                format!(
                    "{why}; the subvolume of {} is destroyed here",
                    target.display()
                )
                .as_str(),
            );
            // The kernel call is next and nothing marks it afterwards, so the record says now that the files leave this path:
            // a command killed inside the call leaves a marked record whose path is gone, which the next command finishes,
            // while a path that is still there is dropped with nothing changed (a review finding, F4).
            record_destroyed(request.common_dir, registration.id.as_os_str());
            marked = true;
            if let Err(error) = operations.destroy(&held) {
                debug(TAG, format!("the subvolume of {} was not destroyed ({error}); the tree is looked at again", target.display()).as_str());
                forget_destroy(request.common_dir, registration.id.as_os_str());
                // The destroy ran after the walk, and the two are not one step: a worktree added below this one since the
                // walk is what makes the kernel refuse the call (`ENOTEMPTY`), and Git's own removal would unlink that
                // worktree's files. A volume the tree holds now is gone around, and anything else is Git's, which is what
                // it was before this proof existed.
                match take_the_pending_deletions_below(request.common_dir, &held, target) {
                    Ok(VolumesBelow::Foreign(_found)) => {
                        return crate::worktree_remove_around::go_around(
                            request,
                            &held,
                            &registration,
                        );
                    }
                    Err(reason) => {
                        let report: String = pending_deletion_report(target, reason.as_str());
                        warn(TAG, report.as_str());
                        return RemoveOutcome::Refused(report);
                    }
                    Ok(VolumesBelow::Clear | VolumesBelow::Unreadable(_)) => {}
                }
                return RemoveOutcome::LeftToGit;
            }
        }
    }
    // Either the kernel call returned or the directory was renamed away, so the record now proves the files are gone from the
    // path the person named; only that proof lets a later command remove the registration.
    if !marked {
        record_destroyed(request.common_dir, registration.id.as_os_str());
    }
    let outcome: RemoveOutcome = finish(&held, &registration, request);
    // A removal that finished has nothing left for a later command; one that could not remove the registration keeps its
    // record, which is what the next command finishes. A finished removal proves the name it freed is free: a program of
    // this wrapper may be writing into the worktree it took, and a write whose own directories are made again puts the
    // folder back there (issue 6298).
    if outcome == RemoveOutcome::Removed {
        return the_ending_of_a_finished_removal(&held, &registration, request, marked);
    }
    return outcome;
}
