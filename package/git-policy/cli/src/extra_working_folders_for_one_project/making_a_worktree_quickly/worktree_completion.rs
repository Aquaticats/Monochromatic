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
/// Unique temporary names.
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::random_names::random_uuid;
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
/// The batch reader of committed blobs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { loadBlobBatch } from './blob_batch';
/// ```
use crate::reading_what_a_commit_would_save::reading_the_bytes_a_commit_would_save::blob_batch::load_blob_batch;
/// The tree-entry reader for the winning commit a retry lands on.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { winningTreeEntries } from './worktree_completion_file_inspection';
/// ```
use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_completion_file_inspection::winning_tree_entries;
/// The Git context of a transaction run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { GitContext } from './transaction_git_request_and_reply_types';
/// ```
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitContext;
/// `BTreeMap` and `BTreeSet` are sorted maps and sets keyed by exact path bytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Map<Uint8Array, [string, Uint8Array]> with keys compared by bytes
/// ```
use std::collections::{
    BTreeMap,
    BTreeSet,
};
/// `Rc<[u8]>` is a shared handle to bytes no reader may change.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Uint8Array shared without a copy
/// ```
use std::rc::Rc;
use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_completion_file_inspection::InstallResult;
use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_completion_file_inspection::WorktreeFileIdentity;
use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_completion_file_inspection::WorktreeFileState;
/// What:
///  The check before the rename,
///  which asks only the copy's identity.
/// Why:
///  The install is the only caller,
///  so the crate reaches it rather than a name outside.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { identityUnchanged } from './worktree_completion_file_inspection';
/// ```
use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_completion_file_inspection::identity_unchanged;
/// The inspection that accepts the original input and a retry's proven winning bytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { inspectWorktreeFileAgainstInputs } from './worktree_completion_file_inspection';
/// ```
use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_completion_file_inspection::inspect_worktree_file_against_inputs;
use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_completion_file_inspection::is_conflict_error;
/// The trait that gives files `.write_all`.
use std::io::Write;
/// `Path`/`PathBuf` are borrowed/owned filesystem paths.
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  Write `bytes` with `mode` into a fresh same-directory file.
/// Why:
///   The replacement is prepared completely before the destination is checked again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await writeFile(prepared, bytes, { mode, flag: 'wx' }); await chmod(prepared, mode);
/// ```
fn write_prepared(
    prepared: &Path,
    bytes: &[u8],
    mode: u32,
) -> std::io::Result<()> {
    let mut options: std::fs::OpenOptions = std::fs::OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(mode);
    }
    let mut file: std::fs::File = options.open(prepared)?;
    file.write_all(bytes)?;
    drop(file);
    return crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::a_record_or_folder_the_account_alone_may_read_and_write::protect_path(prepared, mode);
}

/// What:
///  Replace one unchanged worktree file through a same-directory temporary file;
///  returns
///       whether it was installed without an observed conflict.
/// Why:
///   `replaceWorktreeFile`:
///  the destination is checked again after the replacement is ready,
///       by the identity its one reading took rather than by a second read of its bytes.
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
    let unique: String = match random_uuid() {
        Ok(id) => id,
        Err(error) => return Err(RecoveryError(error.0)),
    };
    let directory: &Path = destination.parent().unwrap_or(destination);
    let prepared: PathBuf = directory.join(format!(".cli-git-added-{unique}"));
    let outcome: Result<bool, RecoveryError> =
        replace_through(prepared.as_path(), destination, bytes, identity);
    match &outcome {
        Ok(true) => {}
        Ok(false) => {
            let _ = std::fs::remove_file(&prepared);
        }
        Err(error) => {
            warn(
                "replaceWorktreeFile",
                format!(
                    "worktree completion failed for {}: {error}",
                    destination.display()
                )
                .as_str(),
            );
            let _ = std::fs::remove_file(&prepared);
        }
    }
    return outcome;
}

/// What:
///  The replacement steps for a prepared name.
/// Why:
///   `replace_worktree_file` removes the prepared file on every outcome but success.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // body of replaceWorktreeFile inside its try
/// ```
fn replace_through(
    prepared: &Path,
    destination: &Path,
    bytes: &[u8],
    identity: &WorktreeFileIdentity,
) -> Result<bool, RecoveryError> {
    if let Err(error) = write_prepared(prepared, bytes, identity.mode) {
        return Err(io_failure(
            "preparing the worktree replacement",
            prepared,
            &error,
        ));
    }
    // What: whether the copy is still the one the install's inspection read.
    // Why:  the replacement is complete beside it, and a copy whose identity moved is somebody's edit.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const unchanged = await identityUnchanged(destination, identity);
    // ```
    let unchanged: bool = match identity_unchanged(destination, identity) {
        Ok(answer) => answer,
        // A copy gone, unreadable or swapped for a link between the two looks is a copy this call keeps.
        Err(error) if is_conflict_error(&error) => false,
        Err(error) => {
            return Err(io_failure(
                "checking the worktree file",
                destination,
                &error,
            ));
        }
    };
    if !unchanged {
        return Ok(false);
    }
    if let Err(error) = std::fs::rename(prepared, destination) {
        return Err(io_failure(
            "installing the worktree replacement",
            destination,
            &error,
        ));
    }
    return Ok(true);
}

/// What:
///  The mode and exact bytes of the winning commit at every record path it holds as an ordinary file.
/// Why:
///  The worktree install accepts those bytes beside the original input,
///  so a copy the winning commit left clean follows the landed correction.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const entries = winningTreeEntries({ context, cwd, commit, paths });
/// const blobs = await loadBlobBatch({ context, cwd, oids: [...entries.values()].map((entry) => entry[1]) });
/// ```
fn winning_tree_inputs(
    context: &GitContext,
    cwd: &Path,
    commit: &str,
    records: &[AddedPath],
) -> Result<BTreeMap<Vec<u8>, (String, Rc<[u8]>)>, RecoveryError> {
    let mut paths: Vec<&[u8]> = Vec::with_capacity(records.len());
    let mut listed: BTreeSet<Vec<u8>> = BTreeSet::new();
    for record in records {
        if listed.insert(record.path.clone()) {
            paths.push(record.path.as_slice());
        }
    }
    let entries: BTreeMap<Vec<u8>, (String, String)> =
        winning_tree_entries(context, cwd, commit, paths.as_slice())?;
    let mut oids: Vec<String> = Vec::with_capacity(entries.len());
    for (_mode, oid) in entries.values() {
        oids.push(oid.clone());
    }
    let loaded: std::collections::HashMap<String, Vec<u8>> =
        load_blob_batch(context, cwd, oids.as_slice(), None).map_err(RecoveryError)?;
    let mut inputs: BTreeMap<Vec<u8>, (String, Rc<[u8]>)> = BTreeMap::new();
    for (path, (mode, oid)) in entries {
        let Some(bytes) = loaded.get(&oid) else {
            return Err(RecoveryError(format!(
                "reading the winning commit's bytes of {} failed: Git returned no blob for {oid}",
                path_message_text(path.as_slice())
            )));
        };
        inputs.insert(path, (mode, Rc::from(bytes.as_slice())));
    }
    return Ok(inputs);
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
        let state: WorktreeFileState = match inspect_worktree_file_against_inputs(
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
        if !replace_worktree_file(destination.as_path(), record.intended.as_ref(), &identity)? {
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
