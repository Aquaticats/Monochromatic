//! What:
//!  A server process the check starts with its limits and kills when a state ends.
//! Why:
//!  A failed check must leave nothing running,
//!  and two states need the open-file or thread limit lowered in the child before it starts.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // const running = startServer(command, limits);
//! ```

/// What:
///  Input and output failures.
///  Its sibling is `fmt::Error`,
///  which is only for formatting.
/// Why:
///  Setting a limit,
///  starting the program,
///  and waiting for it can all fail.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: `Error`.
/// ```
use std::io;
/// What:
///  Putting the child in a process group of its own.
///  Its sibling is the plain start,
///  which shares the test's group.
/// Why:
///  Killing the group catches helper processes the server started too.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // detached: true in spawn options.
/// ```
#[cfg(unix)]
use std::os::unix::process::CommandExt;
/// What:
///  The started child process.
///  Its sibling is `Command`,
///  the description it came from.
/// Why:
///  The guard kills its whole process group and reaps this child when the state ends.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ChildProcess } from 'node:child_process';
/// ```
use std::process::Child;
/// What:
///  A program start description.
///  Its sibling is `Child`,
///  a program already started.
/// Why:
///  The caller builds it and the check adjusts it before starting.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Command } from 'node:child_process';
/// ```
use std::process::Command;

/// What:
///  Which limit the check lowers in the server child before it starts.
///  Its siblings are the system's own limits and the two lowered ones.
/// Why:
///  Only the two states that speak of no open file and no further thread lower a limit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Limits = { kind: 'system' } | { kind: 'open-files', limit: 32 } | { kind: 'threads', limit: 1 };
/// ```
pub(crate) enum Limits {
    /// What:
    ///  Keeps the system's own limits.
    ///  Its sibling is `OpenFiles`,
    ///  which lowers the open-file limit.
    /// Why:
    ///  The other four states need files and threads enough for a small server.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // { kind: 'system' }
    /// ```
    SystemDefault,
    /// What:
    ///  Lowers the soft open-file limit to this many descriptors.
    ///  Its sibling is `Threads`,
    ///  which lowers the process and thread limit.
    /// Why:
    ///  A server under this limit reaches "no open file left" after its clients fill it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // { kind: 'open-files', limit: 32 }
    /// ```
    OpenFiles {
        /// The number of descriptors the child may hold.
        limit: u64,
    },
    /// What:
    ///  Lowers the soft process and thread limit to this many tasks.
    ///  Its sibling is `OpenFiles`,
    ///  which lowers the open-file limit.
    /// Why:
    ///  A server under this limit has every new thread refused.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // { kind: 'threads', limit: 1 }
    /// ```
    Threads {
        /// The number of tasks the child may have.
        limit: u64,
    },
}

/// What:
///  A server process started by the check and killed when this value drops.
///  Its sibling is a bare `Child`,
///  which leaves its helpers running.
/// Why:
///  Returning an error or finishing a state must leave no server process behind.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class RunningServer { child: ChildProcess; }
/// ```
pub(crate) struct RunningServer {
    /// The one child process the check started.
    child: Child,
}

/// What:
///  Starts `command` under `limits`,
///  in a process group of its own.
///  Its sibling is `Command::spawn`,
///  which uses the system limits and no own group.
/// Why:
///  Each state starts a fresh real server whose limits are set before its own code runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function startServer(command: Command, limits: Limits): RunningServer {
///   // on Unix: spawn with pre-exec limit setters and detached group
/// }
/// ```
pub(crate) fn start_server(
    mut command: Command,
    limits: Limits,
) -> io::Result<RunningServer> {
    match limits {
        Limits::SystemDefault => {}
        Limits::OpenFiles {
            limit,
        } => {
            lower_open_file_limit(&mut command, limit)?;
        }
        Limits::Threads {
            limit,
        } => {
            lower_thread_limit(&mut command, limit)?;
        }
    }
    #[cfg(unix)]
    command.process_group(0);
    let child: Child = command.spawn()?;
    return Ok(RunningServer {
        child,
    });
}

