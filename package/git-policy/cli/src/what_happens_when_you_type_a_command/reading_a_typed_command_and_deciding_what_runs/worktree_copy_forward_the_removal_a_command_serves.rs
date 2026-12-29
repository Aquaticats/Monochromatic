//! What:
//!  The two answers a `git worktree remove` this route serves asks before Git may take a worktree:
//!  the refusal of a typed removal whose destroy would leave Git work named by nothing,
//!  or take a worktree this repository registers inside the one it names,
//!  and the removal this route performs by destroying a subvolume.
//! Why:
//!  One `git worktree remove` asks both of them at one seam of `run_served` in `worktree_copy_forward.rs`:
//!  whether Git may take the worktree at all,
//!  and the one destroy that takes the worktree where Git may not.
//!  They are here so the file they left stays inside the linter's budget for one file,
//!  which the project keeps at 300 code lines and splits by role
//!  (`doc/decision/rust-files-keep-the-300-line-budget-after-the-vertical-reformat.md`).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const refusal = aTypedRemovalOfGitWorkRefused(realGit, overlay, facts); // ServedAnswer | undefined
//! const served = refusal ?? removeBySubvolume(realGit, overlay, facts); // ServedAnswer | undefined
//! ```

// What:     `use crate::waits_logs_names_and_checksums_used_everywhere::recording_the_write_the_program_is_stuck_in::current_step_record::CurrentStepRecord;` imports the record of the step a
//           landing is inside, which a Git runner is handed so a step it runs can be named in it.
// Why:      Both functions start Git for a step the removal itself makes, and each hands that runner a
//           record that names no step, because nothing of the landing is being recorded here.
//
// In TS you'd write (pseudocode):
// ```ts
// import { CurrentStepRecord } from './current_step_record';
// ```
use crate::waits_logs_names_and_checksums_used_everywhere::recording_the_write_the_program_is_stuck_in::current_step_record::CurrentStepRecord;
// What:     `use crate::running_the_real_git_program::the_repository_locations_and_worktree_command_plans_of_one_command::worktree_command_facts::CopyFacts;` imports the facts one forwarded
//           invocation is served from: the removal it planned, the force it carries and the
//           worktree it names.
// Why:      Both functions read the plan and the force, so the facts are the one value each of
//           them is asked about.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { CopyFacts } from './worktree_command_facts';
// ```
use crate::running_the_real_git_program::the_repository_locations_and_worktree_command_plans_of_one_command::worktree_command_facts::CopyFacts;
// What:     `use crate::running_the_real_git_program::what_a_finished_command_hands_back_and_what_a_forward_carries::a_finished_command::ForwardedRun;` imports the endings one forwarded run
//           reports, and `use crate::what_happens_when_you_type_a_command::reading_a_typed_command_and_deciding_what_runs::worktree_copy_forward_outcome::common_directory;` imports
//           the directory a repository's common Git directory is.
// Why:      A removal is answered in `ForwardedRun` (its sibling `ServedAnswer` wraps it), and the
//           common directory is what a removal without one of its own reads from the identity.
//
// In TS you'd write (pseudocode):
// ```ts
// import { type ForwardedRun } from './a_finished_command';
// import { commonDirectory } from './worktree_copy_forward_outcome';
// ```
use crate::running_the_real_git_program::what_a_finished_command_hands_back_and_what_a_forward_carries::a_finished_command::ForwardedRun;
use crate::what_happens_when_you_type_a_command::reading_a_typed_command_and_deciding_what_runs::worktree_copy_forward_outcome::common_directory;
// What:     `use crate::what_happens_when_you_type_a_command::reading_a_typed_command_and_deciding_what_runs::worktree_copy_forward_the_name_a_removal_freed::ServedAnswer;` imports what
//           a served invocation answered: the run itself, plus whether the answer already covered
//           the name the removal freed.
// Why:      Each function below answers either nothing (Git may have the worktree) or one of these,
//           and which answer a removal made is a fact only the removal knows.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { ServedAnswer } from './worktree_copy_forward_the_name_a_removal_freed';
// ```
#[cfg(unix)]
use crate::what_happens_when_you_type_a_command::reading_a_typed_command_and_deciding_what_runs::worktree_copy_forward_the_name_a_removal_freed::ServedAnswer;
// What:     `use std::ffi::OsString;` imports the owned, platform-encoded string Git's arguments are
//           made of.
// Why:      Both functions hand the arguments and the overlay through to the Git they start, so
//           both name the type (`String` would be the UTF-8 sibling, and a path is not text).
//
// In TS you'd write (pseudocode):
// ```ts
// // no 1:1 equivalent: an argument is a byte string, not a JS string
// ```
use std::ffi::OsString;
// What:     `use std::path::Path;` imports a borrowed filesystem path.
// Why:      The real Git and the worktree a removal names are paths this file only lends onward, so
//           the borrowed `Path` is enough and `PathBuf` (its owned sibling) is not needed here.
//
// In TS you'd write (pseudocode):
// ```ts
// // paths are strings in TS; Rust tells a borrowed view from an owned one
// ```
use std::path::Path;

