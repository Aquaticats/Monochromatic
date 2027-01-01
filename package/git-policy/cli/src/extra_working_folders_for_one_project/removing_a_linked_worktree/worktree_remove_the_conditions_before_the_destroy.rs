//! What:
//!  The conditions a removal answers before anything is destroyed,
//!  one function each,
//!  so the order they are asked in is read in one place
//!  (`worktree_remove_when_every_condition_holds.rs`).
//!  Each function answers the ending that stops the removal,
//!  or nothing when its condition holds.
//! Why:
//!  Every one of these conditions is an answer of its own:
//!  the registration the directory belongs to and its lock,
//!  the condition that no process is working in the worktree,
//!  the Git work a destroy would leave named by nothing,
//!  a worktree this repository registers inside the one named,
//!  the record a conversion leaves beside the worktree,
//!  and the `modules` folder a submodule's own repository stands in.
//!  Two of those questions are asked twice,
//!  before the proof and again after the caller's last look,
//!  and each asks the same reading at both places.
//!  It is its own file because `worktree_remove_when_every_condition_holds.rs` reached the
//!  crate's length limit with these conditions in it
//!  (`rust/max-lines`).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // one function per condition, each answering the ending that stops the removal, or undefined
//! ```

// The caller makes a final check for a removal that finished concurrently before printing the result.
// A check here can record its reasoning without telling the person to force a removal that is already done.
use crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::debug_and_warning_lines_on_standard_error::debug;
// What:     `use crate::extra_working_folders_for_one_project::reading_attribute_files_and_proving_removal_cleanliness::worktree_clean_a_removals_proof::the_registration_holds_a_submodule_repository;`
//           imports the one reading of the `modules` folder a worktree's own Git directory may hold.
// Why:      Git refuses such a worktree before it reads any file, and this route asks the
//           folder for on the pass that makes no proof.
//
// In TS you'd write (pseudocode):
// ```ts
// import { theRegistrationHoldsASubmoduleRepository } from './worktree_clean_a_removals_proof';
// ```
use crate::extra_working_folders_for_one_project::reading_attribute_files_and_proving_removal_cleanliness::worktree_clean_a_removals_proof::the_registration_holds_a_submodule_repository;
// What:     `use crate::extra_working_folders_for_one_project::converting_a_linked_worktree::worktree_convert::converting_path;` imports the name a conversion's copy
//           beside a worktree stands at.
// Why:      A copy left at that name is named by nothing once the registration is gone, so the
//           refusal below has to name it.
//
// In TS you'd write (pseudocode):
// ```ts
// import { convertingPath } from './worktree_convert';
// ```
use crate::converting_the_main_checkout::worktree_convert_inspection::converting_path;
// What:     `use crate::extra_working_folders_for_one_project::converting_a_linked_worktree::worktree_convert_leftover_stage_record::recorded_stage_of;` imports the
//           record a conversion writes beside the worktree while it has a stage left there.
// Why:      A directory at the converting name without this record is the person's own, so only
//           the record proves the copy is a conversion's.
//
// In TS you'd write (pseudocode):
// ```ts
// import { recordedStageOf } from './worktree_convert_leftover_stage_record';
// ```
use crate::extra_working_folders_for_one_project::converting_a_linked_worktree::worktree_convert_leftover_stage_record::recorded_stage_of;
// What:     `use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_own_service_work::{
//             WorktreeProcessLook,
//             own_service_refusal_sentence,
//             processes_in_the_worktree_for_a_removal,
//           };` imports the look that tells the wrapper's own service's work from a foreign program,
//           and the words a refusal adds after waiting for that work.
// Why:      A process that worked in the worktree loses the folder and every file it holds at
//           once, and Git's own removal deletes it just the same.
//
// In TS you'd write (pseudocode):
// ```ts
// import { processesInTheWorktreeForARemoval } from './worktree_removal_own_service_work';
// ```
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_own_service_work::{
    WorktreeProcessLook,
    chromapm_worker_refusal_report,
    own_service_refusal_sentence,
    processes_in_the_worktree_for_a_removal,
};
// What:     `use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_a_worktree_inside_keeps_the_outer_one::a_worktree_inside_keeps_the_outer_one;`
//           imports the reading of the worktrees this repository registers inside the one named.
// Why:      A destroy takes a nested worktree's tracked edit and its record with the outer one,
//           and the two landed routes ask the same reading.
//
// In TS you'd write (pseudocode):
// ```ts
// import { aWorktreeInsideKeepsTheOuterOne } from './worktree_removal_a_worktree_inside_keeps_the_outer_one';
// ```
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_a_worktree_inside_keeps_the_outer_one::a_worktree_inside_keeps_the_outer_one;
// What:     `use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_git_work_it_would_destroy::{git_work_it_would_destroy, typed_refusal};`
//           imports the two readings of the Git work a destroy would leave named by nothing, and
//           the words a refused typed removal prints about it.
// Why:      A commit only the worktree names, and an edit a mark hides, are deleted without a
//           word by Git's own removal and by this one, so the person is told before anything goes.
//
// In TS you'd write (pseudocode):
// ```ts
// import { gitWorkItWouldDestroy, typedRefusal } from './worktree_removal_git_work_it_would_destroy';
// ```
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_git_work_it_would_destroy::{
    git_work_it_would_destroy,
    typed_refusal,
};
// What:     `use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_holds_the_worktree::{Held, confirm, lock_state};` imports
//           the directories one removal holds open, the look that compares them with the
//           registration again, and the question whether the registration is locked.
// Why:      A locked worktree is left to Git, and what the first look proved is what every later
//           destroy and proof answers for.
//
// In TS you'd write (pseudocode):
// ```ts
// import { confirm, lockState, type Held } from './worktree_removal_holds_the_worktree';
// ```
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_holds_the_worktree::{
    Held,
    confirm,
    lock_state,
};
// What:     `use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_outcome::RemoveOutcome;` imports the endings a removal
//           answers with.
// Why:      Each condition here answers the one ending that stops the removal, and its caller
//           reads which happened.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { RemoveOutcome } from './worktree_remove_outcome';
// ```
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_outcome::RemoveOutcome;
// What:     `use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_process_report::a_process_working_in_the_worktree_report;`
//           imports the words a removal refused for a working process says.
// Why:      The refusal a process keeps the worktree by is read by the person who asked for the
//           removal, and its sentence lives beside its own reason.
//
// In TS you'd write (pseudocode):
// ```ts
// import { aProcessWorkingInTheWorktreeReport } from './worktree_remove_process_report';
// ```
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_process_report::a_process_working_in_the_worktree_report;
// What:     `use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_registry::{Registration, registration_of};` imports the
//           record of which worktree registration a directory belongs to, and the lookup that
//           answers it.
// Why:      Every condition here is answered for one registration and no other, so the first one
//           hands the rest its `Registration`.
//
// In TS you'd write (pseudocode):
// ```ts
// import { registrationOf, type Registration } from './worktree_remove_registry';
// ```
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_registry::{
    Registration,
    registration_of,
};
// What:     `use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_reports::{a_submodule_repository_report, leftover_stage_report, stage_state};`
//           imports the words a removal ends with for a leftover conversion stage and its state,
//           and for a submodule's own repository the registration holds.
// Why:      A refusal is read by the person who asked for the removal, so its words are one
//           subject of their own and this file only chooses which to say.
//
// In TS you'd write (pseudocode):
// ```ts
// import { aSubmoduleRepositoryReport, leftoverStageReport, stageState } from './worktree_remove_reports';
// ```
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_reports::{
    a_submodule_repository_report,
    leftover_stage_report,
    stage_state,
};
// What:     `use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_request_and_last_look::{RemoveRequest, TAG};` imports what
//           the removal was asked and the tag its log lines carry.
// Why:      Every condition is answered for the plan the person named, and every line of this
//           subject writes the same tag.
//
// In TS you'd write (pseudocode):
// ```ts
// import { TAG, type RemoveRequest } from './worktree_remove_request_and_last_look';
// ```
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_request_and_last_look::{
    RemoveRequest,
    TAG,
};
// What:     `use std::path::{Path, PathBuf};` imports the borrowed path type and its owned
//           sibling. Their text siblings are `&str` and `String`, which cannot hold a path that
//           is not UTF-8.
// Why:      The worktree and the registration's directory are borrowed, and the path of a
//           conversion's copy beside the worktree is built here, which makes an owned path.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { Path, PathBuf } from '../paths';
// ```
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  The registration the directory belongs to,
///  or the ending that leaves the removal to Git when there is none or its lock stands.
/// Why:
///  Everything the removal does is done for one registration and no other,
///  and a directory no registration serves is Git's to remove.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function aRegistrationThatIsServedAndUnlocked(request: RemoveRequest, target: string): Registration | RemoveOutcome;
/// ```
pub(super) fn a_registration_that_is_served_and_unlocked(
    request: &RemoveRequest<'_>,
    target: &Path,
) -> Result<Registration, RemoveOutcome> {
    // What:     `registration_of(...)` answers the registration one directory belongs to, as a
    //           `Result`: the `Ok` arm holds the `Registration` this call names, and the `Err` arm
    //           is the reason it could not be read.
    // Why:      a directory no registration names is removed by Git itself, in Git's own words.
    let registration: Registration =
        match registration_of(request.common_dir, target, request.plan.operand.as_os_str()) {
            // What:     the registration the directory belongs to, handed on as the value of this
            //           call.
            // Why:      every condition below is asked about this one registration's Git directory.
            Ok(found) => found,
            // What:     the reason the directory is not served, said in a debug line before the
            //           ending is answered.
            // Why:      the person reads why the removal stopped in the journal, and nothing was
            //           changed by stopping there.
            Err(reason) => {
                debug(
                    TAG,
                    format!("{} is not served ({reason}); Git decides", target.display()).as_str(),
                );
                // What:     `Err(...)` is the "this call could not answer" variant of `Result`,
                //           holding the ending the caller returns.
                // Why:      Git decides, so the caller has nothing left to ask.
                return Err(RemoveOutcome::LeftToGit);
            }
        };
    // What:     `lock_state(...)` answers whether the registration is locked, as a `Result`: the
    //           `Ok` arm holds a `bool` (true when the lock entry stands), and the `Err` arm is
    //           the reason the entry could not be looked up.
    // Why:      Git's own removal refuses a locked worktree, and so does this one.
    match lock_state(registration.admin.as_path()) {
        // What:     `Ok(false)` is an unlocked registration, and the empty block says the removal
        //           goes on.
        // Why:      the ordinary worktree is unlocked and must be removed as before.
        Ok(false) => {}
        // What:     `Ok(true)` is a locked registration; the wrapper's own lock on a cut-off add
        //           lets the removal go on, and every other lock is said in a debug line and handed to Git.
        // Why:      the managed add locks the registration before its clone exists, and a kill leaves
        //           that lock on the cut-off shape this removal serves; a person's lock still keeps it.
        Ok(true) => {
            let managed_cut_off: bool =
                crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_cut_off_add_gate::the_registration_lock_is_the_managed_adds(
                    target,
                    registration.admin.as_path(),
                    request.common_dir,
                );
            if managed_cut_off {
                match crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_cut_off_add_gate::the_worktree_is_an_add_cut_off_before_its_index(
                    request.context,
                    target,
                    registration.admin.as_path(),
                    request.common_dir,
                ) {
                    Ok(true) => {}
                    Err(reason) => return Err(RemoveOutcome::Refused(reason)),
                    Ok(false) => {
                        debug(
                            TAG,
                            format!("{} is locked; Git decides", target.display()).as_str(),
                        );
                        return Err(RemoveOutcome::LeftToGit);
                    }
                }
            } else {
                debug(
                    TAG,
                    format!("{} is locked; Git decides", target.display()).as_str(),
                );
                return Err(RemoveOutcome::LeftToGit);
            }
        }
        // What:     `Err(reason)` is a lock entry that could not be looked up, said in a debug line
        //           and answered with the ending.
        // Why:      a lock that cannot be read may stand, and nothing is removed on a guess.
        Err(reason) => {
            debug(TAG, format!("{reason}; Git decides").as_str());
            return Err(RemoveOutcome::LeftToGit);
        }
    }
    // What:     `Ok(registration)` wraps the registration this call read, and it is the tail
    //           expression, so it is this call's answer.
    // Why:      the caller asks every condition below about this registration.
    return Ok(registration);
}

