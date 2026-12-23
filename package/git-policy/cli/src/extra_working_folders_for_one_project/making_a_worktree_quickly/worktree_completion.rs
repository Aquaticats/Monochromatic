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
/// import { inspectWorktreeFileAgainstInputsAndOriginal } from './worktree_completion_file_inspection';
/// ```
use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_completion_file_inspection::inspect_worktree_file_against_inputs_and_original;
use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_completion_file_inspection::is_conflict_error;
/// The file's complete permission bits,
/// owner,
/// group and extended attributes,
/// and the write that gives a replacement all of them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Kept, WriteFailure, write_new } from './direct_fix_install_writes';
/// ```
use crate::running_every_check_in_order::the_built_in_policies::direct_fix_install_writes::{
    Kept,
    WriteFailure,
    exchange,
    write_new,
};
/// The extended attributes a file carries outside its bytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { attributesOf } from './direct_fix_install_attributes';
/// ```
use crate::running_every_check_in_order::the_built_in_policies::direct_fix_install_attributes::attributes_of;
/// `Path`/`PathBuf` are borrowed/owned filesystem paths.
use std::path::{
    Path,
    PathBuf,
};

// What: A control's step between the last look and the exchange, where an editor may save.
// Why:  A save in that seam cannot be provoked without a step there; nothing outside the tests sets it.
//
// In TS you'd write (pseudocode):
// ```ts
// // if (test) beforeExchange.push((destination) => { ... });
// ```
#[cfg(test)]
thread_local! {
    // The control's step, if one is running on this thread.
    pub(crate) static BETWEEN_LAST_LOOK_AND_EXCHANGE: std::cell::RefCell<Option<Box<dyn FnMut(&Path)>>> = const { std::cell::RefCell::new(None) };
    // Whether a control makes the filesystem refuse an exchange on this thread.
    pub(crate) static THE_FILESYSTEM_REFUSES_EXCHANGE: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    // Whether a control makes the replacement carry an attribute this account cannot set on this thread.
    pub(crate) static THE_ACCOUNT_CANNOT_SET_AN_ATTRIBUTE: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// What:
///  Run the control's step between the last look and the exchange,
///  when a control is running.
/// Why:
///   The production path has no step here,
///  and the exchange stays adjacent to the look it follows.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // betweenLastLookAndExchange.forEach((step) => step(destination));
/// ```
fn between_last_look_and_exchange(destination: &Path) {
    #[cfg(test)]
    {
        BETWEEN_LAST_LOOK_AND_EXCHANGE.with(|hook| {
            let mut borrowed = hook.borrow_mut();
            if let Some(step) = borrowed.as_mut() {
                step(destination);
            }
        });
    }
    // UNTESTED ON WINDOWS: no gate compiles or runs this branch (the crate does not build for Windows; README, Requirements).
    #[cfg(not(test))]
    {
        let _ = destination;
    }
}

/// What:
///  Whether a control makes this thread's exchange fail as a filesystem without exchange does.
/// Why:
///  No filesystem of the test host refuses an exchange,
///  so a control states that refusal on the thread it runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // return THE_FILESYSTEM_REFUSES_EXCHANGE.get();
/// ```
fn filesystem_refuses_exchange() -> bool {
    #[cfg(test)]
    {
        return THE_FILESYSTEM_REFUSES_EXCHANGE.with(|flag| flag.get());
    }
    // UNTESTED ON WINDOWS: no gate compiles or runs this branch (the crate does not build for Windows; README, Requirements).
    #[cfg(not(test))]
    {
        return false;
    }
}

/// What:
///  Whether a control makes this thread's replacement carry an attribute its account may not set.
/// Why:
///  An attribute this account can set on the original can also be set on its replacement,
///  so a control states the refusal the kernel would give on the thread it runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // return THE_ACCOUNT_CANNOT_SET_AN_ATTRIBUTE.get();
/// ```
fn account_cannot_set_an_attribute() -> bool {
    #[cfg(test)]
    {
        return THE_ACCOUNT_CANNOT_SET_AN_ATTRIBUTE.with(|flag| flag.get());
    }
    // UNTESTED ON WINDOWS: no gate compiles or runs this branch (the crate does not build for Windows; README, Requirements).
    #[cfg(not(test))]
    {
        return false;
    }
}

/// What:
///  What the file at `destination` carries that its replacement must keep,
///  or nothing when the copy is no longer the one the inspection read.
/// Why:
///  A replacement gets the original's permission bits,
///  owner,
///  group and extended attributes,
///  or it is not installed at all;
///  a copy that moved since the inspection is kept rather than read again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function keptOfDestination(destination, identity): Kept | undefined;
/// ```
fn kept_of_destination(
    destination: &Path,
    identity: &WorktreeFileIdentity,
) -> Result<Option<Kept>, std::io::Error> {
    let described: std::fs::Metadata = match std::fs::symlink_metadata(destination) {
        Ok(found) => found,
        // A copy already gone is the conflict the last look reports; the prepared file still tries the directory so a missing one fails as before.
        Err(error) if is_conflict_error(&error) => {
            return Ok(Some(Kept {
                mode: identity.mode,
                uid: identity.uid,
                gid: identity.gid,
                attributes: Vec::new(),
            }));
        }
        Err(error) => return Err(error),
    };
    // What: Whether the name still holds the plain single-name file the inspection identified.
    // Why:  A copy that changed before the replacement was prepared is kept without preparing one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!plain(described) || identityOf(described) !== identity) return undefined;
    // ```
    if !described.file_type().is_file()
        || crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_completion_file_inspection::link_count(&described)
            != 1
        || crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_completion_file_inspection::identity_of(&described)
            != *identity
    {
        return Ok(None);
    }
    // What: The permission bits and owner the replacement starts with, before the attributes go on.
    // Why:  `Kept::of` keeps every mode bit including the special ones and both account numbers.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const kept = Kept.of(described);
    // ```
    let mut kept: Kept = Kept::of(&described);
    // What: Every extended attribute the original lists,
    // including its access-control list where the system stores one as an attribute.
    // Why:  Attribute data exists in no commit, so a replacement must carry exactly the original's or stay uninstalled.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // kept.attributes = attributesOf(destination);
    // ```
    match attributes_of(destination, "reading the worktree file's extended attributes") {
        Ok(found) => kept.attributes = found,
        Err(detail) => {
            debug(
                "replaceWorktreeFile",
                format!(
                    "the worktree copy of {} was kept because its attributes could not be read: {detail}",
                    destination.display()
                )
                .as_str(),
            );
            return Ok(None);
        }
    }
    // What: A control's impossible attribute, from a namespace no account may set.
    // Why:  Carrying it makes `write_new` refuse the replacement, which is the state the account meets when a real attribute may not be set.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (testFlag) kept.attributes.push({ name: 'bogus.never', value: 'x' });
    // ```
    if account_cannot_set_an_attribute() {
        use crate::running_every_check_in_order::the_built_in_policies::direct_fix_install_attributes::Attribute;
        kept.attributes.push(Attribute {
            name: b"bogus.never".to_vec(),
            value: b"x".to_vec(),
        });
    }
    return Ok(Some(kept));
}

/// What:
///  Whether the file now at `prepared` is the unchanged copy the inspection read,
///  its bytes,
///  permission bits,
///  owner,
///  group and extended attributes included.
/// Why:
///  The exchange put the replacement at the destination,
///  and the file it displaced is read here to tell an untouched original from an editor's save;
///  a rename updates the change time,
///  so the check compares the modification time and never the change time the exchange itself set.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function displacedIsTheCheckedFile(prepared, identity, kept, original): boolean;
/// ```
fn displaced_is_the_checked_file(
    prepared: &Path,
    identity: &WorktreeFileIdentity,
    kept: &Kept,
    original: Option<&[u8]>,
) -> bool {
    let Ok(described) = std::fs::symlink_metadata(prepared) else {
        return false;
    };
    if !described.file_type().is_file()
        || crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_completion_file_inspection::link_count(&described)
            != 1
    {
        return false;
    }
    // What: The fields the exchange can change, compared with the inspection's record.
    // Why:  A new inode, size, mode, owner or group means an editor replaced or changed the copy.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const now = identityOf(described); if (now.device !== identity.device || now.inode !== identity.inode || now.modified !== identity.modified || now.size !== identity.size || now.mode !== identity.mode || now.uid !== identity.uid || now.gid !== identity.gid) return false;
    // ```
    let now: WorktreeFileIdentity =
        crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_completion_file_inspection::identity_of(&described);
    if now.device != identity.device
        || now.inode != identity.inode
        || now.modified != identity.modified
        || now.size != identity.size
        || now.mode != identity.mode
        || now.uid != identity.uid
        || now.gid != identity.gid
    {
        return false;
    }
    // What: What the displaced file carries outside its bytes, compared with the original's list.
    // Why:  An attribute or access-control list changed at the seam is the person's work too.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const actual = Kept.of(described); actual.attributes = attributesOf(prepared); if (!actual.sameAs(kept)) return false;
    // ```
    let mut actual: Kept = Kept::of(&described);
    match attributes_of(prepared, "reading the displaced worktree file's extended attributes") {
        Ok(found) => actual.attributes = found,
        Err(_detail) => return false,
    }
    if !actual.same_as(kept) {
        return false;
    }
    // What: Whether the displaced bytes are the exact input the inspection read.
    // Why:  The check catches a same-size write whose time the filesystem kept coarse.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (original !== undefined && !equal(readFileSync(prepared), original)) return false;
    // ```
    if let Some(expected) = original {
        let Ok(found) = std::fs::read(prepared) else {
            return false;
        };
        if found.as_slice() != expected {
            return false;
        }
    }
    return true;
}

/// What:
///  Whether the file now at `prepared` still holds exactly the replacement this call wrote.
/// Why:
///  After an exchange back,
///  a write through the destination path may have reached the replacement;
///  such bytes are kept rather than removed with the temporary name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function preparedIsOurReplacement(prepared, bytes, kept): boolean;
/// ```
fn prepared_is_our_replacement(
    prepared: &Path,
    bytes: &[u8],
    kept: &Kept,
) -> bool {
    let Ok(described) = std::fs::symlink_metadata(prepared) else {
        return false;
    };
    if !described.file_type().is_file() {
        return false;
    }
    let mut actual: Kept = Kept::of(&described);
    match attributes_of(prepared, "reading the exchanged replacement's extended attributes") {
        Ok(found) => actual.attributes = found,
        Err(_detail) => return false,
    }
    if !actual.same_as(kept) {
        return false;
    }
    let Ok(found) = std::fs::read(prepared) else {
        return false;
    };
    return found.as_slice() == bytes;
}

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
///  `replace_worktree_file` with the exact original bytes the inspection matched,
///  when its caller has them.
/// Why:
///  The install reads the copy once in its inspection,
///  so the post-exchange check compares those bytes without opening the copy a second time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function replaceWorktreeFileWithOriginal(destination, bytes, identity, original): boolean;
/// ```
fn replace_worktree_file_with_original(
    destination: &Path,
    bytes: &[u8],
    identity: &WorktreeFileIdentity,
    original: Option<&[u8]>,
) -> Result<bool, RecoveryError> {
    let unique: String = match random_uuid() {
        Ok(id) => id,
        Err(error) => return Err(RecoveryError(error.0)),
    };
    let directory: &Path = destination.parent().unwrap_or(destination);
    let prepared: PathBuf = directory.join(format!(".cli-git-added-{unique}"));
    let outcome: Result<bool, RecoveryError> = replace_through(
        prepared.as_path(),
        destination,
        bytes,
        identity,
        original,
    );
    match &outcome {
        // The replacement steps removed their own temporary file, or deliberately left one holding later bytes.
        Ok(_) => {}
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
///   `replace_worktree_file` prepares a copy carrying what the original had,
///  exchanges the two names,
///  and judges what came out before deciding whether the replacement stays.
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
    original: Option<&[u8]>,
) -> Result<bool, RecoveryError> {
    // What: What the destination carries that the replacement must keep.
    // Why:  An attribute, owner or mode this process cannot keep keeps the copy as it is.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const kept = keptOfDestination(destination, identity); if (kept === undefined) return false;
    // ```
    let kept: Kept = match kept_of_destination(destination, identity) {
        Ok(Some(found)) => found,
        Ok(None) => return Ok(false),
        Err(error) => {
            return Err(io_failure(
                "reading the worktree file",
                destination,
                &error,
            ));
        }
    };
    // What: Write the replacement with the original's mode, owner, group and extended attributes.
    // Why:  A missing directory is the failure the old write reported, while an attribute or owner this account cannot keep leaves the copy untouched.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // try { writeNew(prepared, bytes, kept) } catch (e) { if (e is io-not-found) throw; remove(prepared); return false; }
    // ```
    match write_new(prepared, bytes, &kept) {
        Ok(()) => {}
        Err(WriteFailure::Io(error))
            if error.kind() == std::io::ErrorKind::NotFound =>
        {
            return Err(io_failure(
                "preparing the worktree replacement",
                prepared,
                &error,
            ));
        }
        Err(failure) => {
            let _ = std::fs::remove_file(prepared);
            debug(
                "replaceWorktreeFile",
                format!(
                    "the worktree copy of {} was kept because its replacement could not keep what it had: {failure}",
                    destination.display()
                )
                .as_str(),
            );
            return Ok(false);
        }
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
            let _ = std::fs::remove_file(prepared);
            return Err(io_failure(
                "checking the worktree file",
                destination,
                &error,
            ));
        }
    };
    if !unchanged {
        let _ = std::fs::remove_file(prepared);
        return Ok(false);
    }
    between_last_look_and_exchange(destination);
    // What: Swap the replacement and the copy in one step, so neither name is ever missing.
    // Why:  A rename would drop an edit saved between the last look and the replacement.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (filesystemRefusesExchange() || !exchange(prepared, destination)) { remove(prepared); return false; }
    // ```
    let exchanged: bool = !filesystem_refuses_exchange()
        && match exchange(prepared, destination) {
            Ok(()) => true,
            Err(error) => {
                debug(
                    "replaceWorktreeFile",
                    format!(
                        "the worktree copy of {} was kept because its filesystem would not exchange names: {error}",
                        destination.display()
                    )
                    .as_str(),
                );
                false
            }
        };
    if !exchanged {
        let _ = std::fs::remove_file(prepared);
        return Ok(false);
    }
    // What: Whether the file the exchange displaced is the exact one the inspection read.
    // Why:  An editor's save between the last look and the exchange now sits at `prepared`, where it can be put back untouched.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (displacedIsTheCheckedFile(prepared, identity, kept, original)) { remove(prepared); return true; }
    // ```
    if displaced_is_the_checked_file(prepared, identity, &kept, original) {
        let _ = std::fs::remove_file(prepared);
        return Ok(true);
    }
    // What: Put back the copy the exchange displaced, because it is not the file that was checked.
    // Why:  The exchange is atomic, so the person's newer copy returns under the destination name without a missing instant.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!exchange(prepared, destination)) { warn(keptPreparedPath); return false; }
    // ```
    if let Err(error) = exchange(prepared, destination) {
        warn(
            "replaceWorktreeFile",
            format!(
                "the worktree copy of {} was kept, and what it displaced stays at {} because putting it back failed: {error}",
                destination.display(),
                prepared.display()
            )
            .as_str(),
        );
        return Ok(false);
    }
    // What: Remove the exchanged temporary only when it still holds exactly this call's replacement.
    // Why:  A write through the path during the exchange could have changed it, and those bytes are kept rather than deleted.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (preparedIsOurReplacement(prepared, bytes, kept)) remove(prepared); else warn(prepared);
    // ```
    if prepared_is_our_replacement(prepared, bytes, &kept) {
        let _ = std::fs::remove_file(prepared);
    } else {
        debug(
            "replaceWorktreeFile",
            format!(
                "bytes written through the worktree path of {} during its exchange were kept at {}",
                destination.display(),
                prepared.display()
            )
            .as_str(),
        );
    }
    return Ok(false);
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
