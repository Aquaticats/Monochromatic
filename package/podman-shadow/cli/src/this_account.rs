//! What:
//! The facts about this account and its runtime folders that the quirks need:
//! the effective user id,
//! Podman's rootless state folder,
//! the containers run folder,
//! and whether one of the agent variables is set.
//! Why:
//! Rootless Podman keeps its pause process and container userdata under the runtime directory of the account,
//! and the agent check reads the same variables as `.cache/path.bash`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function ownUid(): number
//! export function runtimeDir(): string
//! export function stateDir(): string
//! export function containersRunDir(): string
//! export function agentIsRunning(): boolean
//! ```

/// Import the process-environment module for the runtime variable.
use std::env;
/// Import the borrowed and owned path types.
use std::path::{
    Path,
    PathBuf,
};

/// Import the runtime variable name and the folders under it.
use crate::constants::{
    CONTAINERS_RUN_FOLDER,
    NAMESPACE_HANDLES_FILE,
    PAUSE_PID_FILE,
    RUNTIME_DIR_VARIABLE,
};

/// What:
/// `pub fn own_uid() -> u32` is the effective user id of this process.
/// Why:
/// Rootless Podman's runtime folder is `/run/user/<uid>` when `XDG_RUNTIME_DIR` is not set,
/// and a process of another account is not a conmon process of this container.
pub fn own_uid() -> u32 {
    // What: `unsafe { libc::geteuid() }` asks the kernel for the effective user id.
    // Why: the standard library has no wrapper for `geteuid`.
    //
    // In TS you'd write (pseudocode):
    // // Node: process.geteuid()
    let id: libc::uid_t = unsafe { libc::geteuid() };
    return id;
}

/// What:
/// `pub fn runtime_dir() -> PathBuf` is the directory Podman calls the rootless runtime directory.
/// Why:
/// Podman's state folder and containers run folder lie under it;
/// an unset or relative `XDG_RUNTIME_DIR` falls back to `/run/user/<uid>` as Podman's home lookup does.
pub fn runtime_dir() -> PathBuf {
    if let Some(value) = env::var_os(RUNTIME_DIR_VARIABLE) {
        let path: PathBuf = PathBuf::from(value);
        if path.is_absolute() {
            return path;
        }
    }
    return PathBuf::from(format!("/run/user/{}", own_uid()));
}

/// What:
/// `pub fn state_dir(runtime: &Path) -> PathBuf` is the folder holding Podman's `pause.pid` and `ns_handles`.
/// Why:
/// `GetRootlessStateDir` of Podman 6.2.1 (`pkg/util/utils_supported.go`) builds it as `<runtime>/libpod/tmp`.
pub fn state_dir(runtime: &Path) -> PathBuf {
    return runtime.join("libpod").join("tmp");
}

/// The path of the pause pid file under one runtime directory.
pub fn pause_pid_file(runtime: &Path) -> PathBuf {
    return state_dir(runtime).join(PAUSE_PID_FILE);
}

/// The path of the namespace handles file under one runtime directory.
pub fn namespace_handles_file(runtime: &Path) -> PathBuf {
    return state_dir(runtime).join(NAMESPACE_HANDLES_FILE);
}

/// What:
/// `pub fn containers_run_dir(runtime: &Path) -> PathBuf` is the folder where Podman keeps each container's run data.
/// Why:
/// `RunRoot` of rootless Podman 6.2.1 defaults to `<runtime>/containers` (`storage/types/options.go`).
pub fn containers_run_dir(runtime: &Path) -> PathBuf {
    return runtime.join(CONTAINERS_RUN_FOLDER);
}

/// What:
/// `pub fn agent_is_running() -> bool` says whether one of the agent variables is present in this environment.
/// Why:
/// An agent may not run `podman system migrate` or `podman system reset` while any container runs,
/// and `.cache/path.bash` recognizes an agent by exactly these variables being set,
/// empty or not.
pub fn agent_is_running() -> bool {
    for name in crate::constants::AGENT_VARIABLES {
        if env::var_os(name).is_some() {
            return true;
        }
    }
    return false;
}