/// What:
///  The report a process working in the worktree keeps it by,
///  or nothing when no process stands there.
/// Why:
///  A build standing there loses the folder,
///  and so does an agent's session or a pager,
///  with every file any of them holds at once,
///  and a forced removal is the person's own decision and asks nothing,
///  exactly as it asks nothing about whether the worktree is clean.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function noProcessWorksInTheWorktree(request: RemoveRequest, target: string, registration: Registration): RemoveOutcome | undefined;
/// ```
pub(super) fn no_process_works_in_the_worktree(
    request: &RemoveRequest<'_>,
    target: &Path,
    registration: &Registration,
) -> Option<RemoveOutcome> {
    return no_process_of_the_table_works_in_the_worktree(
        request,
        target,
        registration,
        Path::new(monochromatic_starting_and_watching_programs::which_programs_are_running_and_since_when::process_use_targets_and_answers::PROC_ROOT),
    );
}

/// What:
///  The same question,
///  asked of the process table below `proc_root`.
/// Why:
///  A control hands in a table that cannot be read,
///  which this machine's own never is on demand.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function noProcessOfTheTableWorksInTheWorktree(request, target, registration, procRoot): RemoveOutcome | undefined
/// ```
pub(super) fn no_process_of_the_table_works_in_the_worktree(
    request: &RemoveRequest<'_>,
    target: &Path,
    registration: &Registration,
    proc_root: &Path,
) -> Option<RemoveOutcome> {
    // What:     only an unforced removal asks the process table; readable evidence that a process works
    //           there refuses with its report, and a table that cannot be read refuses as unproven.
    // Why:      both this route and Git's own removal delete the tree, so the question is asked
    //           before anything is handed to Git or destroyed.
    if !request.plan.force {
        match processes_in_the_worktree_for_a_removal(
            request.common_dir,
            target,
            registration.admin.as_path(),
            proc_root,
        ) {
            Ok(WorktreeProcessLook::Foreign(working)) => {
                // What:     the sentence the person reads, built from the worktree, the reason the
                //           processes keep it (`working.why_with_every_number()` answers that reason as
                //           text) and how many they are.
                // Why:      the person ends them or leaves the worktree, so the `ps` command takes every
                //           number, also those the sentence only counts, and the words around them agree
                //           with how many there are.
                let report: String = a_process_working_in_the_worktree_report(
                    target,
                    working.why_with_every_number().as_str(),
                    working.count(),
                );
                debug(TAG, report.as_str());
                return Some(RemoveOutcome::Refused(report));
            }
            Ok(WorktreeProcessLook::OwnServiceStillThere {
                working,
                work,
            }) => {
                let mut report: String = a_process_working_in_the_worktree_report(
                    target,
                    working.why_with_every_number().as_str(),
                    working.count(),
                );
                report.push_str(own_service_refusal_sentence(work).as_str());
                debug(TAG, report.as_str());
                return Some(RemoveOutcome::Refused(report));
            }
            Ok(WorktreeProcessLook::ChromapmWorkerStillThere) => {
                let report: String = chromapm_worker_refusal_report(target, false);
                debug(TAG, report.as_str());
                return Some(RemoveOutcome::Refused(report));
            }
            Ok(WorktreeProcessLook::None) => {}
            Err(reason) => {
                let report: String = format!(
                    "monochromatic-git-policy-cli: refusing to remove the worktree {}: {reason}. Nothing was removed. Run the command again when the process table can be read; a removal that must take the folder anyway passes `--force`, which deletes the worktree whatever it holds, exactly as real Git does.",
                    target.display()
                );
                debug(TAG, report.as_str());
                return Some(RemoveOutcome::Refused(report));
            }
        }
    }
    return None;
}

