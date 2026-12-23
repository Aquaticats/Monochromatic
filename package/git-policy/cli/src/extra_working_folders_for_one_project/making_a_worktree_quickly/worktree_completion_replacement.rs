//! What:
//!  The replacement steps for one prepared worktree copy:
//!  writing it beside the original,
//!  exchanging the two names,
//!  and judging what the exchange displaced before anything is removed.
//! Why:
//!   `replace_worktree_file` prepares a copy carrying everything the original had,
//!  swaps it with the original in one step so no name is ever missing,
//!  puts the person's newer copy back when the displaced file is not the one that was checked,
//!  and removes the temporary only while it still holds this call's own replacement bytes.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const installed = replaceWorktreeFileWithOriginal(destination, bytes, identity, original);
//! ```

/// Diagnostics.
use crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::debug_and_warning_lines_on_standard_error::{
    debug,
    warn,
};
/// Unique temporary names.
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::random_names::random_uuid;
/// The fail-closed recovery failure.
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::why_a_file_step_failed::{
    RecoveryError,
    io_failure,
};
/// The file's state that a replacement must keep,
/// the checks that judge what the exchange displaced,
/// and the control seams of the exchange.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { betweenLastLookAndExchange, displacedIsTheCheckedFile, filesystemRefusesExchange, keptOfDestination, preparedIsOurReplacement } from './worktree_completion_replacement_state';
/// ```
use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_completion_replacement_state::{
    between_last_look_and_exchange,
    displaced_is_the_checked_file,
    filesystem_refuses_exchange,
    kept_of_destination,
    prepared_is_our_replacement,
};
/// The file's complete permission bits,
/// owner,
/// group and extended attributes,
/// the write that gives a replacement all of them,
/// and the one-step exchange of two names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Kept, WriteFailure, exchange, writeNew } from './direct_fix_install_writes';
/// ```
use crate::running_every_check_in_order::the_built_in_policies::direct_fix_install_writes::{
    Kept,
    WriteFailure,
    exchange,
    write_new,
};
/// The identity fields of an inspected worktree copy.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { WorktreeFileIdentity } from './worktree_completion_file_inspection';
/// ```
use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_completion_file_inspection::WorktreeFileIdentity;
/// The check before the exchange,
/// which asks only the copy's identity.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { identityUnchanged } from './worktree_completion_file_inspection';
/// ```
use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_completion_file_inspection::identity_unchanged;
/// Whether an error means the worktree changed under the call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { isConflictError } from './worktree_completion_file_inspection';
/// ```
use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_completion_file_inspection::is_conflict_error;
/// `Path`/`PathBuf` are borrowed/owned filesystem paths.
use std::path::{
    Path,
    PathBuf,
};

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
pub(crate) fn replace_worktree_file_with_original(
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
