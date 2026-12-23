//! What:
//!  The wrapper snapshot folder the slot-state guest run pushes into the guest.
//! Why:
//!  The TypeScript driver replaces `<logDir>/snapshot`,
//!  copies every crate entry the container gate builds from,
//!  and hands the folder to `tar`.
//!  The shared snapshot entry list is reused,
//!  while this crate owns the copy because the shared copy helper is private
//!  and the shared push helper cannot place the shared-folder step between tar and push.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! await rm(context, { recursive: true, force: true });
//! await mkdir(context, { recursive: true, mode: FOLDER_MODE });
//! await copyWrapperSnapshot({ context });
//! ```

/// Import the driver's typed error record.
/// What:
///     `CheckGuestSlotMoveError` holds a shared-helper refusal or a snapshot verification error,
/// keeping the original class name beside the sentence.
/// Why:
///     The snapshot copy answers it for a refused folder operation or an entry count it could not copy.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { CheckGuestSlotMoveError } from './check-guest-slot-move-error.ts';
/// ```
use crate::check_guest_slot_move_error::CheckGuestSlotMoveError;
/// Import the shared wrapper snapshot entry list.
/// What:
///     `wrapper_snapshot_entries(packageRoot, context)` answers each source-and-destination pair the container gate
///     copies.
/// Why:
///     `prepare_wrapper_snapshot` copies exactly that list,
///     so the guest sees the same sources the container gate builds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { wrapperSnapshotEntries } from './fuzz-options-snapshot.ts';
/// ```
use git_policy_cli_container_tests::fuzz_options_snapshot::wrapper_snapshot_entries;
/// Import the mode bits the snapshot folder is created with.
/// What:
///     `FOLDER_MODE` is the permission mode for folders the driver makes,
///     readable only by their owner.
/// Why:
///     The snapshot folder is created and chmodded with that mode.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// mkdir(context, { recursive: true, mode: 0o700 });
/// ```
use git_policy_cli_container_tests::guest_options_bounds::FOLDER_MODE;
/// Import the POSIX path joiner.
/// What:
///     `join_posix` joins path words with forward slashes for a path the guest or a POSIX log path reads.
/// Why:
///     The snapshot folder path inside the log folder is joined that way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// join(logDir, 'snapshot');
/// ```
use git_policy_cli_container_tests::guest_script_host_paths::join_posix;
/// Import the snapshot verification error record.
/// What:
///     `NativeVerificationError` keeps the `NativeVerificationError` class name beside the sentence a refused snapshot
///     copy states.
/// Why:
///     `prepare_wrapper_snapshot` answers one naming how many entries failed to copy.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// throw new NativeVerificationError(`Copying ${failedEntries} snapshot entries into ${contextText} failed.`);
/// ```
use git_policy_cli_container_tests::remote_prepare_verification_error::NativeVerificationError;
/// Import the filesystem calls the snapshot copy reads and makes.
/// What:
///     `Permissions` holds mode bits;
///     `copy` copies a file,
///     `create_dir_all` makes the folder,
///     `read_dir` lists entries,
///     `read_link` reads a symlink's target,
///     `remove_dir_all` and `remove_file` remove an old snapshot,
///     `set_permissions` applies a mode and `symlink_metadata` inspects a path without following it.
/// Why:
///     The snapshot copy replaces the folder and copies files,
///     folders and symlinks through these calls.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { copyFile, lstat, mkdir, readdir, readlink, rm, symlink, chmod } from 'node:fs/promises';
/// ```
use std::fs::{
    Permissions,
    copy,
    create_dir_all,
    read_dir,
    read_link,
    remove_dir_all,
    remove_file,
    set_permissions,
    symlink_metadata,
};
/// Import the Unix extension trait that states a permission's mode bits.
/// What:
///     `PermissionsExt` is the trait whose `from_mode` builds a `Permissions` from mode bits.
/// Why:
///     The snapshot folder and its copied folders are chmodded through it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// chmod(path, 0o700);
/// ```
use std::os::unix::fs::PermissionsExt;
/// Import the borrowed path type.
/// What:
///     `Path` is a borrowed filesystem path.
/// Why:
///     Every snapshot helper takes and joins borrowed paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { PathLike } from 'node:fs';
/// ```
use std::path::Path;