/// What:
///  The refusal of a typed `git worktree remove` whose destroy would leave Git work named by nothing,
///  or take a worktree this repository registers inside the one it names,
///  in the forms of the command this program does not plan,
///  or nothing when Git may have it.
/// Why:
///  The planned form asks through the removal itself.
///  Every other spelling of a removal reaches real Git,
///  whose own removal deletes a commit only the worktree's `HEAD` names and an edit a mark hides without a word,
///  and takes a worktree this repository registers inside the one named with that worktree's own record,
///  so the decision holds for the person's own command as it does for the two landed routes
///  (`doc/decision/cli-git-wrapper-owner-answers-2026-11-12.md`,
///  "How far the protection of a worktree being removed reaches",
///  and the owner's amendment of 2026-12-07).
///  The worktree inside is asked first,
///  because that reading costs no Git start and a spelling Git adds later must not reopen the loss.
///  A worktree Git itself would refuse is no question here:
///  this program answers nothing for a directory no registration names,
///  and Git words that refusal itself.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const refusal = aTypedRemovalOfGitWorkRefused(realGit, overlay, facts); // ServedAnswer | undefined
/// ```
#[cfg(all(unix, target_os = "linux"))]
pub(crate) fn a_typed_removal_of_git_work_refused(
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
    let registration =
        match crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_registry::registered_worktree(common, target) {
            Ok(found) => found,
            Err(_reason) => return None,
        };
    let context: crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitContext =
        crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitContext {
            real_git: real_git.to_path_buf(),
            overlay: overlay.to_vec(),
            global_prefix: Vec::new(),
            common_dir: Some(common.to_path_buf()),
            step_record: CurrentStepRecord::nothing(),
        };
    // What:     the reason this removal keeps the worktree: a worktree this repository registers inside the
    //           one named, asked first, or else the Git work its destroy would leave named by nothing.
    // Why:      the worktree inside is read from the registrations alone, so an ordinary removal pays no Git
    //           start for it, and both reasons print the words one typed removal prints.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const reason = aWorktreeInsideKeepsTheOuterOne(common, target) ?? gitWorkItWouldDestroy(context, common, target, registration.admin);
    // ```
    let inside: Option<String> =
        crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_a_worktree_inside_keeps_the_outer_one::a_worktree_inside_keeps_the_outer_one(
            common, target,
        );
    // What:     `or_else` runs the closure only when there is no reason yet and answers what it answers.
    // Why:      this path hands the tree to real Git without walking it, so a folder inside whose registration names
    //           no folder is looked for here.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const insideOrUntold = inside ?? anUntoldWorktreeBelowATreeNotYetWalked(common, target);
    // ```
    let inside_or_untold: Option<String> = inside.or_else(|| {
        return crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_an_untold_registration_a_pointer_below_names::an_untold_worktree_below_a_tree_not_yet_walked(common, target);
    });
    let reason: Option<String> = match inside_or_untold {
        Some(found) => Some(found),
        None => {
            let git: Option<String> =
                crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_git_work_it_would_destroy::git_work_it_would_destroy(
                    &context,
                    common,
                    target,
                    registration.admin.as_path(),
                    false,
                );
            let trash: Option<String> =
                crate::extra_working_folders_for_one_project::reading_the_ignored_files_and_stage_containers_standing_in_the_tree::worktree_landed_ignored_kept_trash_files::why_written_trash_files_keep(
                    target,
                );
            match (git, trash) {
                (Some(first), Some(second)) => Some(format!("{first}; {second}")),
                (Some(found), None) | (None, Some(found)) => Some(found),
                (None, None) => None,
            }
        }
    };
    let report: String = match reason {
        Some(found) => crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_git_work_it_would_destroy::typed_refusal(
            target,
            found.as_str(),
        ),
        None => crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_of_a_plain_worktree_old::old_half_removed_plain_worktree(
            &context,
            common,
            target,
            registration.admin.as_path(),
        )?,
    };
    // What:     the refusal, marked as one that looked at no freed name, because nothing was removed at all.
    // Why:      the status is the one every refusal of this wrapper uses, and nothing after it judges the name.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return withTheNameOpen({ kind: 'failed', stderr: report + '\n', code: REFUSED_EXIT_CODE });
    // ```
    return Some(ServedAnswer::with_the_name_open(ForwardedRun::Failed {
        stderr: format!("{report}\n"),
        code: crate::converting_the_main_checkout::subvolume_command::REFUSED_EXIT_CODE,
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
pub(super) fn remove_by_subvolume(
    real_git: &Path,
    overlay: &[(OsString, OsString)],
    facts: &CopyFacts,
) -> Option<ServedAnswer> {
    use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove::remove_subvolume_worktree;
    use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_outcome::RemoveOutcome;
    use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_request_and_last_look::RemoveRequest;
    use std::io::Write;
    let plan = facts.remove_plan.as_ref()?;
    let common_dir: &Path = common_directory(&facts.identity)?;
    let context: crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitContext =
        crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitContext {
            real_git: real_git.to_path_buf(),
            overlay: overlay.to_vec(),
            global_prefix: facts.removal_settings.clone(),
            common_dir: None,
            step_record: CurrentStepRecord::nothing(),
        };
    let outcome: crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_outcome::RemoveOutcome =
        remove_subvolume_worktree(&RemoveRequest {
            context: &context,
            plan,
            common_dir,
            last_look: None,
            remote_fetch_is_no_reason: false,
        });
    match outcome {
        RemoveOutcome::LeftToGit => {
            if let Some(done) =
                crate::what_happens_when_you_type_a_command::reading_a_typed_command_and_deciding_what_runs::worktree_removal_already_the_state::the_removal_is_already_the_state(facts)
            {
                return Some(done);
            }
            crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_deletions_when_git_removes_a_registered_worktree::record_the_entries_a_removal_git_performs_takes(
                &context,
                common_dir,
                plan.target.as_path(),
            );
            return None;
        }
        RemoveOutcome::LeftToGitAfterRecording(_) => {
            return crate::what_happens_when_you_type_a_command::reading_a_typed_command_and_deciding_what_runs::worktree_removal_already_the_state::the_removal_is_already_the_state(facts);
        }
        RemoveOutcome::Removed | RemoveOutcome::DestroyedInPlace => {
            // Exact terminal output: the person runs a destroy that cannot be undone and accepts the risk that comes with it, which a forced removal words differently because nothing was checked for changes, and which a destroy made here words differently because nothing waits for the commit service then.
            let handed_over: bool = outcome == RemoveOutcome::Removed;
            let notice: &str =
                crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_notices::destroy_notice(plan.force, handed_over);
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
        RemoveOutcome::RemovedFileByFile | RemoveOutcome::RenamedAside => {
            // The worktree was an ordinary folder, or one whose add was cut off before its index. Its registration is gone,
            // and its files are gone too or wait under a hidden name for the commit service. Real Git prints nothing for a
            // removal that succeeds, so this command prints nothing either; a deletion that fails later is told by the next
            // command.
            return Some(ServedAnswer::with_the_name_answered(ForwardedRun::Ran(0)));
        }
        RemoveOutcome::RemovedAround(left) => {
            // The worktree is gone from Git's records and what was not this removal's stands where it was, so the command did
            // what it was asked and says the rest in the same breath: the path is still taken, and this is what frees it.
            let report: String =
                crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_goes_around_a_foreign_volume_reports::around_removal_report(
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
                crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_goes_around_a_foreign_volume_reports::emptied_around_report(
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
                code: crate::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::an_engine_failure_exit_code::ENGINE_FAILURE_EXIT_CODE,
            }));
        }
        RemoveOutcome::Refused(report) => {
            // Another removal can finish during the proof. Never reinterpret an incomplete change of our own.
            if let Some(done) = crate::what_happens_when_you_type_a_command::reading_a_typed_command_and_deciding_what_runs::worktree_removal_already_the_state::the_removal_is_already_the_state(facts) {
                return Some(done);
            }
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
                code: crate::converting_the_main_checkout::subvolume_command::REFUSED_EXIT_CODE,
            }));
        }
    }
}

/// Controls of the two answers a removal asks stay out of the release executable.
#[cfg(all(test, unix, target_os = "linux"))]
#[path = "worktree_copy_forward_the_removal_a_command_serves_tests.rs"]
mod tests;
