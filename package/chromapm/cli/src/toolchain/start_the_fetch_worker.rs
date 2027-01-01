//! What:
//! Starts the background fetch worker as a process of its own:
//! a session of its own through `setsid`,
//! the record's locked file as standard input,
//! its output appended to the record's log file,
//! and the command returning without waiting for it.
//! Why:
//! The worker must outlive the command and its terminal,
//! and a caller that is a service which ends its own process group.
//! `setsid` gives the worker a new session and process group,
//! so neither the terminal's hangup nor the caller's process group reaches it.
//! Unlike a service-manager scope it does not leave the caller's cgroup:
//! where a caller's cgroup is killed whole,
//! only a transient unit from a user manager would survive,
//! and machines without a user manager have none
//! (`doc/decision/cli-git-commit-service-needs-no-service-manager-owner-answers-2026-11-12.md`).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! startTheFetchWorker(recordPath, logPath); // fork, setsid, exec, do not wait
//! ```

/// Imports `fs` from `std`,
/// for opening the worker's log file.
use std::fs;
/// Imports `File` and `OpenOptions` from `std::fs`,
/// for the log and the handed-over lock file.
use std::fs::{
    File,
    OpenOptions,
};
/// Imports `Path` from `std::path`.
use std::path::Path;
/// Imports `Command` and `Stdio` from `std::process`.
use std::process::{
    Command,
    Stdio,
};

/// Imports `ToolchainError` from `super::error`.
use super::error::ToolchainError;

/// Imports the rule a path inside a printed sentence obeys.
use crate::a_path_in_a_printed_line::shown_in_a_sentence;

/// Imports `CommandExt` on Unix,
/// which carries `pre_exec`.
#[cfg(unix)]
use std::os::unix::process::CommandExt;
/// Imports `CommandExt` on Windows,
/// which carries `creation_flags`.
#[cfg(windows)]
use std::os::windows::process::CommandExt;

/// Windows's process creation flag that starts the worker without the caller's console.
#[cfg(windows)]
const DETACHED_PROCESS: u32 = 0x0000_0008;

/// What:
/// Puts the child in a new session between fork and exec.
/// Why:
/// The pre-exec hook calls one system call and allocates nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function leadANewSession(): void { setsid(); }
/// ```
#[cfg(unix)]
fn lead_a_new_session() -> std::io::Result<()> {
    return rustix::process::setsid()
        .map(drop)
        .map_err(std::io::Error::from);
}

/// What:
/// Starts `chromapm fetch worker --record <record_path>` detached.
/// Why:
/// The synchronous face of `install --background` starts one worker and returns at once;
/// the worker takes the record's lock itself,
/// so a second worker started by another install exits without downloading.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function startTheFetchWorker(recordPath: string, logPath: string): void
/// ```
pub fn start_the_fetch_worker(
    record_path: &Path,
    log_path: &Path,
    lock: File,
) -> Result<(), ToolchainError> {
    let program = match std::env::current_exe() {
        Ok(path) => path,
        Err(error) => {
            return Err(ToolchainError::failure(format!(
                "cannot find this chromapm program to start the fetch worker: {error}"
            )));
        }
    };
    if let Some(parent) = log_path.parent()
        && let Err(error) = fs::create_dir_all(parent)
    {
        return Err(ToolchainError::failure(format!(
            "cannot make the fetch log folder {}: {error}",
            shown_in_a_sentence(parent)
        )));
    }
    let log = match OpenOptions::new().create(true).append(true).open(log_path) {
        Ok(opened) => opened,
        Err(error) => {
            return Err(ToolchainError::failure(format!(
                "cannot open the fetch log {}: {error}",
                shown_in_a_sentence(log_path)
            )));
        }
    };
    let stderr = match log.try_clone() {
        Ok(cloned) => cloned,
        Err(error) => {
            return Err(ToolchainError::failure(format!(
                "cannot share the fetch log {}: {error}",
                shown_in_a_sentence(log_path)
            )));
        }
    };
    let mut command = Command::new(program);
    command
        .arg("fetch")
        .arg("worker")
        .arg("--record")
        .arg(record_path)
        .stdin(Stdio::from(lock))
        .stdout(Stdio::from(log))
        .stderr(Stdio::from(stderr));
    #[cfg(unix)]
    {
        // What: `setsid` runs between fork and exec, so the worker leads a new session before its first instruction.
        // Why: a new session leaves the command's process group, so a service that ends its processes by group
        //  leaves the worker running; the closure only calls one system call and allocates nothing.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // unsafe { command.pre_exec(|| setsid().map(|_| ())) };
        // ```
        unsafe {
            command.pre_exec(lead_a_new_session);
        }
    }
    #[cfg(windows)]
    {
        // What: `DETACHED_PROCESS` starts the worker with no console.
        // Why: Windows has no `setsid`, and a console Ctrl-C reaches every process attached to the console,
        //  so a launcher that Ctrl-C ends while waiting would end the worker too without this flag.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // spawn(program, args, { detached: true, stdio: ['ignore', log, log] });
        // ```
        command.creation_flags(DETACHED_PROCESS);
    }
    // What: spawn starts the process and returns its child handle; dropping that handle does not wait for or kill it.
    // Why: the command must return at once and the worker outlive it, so nothing waits for the worker here.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // command.spawn();  // do not wait
    // ```
    if let Err(error) = command.spawn() {
        return Err(ToolchainError::failure(format!(
            "cannot start the fetch worker: {error}"
        )));
    }
    return Ok(());
}