/// What:
///  Lowers the child's soft open-file limit between fork and exec.
///  Its sibling is `lower_thread_limit`,
///  which lowers the process and thread limit.
/// Why:
///  The server must meet "no open file left" with a small number of descriptors.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// command.on('spawn', () => process.setrlimit('nofile', { soft: limit, hard: inherited }));
/// ```
#[cfg(unix)]
fn lower_open_file_limit(
    command: &mut Command,
    limit: u64,
) -> io::Result<()> {
    // SAFETY: between fork and exec only `getrlimit` and `setrlimit` run, and they touch only this local value.
    unsafe {
        command.pre_exec(move || {
            let mut found = libc::rlimit {
                rlim_cur: 0,
                rlim_max: 0,
            };
            if libc::getrlimit(libc::RLIMIT_NOFILE, &raw mut found) != 0 {
                return Err(io::Error::last_os_error());
            }
            let wanted = libc::rlimit {
                rlim_cur: limit.min(found.rlim_max),
                rlim_max: found.rlim_max,
            };
            if libc::setrlimit(libc::RLIMIT_NOFILE, &raw const wanted) != 0 {
                return Err(io::Error::last_os_error());
            }
            return Ok(());
        });
    }
    return Ok(());
}

/// What:
///  Lowers the child's soft process and thread limit between fork and exec.
///  Its sibling is `lower_open_file_limit`,
///  which lowers the open-file limit.
/// Why:
///  The server must meet "no further thread" with every new thread refused.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// command.on('spawn', () => process.setrlimit('nproc', { soft: limit, hard: inherited }));
/// ```
#[cfg(unix)]
fn lower_thread_limit(
    command: &mut Command,
    limit: u64,
) -> io::Result<()> {
    // SAFETY: between fork and exec only `getrlimit` and `setrlimit` run, and they touch only this local value.
    unsafe {
        command.pre_exec(move || {
            let mut found = libc::rlimit {
                rlim_cur: 0,
                rlim_max: 0,
            };
            if libc::getrlimit(libc::RLIMIT_NPROC, &raw mut found) != 0 {
                return Err(io::Error::last_os_error());
            }
            let wanted = libc::rlimit {
                rlim_cur: limit.min(found.rlim_max),
                rlim_max: found.rlim_max,
            };
            if libc::setrlimit(libc::RLIMIT_NPROC, &raw const wanted) != 0 {
                return Err(io::Error::last_os_error());
            }
            return Ok(());
        });
    }
    return Ok(());
}

/// What:
///  Says this first version cannot lower the open-file limit on this system.
///  Its sibling is the Unix setter,
///  which lowers it before exec.
/// Why:
///  A caller learns the state is not enforced here instead of getting a false green.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// throw new Error('Unix socket limits are not set on this system yet');
/// ```
#[cfg(not(unix))]
fn lower_open_file_limit(
    _command: &mut Command,
    _limit: u64,
) -> io::Result<()> {
    return Err(io::Error::new(
        io::ErrorKind::Unsupported,
        "the open-file limit is set on Unix only so far",
    ));
}

/// What:
///  Says this first version cannot lower the thread limit on this system.
///  Its sibling is the Unix setter,
///  which lowers it before exec.
/// Why:
///  A caller learns the state is not enforced here instead of getting a false green.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// throw new Error('Unix socket limits are not set on this system yet');
/// ```
#[cfg(not(unix))]
fn lower_thread_limit(
    _command: &mut Command,
    _limit: u64,
) -> io::Result<()> {
    return Err(io::Error::new(
        io::ErrorKind::Unsupported,
        "the thread limit is set on Unix only so far",
    ));
}

/// What:
///  Kills the server process group and reaps the child when the guard drops.
///  Its sibling is a plain `Child`,
///  whose drop leaves the program running.
/// Why:
///  Every state ends with the next fresh process and nothing left running,
///  also after a panicking or failing check.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// server.child.kill('SIGKILL'); // plus kill process group on Unix
/// ```
impl Drop for RunningServer {
    /// Kills the process group,
    /// then kills and waits for the child.
    fn drop(&mut self) {
        #[cfg(unix)]
        {
            // SAFETY: `killpg` sends a signal to the process group number of the child this guard started.
            let group = self.child.id() as libc::pid_t;
            let _ = unsafe { libc::killpg(group, libc::SIGKILL) };
        }
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}