/// What:
///  The report that keeps the worktree for the Git work a destroy would leave named by nothing,
///  in the words a typed removal prints,
///  or nothing when the destroy would strand none.
/// Why:
///  A form this removal does not serve goes on to real Git,
///  whose own removal deletes a commit only the worktree's `HEAD` names,
///  and an edit a mark hides without a word,
///  and the person typed the removal,
///  so the words name the command that keeps the work.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function noGitWorkIsLeftNamedByNothing(request: RemoveRequest, target: string, registration: Registration): RemoveOutcome | undefined;
/// ```
pub(super) fn no_git_work_is_left_named_by_nothing(
    request: &RemoveRequest<'_>,
    target: &Path,
    registration: &Registration,
) -> Option<RemoveOutcome> {
    // What:     `?` on an `Option` returns early when it is `None`, so the reason this line names
    //           is the one the shared reading answered, and nothing is answered when it answered
    //           nothing.
    // Why:      the reading, and the question whether a forced removal asks it at all, are written
    //           once for both places that ask them.
    let reason: String = the_git_work_a_destroy_would_strand(request, target, registration)?;
    // What:     the words a typed `git worktree remove` prints, with the reason inside them.
    // Why:      the person typed the removal, so the sentence names the command Git itself answers.
    // The caller checks whether another command finished the removal while we read.
    // Only its final answer can tell the person a forced removal is still possible.
    return Some(RemoveOutcome::Refused(typed_refusal(
        target,
        reason.as_str(),
    )));
}

