//! What:
//!  Observes a wrapper process's open socket while it waits for the commit service.
//! Why:
//!  A client prepares its commit before connecting,
//!  so an open socket other than the standard descriptors proves that
//!  preparation ended without starting a program inside the wrapper.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! import { holdsSocket, waitForConnection } from './client-connection-fixture.ts';
//! ```

/// Import Unix error values used to recognize a process that ended.
/// What:
///     `Errno::SRCH` is the system error for no such process,
///     one of the two answers that means the wrapper holds no socket.
/// Why:
///     Reading `/proc/<pid>/fd` for an ended process must return false rather than an error.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// error.code === 'ENOENT' || error.code === 'ESRCH'
/// ```
use rustix::io::Errno;
/// Import the filesystem calls that read process descriptors.
/// What:
///     `read_dir` lists `/proc/<pid>/fd` and `read_link` reads each descriptor target.
/// Why:
///     A descriptor whose link text starts with `socket:` is an open socket.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readdir, readlink } from 'node:fs/promises';
/// ```
use std::fs;
/// Import the error kind checked for a vanished process directory or descriptor.
/// What:
///     `ErrorKind::NotFound` classifies ENOENT from the operating system.
/// Why:
///     A vanished process or a descriptor closed during the scan is not a failure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// error.code === 'ENOENT'
/// ```
use std::io::ErrorKind;
/// Import borrowed and owned path types.
/// What:
///     `Path` borrows a descriptor path and `PathBuf` owns the `/proc` directory path.
/// Why:
///     Building the `/proc/<pid>/fd` location needs owned child paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// ```
use std::path::{
    Path,
    PathBuf,
};
/// Import duration and monotonic time for the bounded wait.
/// What:
///     `Duration` carries the timeout and poll interval,
///     while `tokio::time::Instant` measures the deadline.
/// Why:
///     The wait must return `timeout` at a fixed bound without relying on wall-clock jumps.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const deadline = Date.now() + CONNECTION_TIMEOUT_MS;
/// ```
use std::time::Duration;
/// Import the asynchronous sleep used between polls.
/// What:
///     `tokio::time::sleep` pauses one poll interval in the current runtime.
/// Why:
///     Repeated process-descriptor reads should not spin without yielding.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { setInterval as ticks } from 'node:timers/promises';
/// ```
use tokio::time::sleep;

/// What:
///  Longest wait for a client to connect,
///  in milliseconds.
/// Why:
///  A scenario waits at most one minute for an open socket or settlement.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const CONNECTION_TIMEOUT_MS = 60_000;
/// ```
pub const CONNECTION_TIMEOUT_MS: u64 = 60_000;

/// What:
///  Pause between two polls of the process's descriptors,
///  in milliseconds.
/// Why:
///  The TypeScript observer polls every two milliseconds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const POLL_MILLISECONDS = 2;
/// ```
const POLL_MILLISECONDS: u64 = 2;

/// What:
///  Prefix of the link text of a socket descriptor.
/// Why:
///  Linux spells an open socket target as `socket:[inode]`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SOCKET_LINK_PREFIX = 'socket:';
/// ```
const SOCKET_LINK_PREFIX: &str = "socket:";

/// What:
///  Standard descriptors,
///  which the harness's own pipes to the wrapper occupy as sockets.
/// Why:
///  Descriptors zero,
///  one and two say nothing about the service connection.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const STANDARD_DESCRIPTORS = new Set(['0', '1', '2']);
/// ```
const STANDARD_DESCRIPTORS: &[&str] = &["0", "1", "2"];

/// What:
///  The settled status and process number a connection wait watches.
/// Why:
///  The process fixture is written separately,
///  so this boundary takes the facts it needs through a typed trait.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RunningProcess = Pick<RunningProcess, 'pid' | 'isSettled'>;
/// ```
pub trait RunningProcessState {
    /// What:
    ///  Return the process number whose descriptors are inspected.
    /// Why:
    ///  The observer reads `/proc/<pid>/fd` for this process.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// running.pid
    /// ```
    fn pid(&self) -> u32;

