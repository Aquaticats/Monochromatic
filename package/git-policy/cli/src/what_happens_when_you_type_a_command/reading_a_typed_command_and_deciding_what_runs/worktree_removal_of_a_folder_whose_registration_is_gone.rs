//! What:
//!  What a typed `git worktree remove` does for a folder whose `.git` file names an entry
//!  directly below this repository's `worktrees` directory that does not exist:
//!  with a force the plain-folder hand-over renames it aside for the commit service,
//!  and without one the command refuses and names the forced command.
//! Why:
//!  A killed `git worktree add` can leave a folder with files whose `.git` names a registration that another step
//!  removed,
//!  and Git's own removal refuses that folder as no working tree,
//!  so the command the interrupted-add notice prints fails and every later command prints the notice again.
//!  Only that shape is served here:
//!  a folder whose `.git` names another repository's entry or lacks a `.git` file stays Git's own refusal,
//!  and only a person's `--force` lets this program remove a folder that may hold somebody's files.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const served = removeTheFolderWhoseRegistrationIsGone({ realGit, overlay, facts }); // ServedAnswer | undefined
//! ```

/// What:
///  `ObjectId` is the device,
///  inode and birth time a folder had when it was opened,
///  and `identity_of` reads it.
/// Why:
///  the hand-over records which folder it renamed aside,
///  so the service deletes only that object.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { identityOf, type ObjectId } from '../fs-beneath-identity';
/// ```
use crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_identity::{
    ObjectId,
    identity_of,
};
/// What:
///  `open_root` holds a directory open without following a link,
///  and `open_directory_at` opens one plain name below it the same way.
/// Why:
///  the hand-over renames the folder through the held parent and never resolves its path again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { openDirectoryAt, openRoot } from '../fs-beneath-open';
/// ```
use crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_open::{
    open_directory_at,
    open_root,
};
/// What:
///  `CopyFacts` carries the removal plan and the repository directories one forwarded invocation has.
/// Why:
///  a folder is served only when the command planned a removal of it with a force count Git reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { CopyFacts } from './worktree-command-facts';
/// ```
use crate::running_the_real_git_program::the_repository_locations_and_worktree_command_plans_of_one_command::worktree_command_facts::{
    CopyFacts,
    RemovePlan,
};
/// What:
///  `ForwardedRun` is how one forwarded run ended.
/// Why:
///  the removal this program performs answers as a run that exited zero or failed with its words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ForwardedRun } from './a-finished-command';
/// ```
use crate::running_the_real_git_program::what_a_finished_command_hands_back_and_what_a_forward_carries::a_finished_command::ForwardedRun;
/// What:
///  `ENGINE_FAILURE_EXIT_CODE` is the wrapper's status for a failure of its own bookkeeping or a step it started.
/// Why:
///  a hand-over that could not record or rename its folder is such a failure,
///  not the person's refusal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ENGINE_FAILURE_EXIT_CODE } from './an-engine-failure-exit-code';
/// ```
use crate::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::an_engine_failure_exit_code::ENGINE_FAILURE_EXIT_CODE;
/// What:
///  `CurrentStepRecord::nothing()` is the empty step record a Git runner is handed when no landing is being recorded.
/// Why:
///  the hand-over wakes the service through a Git context,
///  and that context carries a step record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { CurrentStepRecord } from './current-step-record';
/// ```
use crate::waits_logs_names_and_checksums_used_everywhere::recording_the_write_the_program_is_stuck_in::current_step_record::CurrentStepRecord;
/// What:
///  `GitContext` is the real Git,
///  overlay,
///  settings and common directory one run uses.
/// Why:
///  the hand-over wakes the repository's commit service through it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { GitContext } from './transaction-git-request-and-reply-types';
/// ```
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitContext;
/// What:
///  `common_directory` reads the common Git directory out of a repository identity,
///  and `ServedAnswer` is what a served invocation answered.
/// Why:
///  the question compares the pointer's target with this repository's `worktrees` directory,
///  and the caller expects a served answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { commonDirectory } from './worktree-copy-forward-outcome';
/// import type { ServedAnswer } from './worktree-copy-forward-the-name-a-removal-freed';
/// ```
use crate::what_happens_when_you_type_a_command::reading_a_typed_command_and_deciding_what_runs::worktree_copy_forward_outcome::common_directory;
#[cfg(unix)]
use crate::what_happens_when_you_type_a_command::reading_a_typed_command_and_deciding_what_runs::worktree_copy_forward_the_name_a_removal_freed::ServedAnswer;
use crate::converting_the_main_checkout::subvolume_command::REFUSED_EXIT_CODE;
use std::ffi::{
    OsStr,
    OsString,
};
use std::fs::File;