/// What:
///  The report that keeps the worktree for the Git work stranded after the proof,
///  as the reading gave the reason,
///  or nothing when none was stranded.
/// Why:
///  The proof of cleanliness starts Git and walks every tracked file,
///  and the caller's own last look comes after it,
///  so a commit made on a detached `HEAD` of that window is Git work,
///  which this destroy would leave named by nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function noGitWorkWasStrandedAfterTheProof(request: RemoveRequest, target: string, registration: Registration): RemoveOutcome | undefined;
/// ```
pub(super) fn no_git_work_was_stranded_after_the_proof(
    request: &RemoveRequest<'_>,
    target: &Path,
    registration: &Registration,
) -> Option<RemoveOutcome> {
    // What:     the reason this place answers with, as the shared reading gave it.
    // Why:      this place answers the reason itself, and a forced removal asks nothing.
    let reason: String = the_git_work_a_destroy_would_strand(request, target, registration)?;
    return Some(RemoveOutcome::Refused(reason));
}

/// What:
///  The report that keeps the outer worktree for a worktree this repository registers inside it,
///  in the words a typed removal prints,
///  or nothing when none stands inside.
/// Why:
///  The destroy takes that worktree's checkout and its own Git directory,
///  so its tracked edit and the record that names it are then named by nothing,
///  and a forced removal is the person's own instruction and asks nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function noWorktreeIsRegisteredInsideIt(request: RemoveRequest, target: string): RemoveOutcome | undefined;
/// ```
pub(super) fn no_worktree_is_registered_inside_it(
    request: &RemoveRequest<'_>,
    target: &Path,
) -> Option<RemoveOutcome> {
    // What:     the sentence the reading answered, or nothing when no worktree stands inside.
    // Why:      this route asks the same reading the two landed routes ask as the destroy comes.
    let reason: String = a_worktree_inside_the_one_named(request, target)?;
    // What:     the words a typed removal prints, with that sentence inside them.
    // Why:      the person reads the command that keeps the nested worktree.
    // The caller checks whether another command finished the removal while we read.
    // Only its final answer can tell the person a forced removal is still possible.
    return Some(RemoveOutcome::Refused(typed_refusal(
        target,
        reason.as_str(),
    )));
}