/// What:
///  Remove an old snapshot file,
///  symlink or folder,
///  ignoring an absent path.
/// Why:
///  `rm --recursive --force` removes whichever shape stands at the context path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await rm(context, { recursive: true, force: true });
/// ```
fn remove_old_snapshot(context: &Path) -> Result<(), CheckGuestSlotMoveError> {
    let metadata = match symlink_metadata(context) {
        Ok(found) => found,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(()),
        Err(error) => return Err(CheckGuestSlotMoveError::plain(error.to_string())),
    };
    let removed = if metadata.is_dir() {
        remove_dir_all(context)
    } else {
        remove_file(context)
    };
    return match removed {
        Ok(()) => Ok(()),
        Err(error) => Err(CheckGuestSlotMoveError::plain(error.to_string())),
    };
}

/// What:
///  Copy one file,
///  directory tree or verbatim symlink into the snapshot.
/// Why:
///  Node's `cp` with `verbatimSymlinks` keeps a relative link target relative inside the copy
///  and preserves the source's contents and permission bits.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await cp(from, to, { recursive: true, verbatimSymlinks: true });
/// ```
fn copy_entry(source: &Path, destination: &Path) -> Result<(), CheckGuestSlotMoveError> {
    let metadata = match symlink_metadata(source) {
        Ok(found) => found,
        Err(error) => return Err(CheckGuestSlotMoveError::plain(error.to_string())),
    };
    if metadata.file_type().is_symlink() {
        let target = match read_link(source) {
            Ok(found) => found,
            Err(error) => return Err(CheckGuestSlotMoveError::plain(error.to_string())),
        };
        if let Some(parent) = destination.parent()
            && let Err(error) = create_dir_all(parent)
        {
            return Err(CheckGuestSlotMoveError::plain(error.to_string()));
        }
        if let Err(error) = std::os::unix::fs::symlink(&target, destination) {
            return Err(CheckGuestSlotMoveError::plain(error.to_string()));
        }
        return Ok(());
    }
    if metadata.is_dir() {
        if let Err(error) = create_dir_all(destination) {
            return Err(CheckGuestSlotMoveError::plain(error.to_string()));
        }
        let entries = match read_dir(source) {
            Ok(found) => found,
            Err(error) => return Err(CheckGuestSlotMoveError::plain(error.to_string())),
        };
        for entry in entries {
            let child = match entry {
                Ok(child) => child,
                Err(error) => return Err(CheckGuestSlotMoveError::plain(error.to_string())),
            };
            let from: std::path::PathBuf = source.join(child.file_name());
            let to: std::path::PathBuf = destination.join(child.file_name());
            copy_entry(from.as_path(), to.as_path())?;
        }
        if let Err(error) = set_permissions(destination, metadata.permissions()) {
            return Err(CheckGuestSlotMoveError::plain(error.to_string()));
        }
        return Ok(());
    }
    if let Some(parent) = destination.parent()
        && let Err(error) = create_dir_all(parent)
    {
        return Err(CheckGuestSlotMoveError::plain(error.to_string()));
    }
    if let Err(error) = copy(source, destination) {
        return Err(CheckGuestSlotMoveError::plain(error.to_string()));
    }
    if let Err(error) = set_permissions(destination, metadata.permissions()) {
        return Err(CheckGuestSlotMoveError::plain(error.to_string()));
    }
    return Ok(());
}

/// What:
///  Replace one log folder's snapshot context with the wrapper's shared crate entries.
/// Why:
///  The archive the guest builds from must hold every path crate the wrapper links
///  and keep the repository layout so relative path dependencies resolve.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const context = join(chosen.logDir, 'snapshot');
/// await rm(context, { recursive: true, force: true });
/// await mkdir(context, { recursive: true, mode: FOLDER_MODE });
/// await copyWrapperSnapshot({ context });
/// ```
pub fn prepare_wrapper_snapshot(
    package_root: &Path,
    log_dir: &str,
) -> Result<String, CheckGuestSlotMoveError> {
    let context_text: String = join_posix(&[
        log_dir.to_owned(),
        String::from("snapshot"),
    ]);
    let context: &Path = Path::new(context_text.as_str());
    remove_old_snapshot(context)?;
    if let Err(error) = create_dir_all(context) {
        return Err(CheckGuestSlotMoveError::plain(error.to_string()));
    }
    if let Err(error) = set_permissions(context, Permissions::from_mode(FOLDER_MODE)) {
        return Err(CheckGuestSlotMoveError::plain(error.to_string()));
    }
    let entries = wrapper_snapshot_entries(package_root, context);
    let mut failed_entries: usize = 0;
    for entry in entries {
        if copy_entry(entry.from.as_path(), entry.to.as_path()).is_err() {
            failed_entries = failed_entries.saturating_add(1);
        }
    }
    if failed_entries > 0 {
        return Err(CheckGuestSlotMoveError::from(NativeVerificationError::new(
            format!("Copying {failed_entries} snapshot entries into {context_text} failed."),
        )));
    }
    return Ok(context_text);
}