/// What:
///  The refusal or failure answer for a folder this program did not remove.
/// Why:
///  the status and the wording of a failure are the same at every step that can stop the removal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function failedRemoval(target: Path, reason: string, code: number): ServedAnswer;
/// ```
fn failed_removal(
    target: &std::path::Path,
    reason: &str,
    code: i32,
) -> ServedAnswer {
    return ServedAnswer::with_the_name_open(ForwardedRun::Failed {
        stderr: format!(
            "monochromatic-git-policy-cli: the folder {} was not removed: {reason}\n",
            target.display()
        ),
        code,
    });
}

/// What:
///  Remove the folder of a `git worktree remove` whose `.git` file names a registration of this repository that does
///  not exist,
///  or refuse its unforced removal with a sentence naming the forced command,
///  or nothing when the command names no such folder.
/// Why:
///  Git's own removal refuses that folder as no working tree,
///  and the notice an interrupted add prints names this very command,
///  so the forced spelling must rename the folder aside where the service deletes it afterwards,
///  and the unforced spelling keeps a folder that may hold somebody's files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const served = removeTheFolderWhoseRegistrationIsGone({ realGit, overlay, facts });
/// ```
pub(crate) fn remove_a_folder_whose_registration_is_gone(
    real_git: &std::path::Path,
    overlay: &[(OsString, OsString)],
    facts: &CopyFacts,
) -> Option<ServedAnswer> {
    let plan: &RemovePlan = facts.remove_plan.as_ref()?;
    let common_dir: &std::path::Path = match facts.common_dir.as_deref() {
        Some(found) => found,
        None => common_directory(&facts.identity)?,
    };
    let missing: std::path::PathBuf =
        crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_plan::missing_registration_of_this_repository(plan.target.as_path(), common_dir)?;
    if !plan.force {
        let operand: String =
            monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::quoting_bytes_for_a_shell_command::operand_after_the_end_of_options(
                plan.target.as_os_str().as_encoded_bytes(),
            );
        return Some(ServedAnswer::with_the_name_open(ForwardedRun::Failed {
            stderr: format!(
                "monochromatic-git-policy-cli: the folder {} is not registered as a worktree of this repository: its `.git` names {}, which does not exist, and nothing proves the files there are an interrupted add's, so it was not changed. If it must go anyway, `git worktree remove --force {operand}` removes it.\n",
                plan.target.display(),
                missing.display(),
            ),
            code: REFUSED_EXIT_CODE,
        }));
    }
    let parent_path: &std::path::Path = plan.target.parent()?;
    let name: &OsStr = plan.target.file_name()?;
    let registration: &OsStr = missing.file_name()?;
    let parent: File = match open_root(parent_path) {
        Ok(opened) => opened,
        Err(error) => {
            return Some(failed_removal(
                plan.target.as_path(),
                format!("the directory that holds it cannot be opened ({error})").as_str(),
                ENGINE_FAILURE_EXIT_CODE,
            ));
        }
    };
    let target: File = match open_directory_at(&parent, name) {
        Ok(opened) => opened,
        Err(error) => {
            return Some(failed_removal(
                plan.target.as_path(),
                format!("the folder cannot be opened ({error})").as_str(),
                ENGINE_FAILURE_EXIT_CODE,
            ));
        }
    };
    let identity: ObjectId = match identity_of(&target) {
        Ok(found) => found,
        Err(error) => {
            return Some(failed_removal(
                plan.target.as_path(),
                format!("its identity cannot be read ({error})").as_str(),
                ENGINE_FAILURE_EXIT_CODE,
            ));
        }
    };
    let context: GitContext = GitContext {
        real_git: real_git.to_path_buf(),
        overlay: overlay.to_vec(),
        global_prefix: facts.removal_settings.clone(),
        common_dir: None,
        step_record: CurrentStepRecord::nothing(),
    };
    let told = crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_hand_over_queue_and_wake::ThroughTheService {
        context: &context,
    };
    return match crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_plain_folder_hand_over::hand_over_plain_removal_with(
        common_dir,
        &parent,
        parent_path,
        name,
        &identity,
        None,
        plan.target.as_path(),
        registration,
        &told,
    ) {
        Ok(()) => Some(ServedAnswer::with_the_name_answered(ForwardedRun::Ran(0))),
        Err(reason) => Some(failed_removal(
            plan.target.as_path(),
            reason.as_str(),
            ENGINE_FAILURE_EXIT_CODE,
        )),
    };
}