/// What:
///  The report that keeps the outer worktree for a worktree a command added inside it
///  after the proof,
///  as the reading gave the reason,
///  or nothing when none was added.
/// Why:
///  The registrations were read before the proof started Git and walked every tracked file,
///  and a worktree added inside this one in that window goes with the destroy exactly as one
///  that stood there when the person's command began.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function noWorktreeWasAddedInsideItAfterTheProof(request: RemoveRequest, target: string): RemoveOutcome | undefined;
/// ```
pub(super) fn no_worktree_was_added_inside_it_after_the_proof(
    request: &RemoveRequest<'_>,
    target: &Path,
) -> Option<RemoveOutcome> {
    // What:     the reason this place answers with, as the shared reading gave it.
    // Why:      asking again here is what keeps a worktree added inside this one in that window.
    let reason: String = a_worktree_inside_the_one_named(request, target)?;
    return Some(RemoveOutcome::Refused(reason));
}

/// What:
///  The report that keeps the worktree for a conversion's leftover stage beside it,
///  or nothing when no conversion left a record there.
/// Why:
///  The copy is named by the journal in the registration this removal deletes,
///  so a removal now would leave it behind with nothing to find it by,
///  and the person finishes or discards it first.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function noConversionRecordStandsBesideIt(target: string, registration: Registration): RemoveOutcome | undefined;
/// ```
pub(super) fn no_conversion_record_stands_beside_it(
    target: &Path,
    registration: &Registration,
) -> Option<RemoveOutcome> {
    // What:     the name a conversion's copy beside the worktree stands at, as an owned path.
    // Why:      the refusal names it, and the state of the stage is read for that same path.
    let converting: PathBuf = converting_path(target);
    // What:     `recorded_stage_of(...).is_some()` is true when the conversion's own record stands
    //           beside the worktree, which is what proves a copy at that name is a conversion's.
    // Why:      a directory at that name without the record is the person's own, and refusing on
    //           the name alone would block the removal with nothing able to clear it.
    if recorded_stage_of(target).is_some() {
        // What:     the refusal, built from the worktree, the converting name and the state that
        //           stage is in.
        // Why:      the person reads what stands there and what ends it.
        let report: String = leftover_stage_report(
            target,
            converting.as_path(),
            stage_state(registration.admin.as_path(), target, converting.as_path()),
        );
        debug(TAG, report.as_str());
        return Some(RemoveOutcome::Refused(report));
    }
    return None;
}

