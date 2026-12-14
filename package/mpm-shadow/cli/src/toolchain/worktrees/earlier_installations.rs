//! Interoperation with a previous installation that can still clean a shared tool store.
//! The native plan is always authoritative.
//! Older programs only need to read the lock.

/// Inspect the link itself,
/// including when its target has temporarily disappeared.
use std::fs;
/// A relative symlink follows each atomic replacement of the current lock.
use std::os::unix::fs::symlink;
/// Names of lockfiles and records.
use std::path::{Path, PathBuf};
/// Present a filename on one line.
use crate::a_path_in_a_printed_line::shown_in_a_sentence;
/// A failure to expose the active pins must be visible to the caller.
use super::super::error::ToolchainError;
/// Current layout and shared tool roots.
use super::super::scope::{LOCK_FILE_NAME, Scope};
/// Read each account record with its own format checks.
use super::the_locks_this_tool_has_read::{TheLocksThisToolHasRead, read_apart, the_file_in};

/// Only this private migration path uses the former filename.
pub(super) const EARLIER_LOCK: &str = "toolchain.lock.json";

/// Only definite absence means earlier entries can be skipped.
/// A link made by this module is already covered by the native path.
pub(super) fn previous_lock(lock: &Path) -> Option<PathBuf> {
    let previous = lock.with_file_name(EARLIER_LOCK);
    if matches!(previous.symlink_metadata(), Err(error) if error.kind() == std::io::ErrorKind::NotFound) {
        return None;
    }
    return (!fs::read_link(&previous).is_ok_and(|target| return target == Path::new(LOCK_FILE_NAME))).then_some(previous);
}

/// Installations from before the rename discover siblings only by their original filename.
/// Without this link an older cleanup can remove versions used by a newer checkout.
/// Leave independent earlier locks and plans alone.
/// A fresh account needs no compatibility link.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// if (oldInstallerPresent) await symlink('chromapm.lock.json', previousName);
/// ```
pub(super) fn share_lock_if_needed(scope: &Scope) -> Result<(), ToolchainError> {
    if ![&scope.toolchain_root, &scope.other_toolchain_root].iter()
        .any(|root| return root.join("mpm-shadow/current/mpm-shadow").is_file()) {
        return Ok(());
    }
    let target = scope.lock_file.with_file_name(EARLIER_LOCK);
    if scope.root.join("toolchain.plan.jsonc").symlink_metadata().is_ok() {
        return Ok(());
    }
    return match symlink(LOCK_FILE_NAME, &target) {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => Ok(()),
        Err(error) => Err(ToolchainError::failure(format!(
            "cannot make this lock visible to earlier cleanup at {}: {error}",
            shown_in_a_sentence(&target)
        ))),
    };
}

/// An earlier checkout may first run after a native one.
/// Never forget either account record.
/// An unreadable list still prevents deletion.
pub(super) fn account_history(folder: &Path) -> TheLocksThisToolHasRead {
    let current = read_apart(Some(&the_file_in(folder)));
    let alternate = if folder.ends_with("mpm-shadow") { "chromapm" } else { "mpm-shadow" };
    let other = read_apart(Some(&the_file_in(&folder.with_file_name(alternate))));
    return match (current, other) {
        (TheLocksThisToolHasRead::Names(mut names), TheLocksThisToolHasRead::Names(earlier)) => {
            names.extend(earlier);
            TheLocksThisToolHasRead::Names(names)
        }
        (TheLocksThisToolHasRead::CouldNotBeRead(why), _) | (_, TheLocksThisToolHasRead::CouldNotBeRead(why)) => TheLocksThisToolHasRead::CouldNotBeRead(why),
    };
}