    /// What:
    ///  Report whether the watched process has settled.
    /// Why:
    ///  Settlement ends the wait before a socket appears or the deadline passes.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// running.isSettled()
    /// ```
    fn is_settled(&self) -> bool;
}

/// What:
///  The result of waiting for a wrapper to connect or settle.
/// Why:
///  Scenarios branch on whether the client connected,
///  ended first or reached the timeout.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ConnectionWait = 'connected' | 'settled' | 'timeout';
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ConnectionWait {
    /// The wrapper holds an open socket to the service.
    Connected,
    /// The wrapper process ended before a socket appeared.
    Settled,
    /// The deadline passed before either happened.
    Timeout,
}

/// Methods for reading a connection wait's captured word.
impl ConnectionWait {
    /// What:
    ///  Return the lowercase word the TypeScript wait resolves with.
    /// Why:
    ///  Captured cases store `connected`,
    ///  `settled` and `timeout`.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// outcome // 'connected' | 'settled' | 'timeout'
    /// ```
    pub fn as_str(&self) -> &'static str {
        // What: Match each outcome to its reference word.
        // Why: Comparisons read the same captured strings as the TypeScript union.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return this;
        // ```
        return match self {
            Self::Connected => "connected",
            Self::Settled => "settled",
            Self::Timeout => "timeout",
        };
    }
}

/// What:
///  Whether a process holds an open socket other than its standard descriptors.
/// Why:
///  A live open socket marks a prepared client waiting for the service.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await holdsSocket(running.pid);
/// ```
pub async fn holds_socket(pid: u32) -> Result<bool, String> {
    // What: Build the process's open-descriptor directory path.
    // Why: The observer reads descriptor links from procfs.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const directory = join('/proc', String(pid), 'fd');
    // ```
    let directory: PathBuf = Path::new("/proc").join(pid.to_string()).join("fd");
    // What: List the descriptors or treat an ended process as holding none.
    // Why: A missing process is a false answer rather than an error.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let names;
    // try { names = await readdir(directory); } catch (error) { if (error.code === 'ENOENT' || error.code === 'ESRCH') return false; throw error; }
    // ```
    let reading = match fs::read_dir(directory.as_path()) {
        Ok(reading) => reading,
        Err(error) if process_is_gone(&error) => {
            // What: Return false when the process directory is gone.
            // Why: An ended process holds no socket.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return false;
            // ```
            return Ok(false);
        }
        Err(error) => {
            // What: Return any other directory failure as a boundary error.
            // Why: Permission or filesystem failures must not read as no socket.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // throw error;
            // ```
            return Err(error.to_string());
        }
    };
    // What: Inspect every non-standard descriptor.
    // Why: The harness's own standard streams may be sockets unrelated to the service.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const descriptor of names.filter((name) => !STANDARD_DESCRIPTORS.has(name))) { ... }
    // ```
    for listed in reading {
        // What: Read one directory entry or return its boundary error.
        // Why: A failed listing must not hide a socket quietly.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const entry = await entryResult;
        // ```
        let entry = listed.map_err(|error| {
            return error.to_string();
        })?;
        // What: Check whether this descriptor name is a standard stream.
        // Why: Descriptors zero,
        //  one and two are excluded from the socket check.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (STANDARD_DESCRIPTORS.has(descriptor)) continue;
        // ```
        let descriptor: String = entry.file_name().to_string_lossy().into_owned();
        if STANDARD_DESCRIPTORS.contains(&descriptor.as_str()) {
            continue;
        }
        // What: Read the descriptor's link target.
        // Why: A socket descriptor's link text starts with `socket:`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const link = await readlink(join(directory, descriptor));
        // ```
        let link_path: PathBuf = directory.join(descriptor.as_str());
        let target: PathBuf = match fs::read_link(link_path.as_path()) {
            Ok(target) => target,
            Err(error) if error.kind() == ErrorKind::NotFound => {
                // What: Skip a descriptor closed between the listing and the read.
                // Why: A vanished descriptor cannot be the open socket being sought.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // if (error.code === 'ENOENT') return '';
                // ```
                continue;
            }
            Err(error) => {
                // What: Return any other link read failure as a boundary error.
                // Why: An unreadable descriptor must not silently change the observation.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // throw error;
                // ```
                return Err(error.to_string());
            }
        };
        if target.to_string_lossy().starts_with(SOCKET_LINK_PREFIX) {
            // What: Return true on the first socket descriptor.
            // Why: One open socket is enough to mark a prepared client.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return true;
            // ```
            return Ok(true);
        }
    }
    // What: Return false when no non-standard descriptor is a socket.
    // Why: The process holds no service connection socket.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return false;
    // ```
    return Ok(false);
}