/// What:
///  The report that keeps the worktree for the `modules` folder its own Git directory holds,
///  or nothing when no such folder stands there.
/// Why:
///  Git's own removal refuses such a worktree before it reads any file:
///  `validate_no_submodules` is called from `check_clean_worktree` in `builtin/worktree.c`,
///  and it refuses that state at Git `v2.56.1`,
///  because that folder is where `git submodule update` puts each submodule's own repository,
///  and a pass that resumes one an earlier command cut short makes no proof,
///  so nothing may be destroyed for a worktree Git would not have touched.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function noSubmoduleRepositoryStandsInTheRegistration(request: RemoveRequest, target: string, registration: Registration): RemoveOutcome | undefined;
/// ```
pub(super) fn no_submodule_repository_stands_in_the_registration(
    request: &RemoveRequest<'_>,
    target: &Path,
    registration: &Registration,
) -> Option<RemoveOutcome> {
    // What:     `if !request.plan.force && ...` asks the reading only for an unforced removal.
    // Why:      a forced removal is the person's own instruction, as it is for the Git work above.
    if !request.plan.force
        && the_registration_holds_a_submodule_repository(registration.admin.as_path())
    {
        // What:     the refusal, naming the worktree and the `modules` folder under its own Git
        //           directory.
        // Why:      the person reads which folder stands in the way of Git's own removal.
        let report: String =
            a_submodule_repository_report(target, registration.admin.join("modules").as_path());
        debug(TAG, report.as_str());
        return Some(RemoveOutcome::Refused(report));
    }
    return None;
}

