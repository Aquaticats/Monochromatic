//! What:
//!  The file a commit service's output goes to when the wrapper starts the service itself:
//!  its name,
//!  beside the files of the worktree's own instance.
//! Why:
//!   A server the wrapper starts has no terminal and no service manager to capture its standard output and its standard
//!  error,
//!  so both are appended to one file,
//!  and a start that does not greet has one place to send a person to
//!  (`service_commit_starts_the_server.rs`).
//!  The name is the instance's,
//!  so the file of one worktree's service is never another's:
//!  the instance is the hash of the worktree's own Git directory (`service_instance.rs`).
//!  The service writes its output through a pipe to a thread that appends every line with the wrapper's own log
//!  appender (`rotates_current_log_at_size`,
//!  `log_lines_appended_without_a_lock.rs`):
//!  the file moves aside at `ROTATE_AT_BYTES` (one mebibyte) and its generations are trimmed to `UNPINNED_LOG`'s
//!  `LOG_HISTORY_BYTES` (32 mebibytes),
//!  so the newest part stays and a line is never cut by a rotation.
//!  A reader holding the old file keeps reading it while the writer opens the live name again.
//!  That folder is the account's runtime folder,
//!  which is emptied at logout (`service_host_of_a_worktree.rs`),
//!  or `.run` below the home directory for a session that names no runtime folder,
//!  which nothing empties.
//!  Every line the journal takes is written to this file too,
//!  because the sink writes the plain line beside its datagram
//!  (`journald_native_the_sink.rs`),
//!  so a person reading it after a stop reads the same lines the journal holds.
//!  A log the start creates is 0600 (`server_start_as_a_process_of_its_own.rs` of the program library)
//!  and a folder the wrapper makes is 0700 (`service_server_start_by_the_wrapper.rs`):
//!  the server's output can name branches and paths.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const log = join(directory, `${instance}.log`);
//! ```

use crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::log_generations_kept_to_a_bound::UNPINNED_LOG;
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::log_lines_appended_without_a_lock::append_line;
use std::io::Read;
use std::path::{
    Path,
    PathBuf,
};
use std::sync::Arc;
use std::sync::OnceLock;
use std::sync::atomic::{
    AtomicBool,
    Ordering,
};
use std::time::{
    Duration,
    Instant,
};

/// The ending of the file one instance's output goes to.
pub(crate) const LOG_ENDING: &str = ".log";

/// What:
///  The file the output of one instance's service goes to,
///  in the folder that instance's own files sit in.
/// Why:
///   The folder is the one the address and the start's marker are in,
///  so a person told where the output went reads a path beside the socket the commit was sent to.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// pathOfInstance('/run/user/1000/monochromatic-git-policy-cli', '3f9a') // '/run/user/1000/monochromatic-git-policy-cli/3f9a.log'
/// ```
pub(crate) fn path(
    directory: &Path,
    instance: &str,
) -> PathBuf {
    return directory.join(format!("{instance}{LOG_ENDING}"));
}

/// What:
///  How much of one read is held before an unterminated line is appended as a block.
/// Why:
///   A line of the service is small after `command_text` bounds the command it names;
///  a bound on the bytes held before the newline means a writer that sends no newline cannot grow this memory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const HELD_LINE_BYTES = 64 * 1024;
/// ```
const HELD_LINE_BYTES: usize = 64 * 1024;

/// What:
///  The bytes pulled from the pipe in one read.
/// Why:
///   One read of a pipe takes what is waiting up to the buffer,
///  so a burst of lines costs few calls.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const READ_CHUNK_BYTES = 4096;
/// ```
const READ_CHUNK_BYTES: usize = 4096;

/// What:
///  How long the end of the service waits for the log thread to append the last lines.
/// Why:
///   `std::process::exit` ends a thread where it stands,
///  so the last lines would be lost without this;
///  the wait is bounded like `WAIT_BEFORE_AN_EXIT` so a slow log never holds the end of the service.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LOG_WRITER_EXIT_WAIT = Duration.fromMillis(250);
/// ```
const LOG_WRITER_EXIT_WAIT: Duration = Duration::from_millis(250);

