//! What:
//!  The unit files an earlier release of this wrapper left on a machine:
//! the folder a release's runtime units stand in,
//! the names the single service every worktree shared was called by,
//! the words that mark a unit file as this wrapper's own,
//! and the two steps a sweep needs,
//! reading whether a file carries a marker and removing one it owns.
//! Why:
//!  A release that wrote unit files is gone from this one,
//!  and its files are what a machine that upgraded still holds:
//!  the runtime units of an instance,
//!  the single socket and service unit every worktree shared until one service per worktree,
//!  and the texts an earlier release installed in the person's own unit folder.
//!  Only a file that carries a marker of this wrapper's units is this program's to stop or remove,
//!  so a file something else wrote under the same name is left alone and reported
//!  (`service_server_earlier_release_units.rs`).
//!  Nothing here writes a unit file: the layer that did is deleted
//!  (`doc/decision/cli-git-commit-service-needs-no-service-manager-owner-answers-2026-11-12.md`,
//!  `:134` to `:143`).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! runtimeUnitDir(runtimeDir) // join(runtimeDir, 'systemd', 'user')
//! carriesOwnMarker(text); isOwnUnitFile(path); removeSettled(path)
//! ```

use crate::service_messages::ClientFailure;
use std::path::{
    Path,
    PathBuf,
};

/// File name of the socket unit of the single service every worktree shared until one service per worktree.
pub const LEGACY_SOCKET_UNIT_NAME: &str = "cli-git.socket";

/// File name of the service unit of the single service every worktree shared until one service per worktree.
pub const LEGACY_SERVICE_UNIT_NAME: &str = "cli-git.service";

/// The words that mark a unit file as written by this wrapper:
/// the marker its units carry now,
/// and the descriptions the units of earlier releases carried.
pub const OWN_MARKERS: &[&str] = &[
    "(monochromatic-git-policy-cli-unit)",
    "(cli-git-unit)",
    "Description=Commit service socket for the git wrapper",
    "Description=Commit service for the git wrapper",
];

/// What:
///  `fn runtime_unit_dir(runtime_dir: &Path) -> PathBuf` is the folder a release's per-user unit files stand in,
///  below the runtime directory the session gives the account.
/// Why:
///  the manager reads the units of one account from that one folder,
///  and an earlier release's files are found and removed there,
///  so the shape of the path is named once rather than spelled at each reader.
///  The siblings a reader might expect are `~/.config/systemd/user` and `/etc/systemd/user`,
///  which this program never writes and only reads to find an earlier release's files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const runtimeUnitDir = (runtimeDir: string) => join(runtimeDir, 'systemd', 'user');
/// ```
pub fn runtime_unit_dir(runtime_dir: &Path) -> PathBuf {
    // What: the two folder names a runtime unit stands under, joined onto the runtime directory.
    // Why:  the manager's own search path names them, and no caller composes a different path.
    return runtime_dir.join("systemd").join("user");
}

/// What:
///  Whether the text of a unit file carries one of the markers of this wrapper's units.
/// Why:
///  only a file with a marker is this program's to stop or remove,
///  so a unit of the same name that something else wrote is left alone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const carriesOwnMarker = (text: string) => OWN_MARKERS.some((marker) => text.includes(marker));
/// ```
pub(crate) fn carries_own_marker(text: &str) -> bool {
    for marker in OWN_MARKERS {
        if text.contains(marker) {
            return true;
        }
    }
    return false;
}

/// What:
///  Whether the file at `path` is a unit file this wrapper wrote, read from its text.
/// Why:
///  a sweep removes a file of one of this program's unit names only when the file is its own,
///  and a file that cannot be read is not this program's to remove.
pub(crate) fn is_own_unit_file(path: &Path) -> bool {
    // What: the file's text, or the answer "not ours" for a file that is not readable.
    // Why:  a name that cannot be read proves no marker, so a sweep leaves it and says so elsewhere.
    return match std::fs::read_to_string(path) {
        Ok(text) => carries_own_marker(text.as_str()),
        Err(_unreadable) => false,
    };
}

/// What:
///  Removes a unit file whose ownership was just checked;
/// a file that is gone by now is a removal someone else finished.
/// Why:
///  two commands can sweep the same instance at once,
///  so both read the same owned file and both remove it:
///  the second one's removal finds nothing,
///  and the cleanup it wanted is done.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await rm(path, { force: true }) // other failures throw
/// ```
pub(crate) fn remove_settled(path: &Path) -> Result<(), ClientFailure> {
    // What: the removal, the state "already gone" as success, and every other error handed up.
    // Why:  a refusal a person has to read keeps its own error, and a file someone else removed is no refusal.
    return match std::fs::remove_file(path) {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(ClientFailure::CouldNotStart(format!(
            "{} cannot be removed: {error}",
            path.display()
        ))),
    };
}

/// What:
///  The ending of the record of the unit texts the manager was last told about one instance,
///  which an earlier release wrote inside the notes folder of the runtime unit directory.
/// Why:
///  the record is a file of that release's,
///  and the sweep of a removed worktree removes it with the note and the socket file it stands beside,
///  so the name has to be known without the writer that made it.
pub const LOADED_TEXTS_ENDING: &str = ".units-the-manager-read";

/// What:
///  `fn forget_loaded_unit_texts(runtime_dir, instance)` removes the record an earlier release left
///  of the unit texts the manager was told about `instance`.
/// Why:
///  a worktree that is gone never comes back at that Git directory,
///  so nothing asks the manager about that instance again,
///  and a record of what it read is a file of an instance no command serves.
///  A record that is not there is no error:
///  no release since this one writes one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await rm(join(runtimeUnitDir(runtimeDir), NOTES_FOLDER, instance + LOADED_TEXTS_ENDING), { force: true });
/// ```
pub(crate) fn forget_loaded_unit_texts(
    runtime_dir: &Path,
    instance: &str,
) {
    // What: the one path the earlier release's record stands at, removed if it is there.
    // Why:  the removal is the cleanup, and its own answer is nothing a caller reads.
    let _removed = std::fs::remove_file(record_path(runtime_dir, instance));
}

/// What:
///  Where the record of one instance stands, inside the notes folder of the runtime unit directory.
/// Why:
///  the notes folder is the one place in the unit directory where a file the manager never reads may stand,
///  and this keeps the record out of the manager's unit search.
fn record_path(
    runtime_dir: &Path,
    instance: &str,
) -> PathBuf {
    return runtime_unit_dir(runtime_dir)
        .join(crate::service_files_of_a_stopped_instance::NOTES_FOLDER)
        .join(format!("{instance}{LOADED_TEXTS_ENDING}"));
}