/// What:
///  The ending that leaves the removal to Git when the names this removal holds open and the
///  registration's lock no longer agree with it,
///  or nothing when they still do.
/// Why:
///  The walk and the clear before the destroy take time,
///  and the destroy names the held subvolume,
///  so what the first look proved is what this destroy answers for and a swap since it is Git's.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theNamesAndTheLockStillHold(held: Held, registration: Registration): RemoveOutcome | undefined;
/// ```
pub(super) fn the_names_and_the_lock_still_hold(
    held: &Held,
    registration: &Registration,
    cut_off: bool,
) -> Option<RemoveOutcome> {
    // What:     `if let Err(reason) = confirm(...)` runs the look and takes the reason it answered
    //           when the held directories and the lock no longer match the registration.
    // Why:      the destroy names the held subvolume, so a registration that moved is not its.
    let common_dir: &Path = registration
        .worktrees
        .parent()
        .unwrap_or(registration.worktrees.as_path());
    if let Err(reason) = confirm(held, registration, cut_off, common_dir) {
        debug(TAG, format!("{reason}; Git decides").as_str());
        return Some(RemoveOutcome::LeftToGit);
    }
    return None;
}

/// What:
///  The refusal that keeps a worktree whose folder was the cut-off shape when the destroy is decided,
///  or nothing when the shape still holds or was never that shape.
/// Why:
///  A file beside the pointer,
///  a live add claim or a recorded merge or rebase that arrived while the removal ran
///  keeps the folder exactly as the destroy-moment question for hidden edits and commits does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const kept = noCutOffAddChangedBeforeTheDestroy(target, admin, commonDir); // RemoveOutcome | undefined
/// ```
pub(super) fn no_cut_off_add_changed_before_the_destroy(
    context: &crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitContext,
    target: &Path,
    admin: &Path,
    common_dir: &Path,
) -> Option<RemoveOutcome> {
    match crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_cut_off_add_gate::the_worktree_is_an_add_cut_off_before_its_index(
        context,
        target,
        admin,
        common_dir,
    ) {
        Ok(true) => return None,
        Ok(false) => {
            return Some(RemoveOutcome::Refused(String::from(
                "the worktree changed while it was being removed, so nothing is removed; run the command again",
            )));
        }
        Err(reason) => {
            debug(TAG, reason.as_str());
            return Some(RemoveOutcome::Refused(reason));
        }
    }
}

/// What:
///  The reason a destroy of this worktree would leave Git work named by nothing,
///  or nothing when a forced removal asks the question at all or the work is all named.
/// Why:
///  Two places ask this reading,
///  one before anything is handed to Git and one after the caller's last look,
///  and the guard for a forced removal is part of the question,
///  so the reading and the guard are written once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theGitWorkADestroyWouldStrand(request: RemoveRequest, target: string, registration: Registration): string | undefined;
/// ```
fn the_git_work_a_destroy_would_strand(
    request: &RemoveRequest<'_>,
    target: &Path,
    registration: &Registration,
) -> Option<String> {
    // What:     `request.plan.force` is the person's own `--force`, taken from the plan of the
    //           directory named.
    // Why:      a forced removal is the person's own instruction and deletes the same set Git's
    //           own does, so the reading is not asked.
    if request.plan.force {
        return None;
    }
    // What:     the two readings of the Git work, answered as the words a person reads.
    // Why:      a removal asks them in one order at both places, so the sentence cannot drift
    //           between the place before the proof and the place after it.
    return git_work_it_would_destroy(
        request.context,
        request.common_dir,
        target,
        registration.admin.as_path(),
        request.remote_fetch_is_no_reason,
    );
}

/// What:
///  The reason a destroy of this worktree would take a worktree registered inside it,
///  or nothing when a forced removal asks the question at all or none stands inside.
/// Why:
///  Two places ask this reading,
///  and the guard for a forced removal is part of the question,
///  so the reading and the guard are written once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function aWorktreeInsideTheOneNamed(request: RemoveRequest, target: string): string | undefined;
/// ```
fn a_worktree_inside_the_one_named(
    request: &RemoveRequest<'_>,
    target: &Path,
) -> Option<String> {
    // What:     the person's own `--force`, taken from the plan of the directory named.
    // Why:      a forced removal asks nothing about the registrations inside the worktree.
    if request.plan.force {
        return None;
    }
    // What:     the registrations of this repository that name a worktree inside `target`.
    // Why:      a nested worktree's tracked edit and its record go with the destroy.
    return a_worktree_inside_keeps_the_outer_one(request.common_dir, target);
}