/// Whether the reader thread of this process's capped log has ended.
static CAPPED_LOG_DONE: OnceLock<Arc<AtomicBool>> = OnceLock::new();

/// What:
///  Writes one whole line or block of the service's output to the log at `target`,
///  rotating it through the wrapper's appender when it reached its size bound.
/// Why:
///   Every log of the wrapper keeps the same bound and the same lock-free rotation;
///  a rotation cannot lose the line being written because the line is written into the fresh file whole.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function appendToCappedLog(target: Path, block: Uint8Array) { if (block.length === 0) return; try { appendLine(target, block, UNPINNED_LOG); } catch { /* the log is advisory */ } }
/// ```
fn append_to_capped_log(
    target: &Path,
    block: &[u8],
) {
    if block.is_empty() {
        return;
    }
    // The log is advisory: a disk that refuses a line must not turn into a failure of the service.
    let _written: std::io::Result<()> = append_line(target, block, &UNPINNED_LOG);
}

/// What:
///  Moves the complete lines waiting in `held` to the capped log,
///  and returns with only the unterminated tail still held.
/// Why:
///   A line is appended whole,
///  so a rotation never splits the line being written;
///  a writer that sends no newline is bounded by `HELD_LINE_BYTES`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// while (true) { const end = held.indexOf(10); if (end < 0) break; append(held.slice(0, end + 1)); held = held.slice(end + 1); } if (held.length > HELD_LINE_BYTES) { append(held); held = []; }
/// ```
fn append_the_complete_lines_in(
    target: &Path,
    held: &mut Vec<u8>,
) {
    loop {
        let Some(at) = held.iter().position(|byte| return *byte == b'\n') else {
            break;
        };
        let line: Vec<u8> = held.drain(..=at).collect();
        append_to_capped_log(target, line.as_slice());
    }
    if held.len() > HELD_LINE_BYTES {
        append_to_capped_log(target, held.as_slice());
        held.clear();
    }
}

/// What:
///  Reads everything the service writes to standard output and standard error through `from`
///  and appends it to the log at `target` in whole lines,
///  rotating at the wrapper's bound.
/// Why:
///   The service's standard error is the instance's log file,
///  and a file written through the appender can move aside at `ROTATE_AT_BYTES` without losing a line
///  or stopping a reader that already holds the old file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function drain(from: File, target: Path) { const held: Uint8Array[] = []; while ((chunk = await from.read(4096)).length) { held.push(chunk); drainLines(held); } if (held.length) append(held); }
/// ```
pub(crate) fn drain_the_service_output_into(
    mut from: std::fs::File,
    target: &Path,
) {
    let mut held: Vec<u8> = Vec::new();
    let mut chunk: [u8; READ_CHUNK_BYTES] = [0; READ_CHUNK_BYTES];
    loop {
        match from.read(&mut chunk) {
            Ok(0) => {
                append_to_capped_log(target, held.as_slice());
                held.clear();
                break;
            }
            Ok(count) => {
                held.extend_from_slice(&chunk[..count]);
                append_the_complete_lines_in(target, &mut held);
            }
            Err(error) if error.kind() == std::io::ErrorKind::Interrupted => {}
            Err(_) => {
                append_to_capped_log(target, held.as_slice());
                held.clear();
                break;
            }
        }
    }
}

