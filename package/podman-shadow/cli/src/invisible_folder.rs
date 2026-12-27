//! What:
//! Checks whether the current folder stands on a mount that Podman's live pause process cannot see.
//! Why:
//! Rootless Podman joins the mount namespace of its pause process;
//! a worktree mounted after that process started exists in this process's namespace and not in Podman's
//! (`doc/troubleshooting/podman-cannot-see-a-zfs-worktree-mounted-after-its-pause-process-started.md`).
//! The shadow says so before Podman fails with a misleading error.
//! It goes on all the same,
//! because a container that does not use the folder works.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export type InvisibleFolderCheck = { procRoot: string; runtimeDir: string };
//! export function isInvisible(check: InvisibleFolderCheck, cwd: string): boolean // throws when mountinfo cannot be read
//! ```

/// Import the file-system module that reads `pause.pid`,
/// `mountinfo` and resolves the folder.
use std::fs;
/// Import the borrowed and owned path types.
use std::path::{
    Path,
    PathBuf,
};

/// Import the fixed names.
use crate::constants::{
    NAMESPACE_HANDLES_FILE,
    PAUSE_PID_FILE,
};
/// Import the mountinfo reader and the visibility comparison.
use crate::mountinfo::{
    MountEntry,
    folder_visible,
    parse_mountinfo,
};
/// Import the runtime folder layout helpers.
use crate::this_account::state_dir;

/// What the check reads of the computer.
#[derive(Clone, Debug)]
pub struct InvisibleFolderCheck {
    /// The folder holding process folders,
    /// `/proc` on Linux.
    pub proc_root: PathBuf,
    /// Podman's rootless runtime directory.
    pub runtime_dir: PathBuf,
}

/// What:
/// `fn pause_pid_of(check: &InvisibleFolderCheck) -> Result<Option<u32>, String>` answers the live pause process
/// number,
/// or `None` when there is no pause process to compare with.
/// Why:
/// Without a pause process the next Podman command starts a new one and sees today's mounts,
/// so there is nothing to warn about.
fn pause_pid_of(check: &InvisibleFolderCheck) -> Result<Option<u32>, String> {
    let state: PathBuf = state_dir(&check.runtime_dir);
    if fs::metadata(state.join(NAMESPACE_HANDLES_FILE)).is_ok() {
        return Ok(None);
    }
    let pause_file: PathBuf = state.join(PAUSE_PID_FILE);
    let text: String = match fs::read_to_string(&pause_file) {
        Ok(found) => found,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(error) => {
            return Err(format!(
                "{} could not be read: {error}",
                pause_file.display()
            ));
        }
    };
    let pid: u32 = match text.trim().parse::<u32>() {
        Ok(number) => number,
        Err(_) => return Ok(None),
    };
    let process: PathBuf = check.proc_root.join(pid.to_string());
    if fs::metadata(&process).is_err() {
        return Ok(None);
    }
    return Ok(Some(pid));
}

/// What:
/// `pub fn is_invisible(check: &InvisibleFolderCheck, cwd: &Path) -> Result<bool, String>` compares the mount that
/// covers `cwd` in this process with the pause process's mount list.
/// Why:
/// An unreadable `mountinfo` answers an error the caller can report;
/// a folder whose mount is absent from the pause process's list answers true.
pub fn is_invisible(
    check: &InvisibleFolderCheck,
    cwd: &Path,
) -> Result<bool, String> {
    let Some(pid) = pause_pid_of(check)? else {
        return Ok(false);
    };
    let pause_file: PathBuf = check.proc_root.join(pid.to_string()).join("mountinfo");
    let own_file: PathBuf = check.proc_root.join("self").join("mountinfo");
    let pause_text: String = fs::read_to_string(&pause_file)
        .map_err(|error| return format!("{} could not be read: {error}", pause_file.display()))?;
    let own_text: String = fs::read_to_string(&own_file)
        .map_err(|error| return format!("{} could not be read: {error}", own_file.display()))?;
    let resolved: PathBuf = fs::canonicalize(cwd)
        .map_err(|error| return format!("{} could not be resolved: {error}", cwd.display()))?;
    let own: Vec<MountEntry> = parse_mountinfo(&own_text);
    let pause: Vec<MountEntry> = parse_mountinfo(&pause_text);
    return match folder_visible(&own, &pause, &resolved) {
        Some(visible) => Ok(!visible),
        None => Ok(false),
    };
}
