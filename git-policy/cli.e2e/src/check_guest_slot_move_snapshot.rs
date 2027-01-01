//! What:
//!  The wrapper snapshot folder the slot-state guest run pushes into the guest.
//! Why:
//!  The TypeScript driver replaces `<logDir>/snapshot`,
//!  copies every crate entry the container gate builds from,
//!  and hands the folder to `tar`.
//!  The shared snapshot folder,
//!  copy and entry list are reused.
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
/// Import the shared snapshot folder step and wrapper snapshot copy.
/// What:
///     `prepare_snapshot_folder` replaces the folder with a fresh owner-only one;
///     `copy_wrapper_snapshot` copies the wrapper entry list with verbatim symlinks.
/// Why:
///     `prepare_wrapper_snapshot` reuses both shared steps.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { prepareSnapshotFolder, copyWrapperSnapshot } from './snapshot-helpers.ts';
/// ```
use git_policy_cli_container_tests::guest_execution_host_command::prepare_snapshot_folder;
/// Import the POSIX path joiner for the snapshot folder path.
/// What:
///     `join_posix` joins path words with forward slashes.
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
/// Import the shared wrapper snapshot copy.
/// What:
///     `copy_wrapper_snapshot` copies the wrapper entry list with verbatim relative links.
/// Why:
///     `prepare_wrapper_snapshot` copies the repository-shaped source tree with it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { copyWrapperSnapshot } from './native-wrapper-snapshot.ts';
/// ```
use git_policy_cli_container_tests::source_snapshot_wrapper::copy_wrapper_snapshot;
/// Import the borrowed path type.
/// What:
///     `Path` is a borrowed filesystem path.
/// Why:
///     The snapshot helper takes and joins borrowed paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { PathLike } from 'node:fs';
/// ```
use std::path::Path;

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
    let context_text: String = join_posix(&[log_dir.to_owned(), String::from("snapshot")]);
    let context: &Path = Path::new(context_text.as_str());
    prepare_snapshot_folder(context)?;
    if let Err(error) = copy_wrapper_snapshot(package_root, context, &[]) {
        return Err(CheckGuestSlotMoveError::from(NativeVerificationError::new(
            error.to_string(),
        )));
    }
    return Ok(context_text);
}
