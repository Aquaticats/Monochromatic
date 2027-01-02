//! What:
//!  The worktree archive a rented machine receives when its remote cannot be fetched.
//! Why:
//!  The function lists the same wrapper,
//!  repository root and sidecar entries the container gate copies,
//!  writes their relative names with owner-only mode and pushes the archive into the machine's shared folder.
//!  Captured from `package/git-policy/cli/bin/native-rented-machine-worktree-snapshot.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // pushTheWorktreeSnapshot({ chosen, root })
//! ```

/// What:
///  `SnapshotEntry` is one source and destination pair.
/// Why:
///  The push takes a list of them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type SnapshotEntry = { from: string; to: string };
/// ```
use crate::fuzz_options_inputs::SnapshotEntry;
/// What:
/// imports crate::fuzz_options_paths::path_text.
/// Why:
/// the module keeps each helper it reads named at its boundary.
use crate::fuzz_options_paths::path_text;
/// What:
/// imports git_policy_rented_try::guest_script_backend_words::GuestScriptBackendWords.
/// Why:
/// the module keeps each helper it reads named at its boundary.
use git_policy_rented_try::guest_script_backend_words::GuestScriptBackendWords;
/// What:
/// imports crate::guest_script_chosen_run::GuestChosen.
/// Why:
/// the module keeps each helper it reads named at its boundary.
use crate::guest_script_chosen_run::GuestChosen;
/// What:
/// imports crate::release_smoke_paths::resolve_path.
/// Why:
/// the module keeps each helper it reads named at its boundary.
use crate::release_smoke_paths::resolve_path;
/// What:
/// imports SNAPSHOT_ARCHIVE,
/// rented_snapshot_entries,
/// snapshot_entry_names,
/// snapshot_tar_wo.
/// Why:
/// the module keeps each helper it reads named at its boundary.
use crate::remote_prepare_snapshot_entries::{
    SNAPSHOT_ARCHIVE,
    rented_snapshot_entries,
    snapshot_entry_names,
    snapshot_tar_words_of,
};
/// What:
/// imports RealSnapshotHostCommands,
/// SnapshotHostCommands,
/// SnapshotPushError,
/// write_snapsho.
/// Why:
/// the module keeps each helper it reads named at its boundary.
use crate::remote_prepare_snapshot_host::{
    RealSnapshotHostCommands,
    SnapshotHostCommands,
    SnapshotPushError,
    write_snapshot_list,
};
/// What:
/// imports std::path::Path.
/// Why:
/// the module keeps each helper it reads named at its boundary.
use std::path::Path;
/// What:
/// imports std::path::PathBuf.
/// Why:
/// the module keeps each helper it reads named at its boundary.
use std::path::PathBuf;

/// What:
///  `SNAPSHOT_LIST` is the host file holding the worktree-relative snapshot names.
/// Why:
///  tar reads one name per line from this file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SNAPSHOT_LIST = 'snapshot-files.txt';
/// ```
const SNAPSHOT_LIST: &str = "snapshot-files.txt";

/// What:
///  `snapshot_path_in_log` resolves one snapshot file inside a chosen log folder.
/// Why:
///  The archive and list paths follow Node's path.resolve against the log folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// resolve(chosen.logDir, name);
/// ```
fn snapshot_path_in_log(
    chosen: &GuestChosen,
    name: &str,
) -> Result<String, SnapshotPushError> {
    let path: PathBuf = match resolve_path(Path::new(chosen.log_dir.as_str()).join(name).as_path())
    {
        Ok(resolved) => resolved,
        Err(error) => {
            return Err(SnapshotPushError::Io {
                message: error.to_string(),
            });
        }
    };
    return Ok(path_text(path.as_path()));
}

/// What:
///  `push_the_worktree_snapshot_with` writes the list and pushes the archive through an injected runner.
/// Why:
///  Tests record tar and mvm argument arrays and create their logs while the real file write is measured.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function pushTheWorktreeSnapshot({ chosen, root }): Promise<void>
/// ```
pub fn push_the_worktree_snapshot_with(
    chosen: &GuestChosen,
    root: &Path,
    backend: &GuestScriptBackendWords,
    hosts: &mut dyn SnapshotHostCommands,
) -> Result<(), SnapshotPushError> {
    let entries = rented_snapshot_entries(root).map_err(|error| {
        return SnapshotPushError::Io {
            message: error.to_string(),
        };
    })?;
    return push_the_snapshot_entries_with(chosen, root, backend, hosts, entries.as_slice());
}

/// What:
///  `push_the_snapshot_entries_with` lists,
///  packs and pushes the entries it is given.
///  `&[SnapshotEntry]` borrows a list of source and destination pairs.
/// Why:
///  A test replaying a recorded run hands in the entries the record holds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function pushTheSnapshotEntries({ chosen, root, entries }): Promise<void>
/// ```
pub fn push_the_snapshot_entries_with(
    chosen: &GuestChosen,
    root: &Path,
    backend: &GuestScriptBackendWords,
    hosts: &mut dyn SnapshotHostCommands,
    entries: &[SnapshotEntry],
) -> Result<(), SnapshotPushError> {
    let archive_path: String = snapshot_path_in_log(chosen, SNAPSHOT_ARCHIVE)?;
    let list_path: String = snapshot_path_in_log(chosen, SNAPSHOT_LIST)?;
    let names: Vec<String> = snapshot_entry_names(root, entries).map_err(|error| {
        return SnapshotPushError::RentedMachine {
            error,
        };
    })?;
    write_snapshot_list(Path::new(list_path.as_str()), names.as_slice())?;
    let tar_words: Vec<String> = snapshot_tar_words_of(
        archive_path.as_str(),
        list_path.as_str(),
        path_text(root).as_str(),
    );
    hosts
        .host_command(
            chosen,
            "tar",
            tar_words.as_slice(),
            "host-package.log",
            None,
        )
        .map_err(|refusal| {
            return SnapshotPushError::GuestScript {
                refusal,
            };
        })?;
    hosts
        .ensure_shared_folder(chosen, backend)
        .map_err(|refusal| {
            return SnapshotPushError::GuestScript {
                refusal,
            };
        })?;
    let mut push_words: Vec<String> = backend.mvm_argument_words.clone();
    push_words.push(String::from("push"));
    push_words.push(chosen.name.clone());
    push_words.push(archive_path);
    push_words.push(backend.push_destination_of(SNAPSHOT_ARCHIVE));
    hosts
        .host_command(chosen, "mvm", push_words.as_slice(), "guest-push.log", None)
        .map_err(|refusal| {
            return SnapshotPushError::GuestScript {
                refusal,
            };
        })?;
    return Ok(());
}

/// What:
///  `push_the_worktree_snapshot` pushes the worktree snapshot with the production host runner.
/// Why:
///  A rented machine's fallback route needs no injected seam.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await pushTheWorktreeSnapshot({ chosen, root });
/// ```
pub fn push_the_worktree_snapshot(
    chosen: &GuestChosen,
    root: &Path,
    backend: &GuestScriptBackendWords,
) -> Result<(), SnapshotPushError> {
    let mut hosts: RealSnapshotHostCommands = RealSnapshotHostCommands::new();
    return push_the_worktree_snapshot_with(chosen, root, backend, &mut hosts);
}
