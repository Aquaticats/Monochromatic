//! What:
//!  Bringing each added path's worktree copy to the landed bytes after a commit landed,
//!  with descriptor-bound checks that never overwrite a concurrent edit.
//! Why:
//!  An added path's committed bytes differ from its worktree copy (a policy corrected it);
//!  the copy is replaced only while it still holds the original bytes,
//!  through a same-directory temporary file.
//!  A copy holding neither is kept and reported,
//!  since the commit already landed,
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! await installAddedWorktreeFiles({ repositoryRoot, records });
//! ```

/// Diagnostics.
use crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::debug_and_warning_lines_on_standard_error::{
    debug,
    warn,
};
/// Exact path bytes as file names,
/// and as text for messages.
use crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::paths_as_exact_bytes::{
    os_from_path_bytes,
    path_message_text,
};
/// The fail-closed recovery failure.
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::why_a_file_step_failed::{
    RecoveryError,
    io_failure,
};
/// One added-path record,
///  which carries the bytes the worktree copy receives.
use crate::reading_what_git_saved_on_disk::what_preparing_and_landing_a_commit_agree_on_and_when_it_was_captured::transaction_journal::AddedPath;
/// The Git context of a transaction run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { GitContext } from './transaction_git_request_and_reply_types';
/// ```
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitContext;
/// `BTreeMap` is a sorted map keyed by exact path bytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Map<Uint8Array, [string, Uint8Array]> with keys compared by bytes
/// ```
use std::collections::BTreeMap;
/// `Rc<[u8]>` is a shared handle to bytes no reader may change.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Uint8Array shared without a copy
/// ```
use std::rc::Rc;
/// The result and state types of one completion.
use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_completion_file_inspection::InstallResult;
use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_completion_file_inspection::WorktreeFileIdentity;
use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_completion_file_inspection::WorktreeFileState;
/// The inspection that accepts the original input and a retry's proven winning bytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { inspectWorktreeFileAgainstInputsAndOriginal } from './worktree_completion_file_inspection';
/// ```
use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_completion_file_inspection::inspect_worktree_file_against_inputs_and_original;
/// The winning commit's tree entries and blob bytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { winningTreeInputs } from './worktree_completion_winning_tree';
/// ```
use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_completion_winning_tree::winning_tree_inputs;
/// The replacement steps that carry the original's attributes and judge what the exchange displaced.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { replaceWorktreeFileWithOriginal } from './worktree_completion_replacement';
/// ```
use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_completion_replacement::replace_worktree_file_with_original;
/// What:
///  The control seams of the replacement's exchange,
///  which the controls in this module's sidecar arm.
#[cfg(test)]
pub(crate) use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_completion_replacement_state::{
    BETWEEN_LAST_LOOK_AND_EXCHANGE,
    THE_ACCOUNT_CANNOT_SET_AN_ATTRIBUTE,
    THE_FILESYSTEM_REFUSES_EXCHANGE,
};
/// `Path`/`PathBuf` are borrowed/owned filesystem paths.
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  Replace one unchanged worktree file through a same-directory temporary file;
///  returns
///       whether it was installed without an observed conflict.
/// Why:
///   `replaceWorktreeFile`:
///  the destination is checked again after the replacement is ready,
///  then exchanged,
///       and what the exchange displaced is checked before the replacement stays;
///  anything else puts the person's copy back and keeps it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function replaceWorktreeFile({ destination, bytes, identity }): Promise<boolean>;
/// ```
pub fn replace_worktree_file(
    destination: &Path,
    bytes: &[u8],
    identity: &WorktreeFileIdentity,
) -> Result<bool, RecoveryError> {
    return replace_worktree_file_with_original(destination, bytes, identity, None);
}

/// What:
///  Bring every added path's worktree copy to its landed bytes.
/// Why:
///   `installAddedWorktreeFiles`:
///  the bytes are the record's own,
///  which the pass that corrected the file holds,
///       so nothing is read from the object store;
///  a copy already holding the landed bytes is left alone,
///       which makes recovery idempotent;
///  a changed copy is kept and reported.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function installAddedWorktreeFiles({ repositoryRoot, records }): Promise<AddedWorktreeInstallResult>;
/// ```
pub fn install_added_worktree_files(
    repository_root: &Path,
    records: &[AddedPath],
) -> Result<InstallResult, RecoveryError> {
    return install_records(repository_root, records, &BTreeMap::new());
}