/// What:
///  Sends the service's standard output and standard error through a thread that appends them to the capped log at
///  `target`.
/// Why:
///   Every write the service makes to standard error,
///  including a Git step's waiting notice,
///  goes through its descriptor;
///  a pipe to this thread puts all of them through the log's rotation,
///  so no writer can keep growing a file past its bound.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const [read, write] = pipe2(O_CLOEXEC); spawnThread(() => drain(read, target)); dup2(write, 1); dup2(write, 2); close(write);
/// ```
///
/// # Errors
/// The system's error when the pipe or the thread cannot be made or the descriptors cannot be replaced.
pub(crate) fn send_standard_streams_through_a_capped_log(
    target: &Path,
) -> std::io::Result<()> {
    let mut descriptors: [libc::c_int; 2] = [-1; 2];
    // SAFETY: `descriptors` holds two integers for the call to fill, and `pipe2` touches nothing else.
    let made: libc::c_int = unsafe { libc::pipe2(descriptors.as_mut_ptr(), libc::O_CLOEXEC) };
    if made != 0 {
        return Err(std::io::Error::last_os_error());
    }
    // SAFETY: the descriptor came from `pipe2` and is owned here from now on.
    let read_end: std::os::fd::OwnedFd = unsafe { std::os::fd::FromRawFd::from_raw_fd(descriptors[0]) };
    // SAFETY: the descriptor came from `pipe2` and is owned here from now on.
    let write_end: std::os::fd::OwnedFd = unsafe { std::os::fd::FromRawFd::from_raw_fd(descriptors[1]) };
    let done: Arc<AtomicBool> = Arc::new(AtomicBool::new(false));
    let finished: Arc<AtomicBool> = Arc::clone(&done);
    let owned_target: PathBuf = target.to_path_buf();
    // The reader runs on a thread of its own so every write of the service goes on without waiting for the log's disk.
    let spawned = std::thread::Builder::new()
        .name(String::from("service log file"))
        .spawn(move || {
            let file: std::fs::File = std::fs::File::from(read_end);
            drain_the_service_output_into(file, owned_target.as_path());
            finished.store(true, Ordering::Release);
        });
    if let Err(error) = spawned {
        return Err(error);
    }
    // What: the two standard descriptors now name the pipe's writing end.
    // Why:  every existing write to standard error or standard output reaches the log thread.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // dup2(write.fd, 1); dup2(write.fd, 2);
    // ```
    let raw: std::os::fd::RawFd = std::os::fd::AsRawFd::as_raw_fd(&write_end);
    // SAFETY: `raw` is an open descriptor of this process and the destination numbers are its standard streams.
    if unsafe { libc::dup2(raw, libc::STDOUT_FILENO) } < 0 {
        return Err(std::io::Error::last_os_error());
    }
    // SAFETY: `raw` is an open descriptor of this process and the destination numbers are its standard streams.
    if unsafe { libc::dup2(raw, libc::STDERR_FILENO) } < 0 {
        return Err(std::io::Error::last_os_error());
    }
    drop(write_end);
    let _first: bool = CAPPED_LOG_DONE.set(done).is_ok();
    return Ok(());
}

/// What:
///  Closes the service's standard streams and waits,
///  bounded,
///  for the log thread to append what was written.
/// Why:
///   `std::process::exit` ends a thread where it stands,
///  so the last line of a refused or stopped service would be lost
///  without this wait;
///  a log disk that never finishes costs this wait once and no longer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// close(1); close(2); while (!done && now < deadline) await sleep(1);
/// ```
pub(crate) fn wait_for_the_capped_log(within: Duration) {
    let Some(done) = CAPPED_LOG_DONE.get() else {
        return;
    };
    // SAFETY: the numbers are this process's standard output and standard error, closed once as the process ends.
    let _closed_out: libc::c_int = unsafe { libc::close(libc::STDOUT_FILENO) };
    // SAFETY: the numbers are this process's standard output and standard error, closed once as the process ends.
    let _closed_err: libc::c_int = unsafe { libc::close(libc::STDERR_FILENO) };
    let deadline: Instant = Instant::now() + within;
    while !done.load(Ordering::Acquire) && Instant::now() < deadline {
        std::thread::sleep(Duration::from_millis(1));
    }
}

/// Controls of the name stay out of the release executable.
#[cfg(test)]
#[path = "service_server_log_file_of_an_instance_tests.rs"]
mod tests;