/// What:
///  Whether an operating-system error says the process is gone.
/// Why:
///  Both ENOENT and ESRCH mean a vanished process in the TypeScript observer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// error.code === 'ENOENT' || error.code === 'ESRCH'
/// ```
fn process_is_gone(error: &std::io::Error) -> bool {
    // What: Compare the error kind and the no-such-process error number.
    // Why: Procfs reports a missing process as ENOENT,
    //  while the reference also accepts ESRCH.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return error.code === 'ENOENT' || error.code === 'ESRCH';
    // ```
    return error.kind() == ErrorKind::NotFound
        || error.raw_os_error() == Some(Errno::SRCH.raw_os_error());
}

/// What:
///  Waits until a wrapper has connected to the service or settled.
/// Why:
///  Scenarios use the recorded sixty-second bound and two-millisecond poll.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await waitForConnection(attempt.running);
/// ```
pub async fn wait_for_connection<P: RunningProcessState + ?Sized>(
    running: &P,
) -> Result<ConnectionWait, String> {
    // What: Run the wait with the recorded timeout and poll constants.
    // Why: Production callers need the same bounds as TypeScript.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const deadline = Date.now() + CONNECTION_TIMEOUT_MS;
    // ```
    return wait_for_connection_with(
        running,
        Duration::from_millis(CONNECTION_TIMEOUT_MS),
        Duration::from_millis(POLL_MILLISECONDS),
    )
    .await;
}

/// What:
///  Waits for a connection or settlement with explicit timeout and poll bounds.
/// Why:
///  Tests exercise the timeout branch without waiting sixty seconds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// waitForConnectionWith(running, timeout, poll);
/// ```
pub async fn wait_for_connection_with<P: RunningProcessState + ?Sized>(
    running: &P,
    timeout: Duration,
    poll: Duration,
) -> Result<ConnectionWait, String> {
    // What: Compute the monotonic deadline before the first poll pause.
    // Why: The TypeScript deadline starts before its first interval tick.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const deadline = Instant.now() + timeout;
    // ```
    let deadline = tokio::time::Instant::now() + timeout;
    loop {
        // What: Pause for one poll interval.
        // Why: The TypeScript loop waits on its interval iterator before checking.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for await (const _tick of ticks(poll)) { ... }
        // ```
        sleep(poll).await;
        if running.is_settled() {
            // What: Return settled when the wrapper ended first.
            // Why: An ended process cannot be connecting to the service.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return 'settled';
            // ```
            return Ok(ConnectionWait::Settled);
        }
        if holds_socket(running.pid()).await? {
            // What: Return connected when a socket is open.
            // Why: The client finished preparation and waits for the service.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return 'connected';
            // ```
            return Ok(ConnectionWait::Connected);
        }
        if tokio::time::Instant::now() >= deadline {
            // What: Return timeout when neither outcome arrived in time.
            // Why: The wait is bounded.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return 'timeout';
            // ```
            return Ok(ConnectionWait::Timeout);
        }
    }
}

/// What:
///  Unit and fixture controls for client connection observation.
/// Why:
///  Keeps test functions in a sidecar file as the repository's Rust rules require.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // see concurrent_leftovers_connection_tests.rs
/// ```
#[cfg(test)]
#[path = "concurrent_leftovers_connection_tests.rs"]
mod tests;