/// What:
///  Bring the added paths' worktree copies to their landed bytes,
///  also accepting the exact tree bytes of the winning commit a retry landed on.
/// Why:
///  A retry's winning commit may have left its own clean version in the worktree,
///  and only that commit's exact tree bytes may be replaced beside the original input.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const inputs = await winningTreeInputs({ context, cwd, commit: winningCommit, records });
/// return installRecords({ repositoryRoot, records, winningInputs: inputs });
/// ```
pub(crate) fn install_added_worktree_files_after_a_commit(
    context: &GitContext,
    cwd: &Path,
    repository_root: &Path,
    records: &[AddedPath],
    winning_commit: &str,
) -> Result<InstallResult, RecoveryError> {
    if records.is_empty() || winning_commit.is_empty() {
        return install_records(repository_root, records, &BTreeMap::new());
    }
    let winning_inputs: BTreeMap<Vec<u8>, (String, Rc<[u8]>)> =
        winning_tree_inputs(context, cwd, winning_commit, records)?;
    return install_records(repository_root, records, &winning_inputs);
}

/// What:
///  The install over every record with the accepted winning tree inputs it was given.
/// Why:
///  Both the ordinary install and the retry install share one loop,
///  so every accepted input is judged by the same inspection and replacement guard.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function installRecords({ repositoryRoot, records, winningInputs }): AddedWorktreeInstallResult;
/// ```
fn install_records(
    repository_root: &Path,
    records: &[AddedPath],
    winning_inputs: &BTreeMap<Vec<u8>, (String, Rc<[u8]>)>,
) -> Result<InstallResult, RecoveryError> {
    // `mut` allows collecting outcomes per path.
    let mut result: InstallResult = InstallResult::default();
    for record in records {
        let destination: PathBuf = repository_root.join(os_from_path_bytes(record.path.as_slice()));
        let shown: String = path_message_text(record.path.as_slice());
        // What: every exact input this record allows the copy to hold before replacing it.
        // Why:  a retry accepts both the first attempt's input and the proven winning commit's exact tree bytes.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const accepted = [record.original];
        // const winning = winningInputs.get(record.path); if (winning?.[0] === record.gitMode) accepted.push(winning[1]);
        // ```
        let mut accepted_inputs: Vec<&[u8]> = vec![record.original.as_ref()];
        if let Some((mode, bytes)) = winning_inputs.get(record.path.as_slice())
            && mode.as_str() == record.git_mode.as_str()
        {
            accepted_inputs.push(bytes.as_ref());
        }
        let (state, matched_original): (WorktreeFileState, Option<Vec<u8>>) =
            match inspect_worktree_file_against_inputs_and_original(
                destination.as_path(),
                record.git_mode.as_str(),
                accepted_inputs.as_slice(),
                record.intended.as_ref(),
            ) {
                Ok(found) => found,
                Err(error) => {
                    return Err(io_failure(
                        "checking the worktree file",
                        destination.as_path(),
                        &error,
                    ));
                }
            };
        let identity: WorktreeFileIdentity = match state {
            WorktreeFileState::Intended => continue,
            WorktreeFileState::Conflict => {
                warn(
                    "installAddedWorktreeFiles",
                    format!(
                        "Worktree copy of {path} changed or disappeared while monochromatic-git-policy-cli completed the commit; \
                         the committed bytes remain in HEAD and your worktree state was kept. \
                         Compare it with HEAD (git diff HEAD -- {path}).",
                        path = shown
                    )
                    .as_str(),
                );
                result.conflicted.push(record.path.clone());
                continue;
            }
            WorktreeFileState::Original(found) => found,
        };
        if !replace_worktree_file_with_original(
            destination.as_path(),
            record.intended.as_ref(),
            &identity,
            matched_original.as_deref(),
        )? {
            warn(
                "installAddedWorktreeFiles",
                format!(
                    "Worktree copy of {path} changed while its replacement was prepared; \
                     the committed bytes remain in HEAD and your edit was kept. \
                     Compare it with HEAD (git diff HEAD -- {path}).",
                    path = shown
                )
                .as_str(),
            );
            result.conflicted.push(record.path.clone());
            continue;
        }
        debug(
            "installAddedWorktreeFiles",
            format!("rewrote {shown} with its landed bytes").as_str(),
        );
        result.rewritten.push(record.path.clone());
    }
    return Ok(result);
}

/// Worktree completion controls stay out of the release executable.
#[cfg(test)]
#[path = "worktree_completion_tests.rs"]
mod tests;
