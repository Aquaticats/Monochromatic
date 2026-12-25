//! What:
//!  The file a commit service's output goes to when the wrapper starts the service itself:
//!  its name,
//!  beside the files of the worktree's own instance,
//!  and the cap on its size.
//! Why:
//!   A server the wrapper starts has no terminal and no service manager to capture its standard output and its standard
//!  error,
//!  so both are appended to one file,
//!  and a start that does not greet has one place to send a person to
//!  (`service_commit_starts_the_server.rs`).
//!  The name is the instance's,
//!  so the file of one worktree's service is never another's:
//!  the instance is the hash of the worktree's own Git directory (`service_instance.rs`).
//!  The service's standard output and standard error stay open on the log file itself,
//!  opened for appending,
//!  so the kernel has every line as soon as it is written even when the service aborts,
//!  is killed or panics.
//!  When the file passes `ROTATE_AT_BYTES`,
//!  the wrapper's own lock-free rotation moves it aside and a newly opened file is put
//!  onto the same two descriptors (`dup2`),
//!  so the newest part stays,
//!  a line being written is never cut by a rotation,
//!  and a reader holding the old file keeps
//!  reading it.
//!  The check runs where the service comes by anyway,
//!  once a round,
//!  and no thread of its own writes the log.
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
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::a_record_or_folder_the_account_alone_may_read_and_write::PRIVATE_FILE_MODE;
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::log_lines_appended_without_a_lock::rotate_a_full_log;
use std::path::{
    Path,
    PathBuf,
};
use std::sync::OnceLock;

/// The ending of the file one instance's output goes to.
pub(crate) const LOG_ENDING: &str = ".log";

/// What:
///  The log file this service's standard streams are open on,
///  for the rotation a round asks of it.
/// Why:
///   Every round of the service looks at one path,
///  and a value in a `OnceLock` is that path without a lock on the look.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LOG_FILE_OF_THIS_SERVICE: PathBuf | undefined = undefined;
/// ```
static LOG_FILE_OF_THIS_SERVICE: OnceLock<PathBuf> = OnceLock::new();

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
///  Opens the log at `target` for appending,
///  created private when missing.
/// Why:
///   The service's standard output and standard error are the file itself,
///  so the kernel has a line as soon as the service writes it and an abort loses none of the lines already written.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// openSync(target, 'a', 0o600);
/// ```
fn open_the_log_for_appending(target: &Path) -> std::io::Result<std::fs::File> {
    let mut options: std::fs::OpenOptions = std::fs::OpenOptions::new();
    options.write(true).create(true).append(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options
            .mode(PRIVATE_FILE_MODE)
            .custom_flags(libc::O_NOFOLLOW);
    }
    return options.open(target);
}

/// What:
///  Puts an opened log file onto this process's standard output and standard error.
/// Why:
///   The service writes through those two numbers,
///  so both must name the live log after the first start and after each rotation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// dup2(file.fd, 1); dup2(file.fd, 2);
/// ```
fn put_on_the_standard_streams(file: &std::fs::File) -> std::io::Result<()> {
    use std::os::fd::AsRawFd;
    let raw: std::os::fd::RawFd = file.as_raw_fd();
    // SAFETY: `raw` is an open descriptor of this process and the destination numbers are its standard streams.
    if unsafe { libc::dup2(raw, libc::STDOUT_FILENO) } < 0 {
        return Err(std::io::Error::last_os_error());
    }
    // SAFETY: `raw` is an open descriptor of this process and the destination numbers are its standard streams.
    if unsafe { libc::dup2(raw, libc::STDERR_FILENO) } < 0 {
        return Err(std::io::Error::last_os_error());
    }
    return Ok(());
}

/// What:
///  Opens the log at `target` and puts it onto this process's standard output and standard error.
/// Why:
///   The start opens the file the wrapper gave the service,
///  and a rotation opens the fresh file after the full one moved aside.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function bringStandardStreamsTo(target: Path) { const file = openTheLogForAppending(target); putOnTheStandardStreams(file); }
/// ```
fn bring_the_standard_streams_to(target: &Path) -> std::io::Result<()> {
    let file: std::fs::File = open_the_log_for_appending(target)?;
    return put_on_the_standard_streams(&file);
}

/// What:
///  Makes the service's standard output and standard error the log file at `target`,
///  which stays open on that file itself.
/// Why:
///   A service that aborts,
///  is killed or panics leaves every line it wrote in the file the kernel has,
///  and the file is the log itself rather than a pipe another thread must drain.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// bringStandardStreamsTo(target); LOG_FILE_OF_THIS_SERVICE = target;
/// ```
///
/// # Errors
/// The system's error when the file cannot be opened or the descriptors cannot be replaced.
pub(crate) fn keep_standard_streams_in_the_capped_log(
    target: &Path,
) -> std::io::Result<()> {
    bring_the_standard_streams_to(target)?;
    let _stored: bool = LOG_FILE_OF_THIS_SERVICE.set(target.to_path_buf()).is_ok();
    return Ok(());
}

/// What:
///  Moves the service's log aside when it has reached `ROTATE_AT_BYTES`,
///  and puts a newly opened live file onto the same two standard descriptors.
/// Why:
///   Every round of the service comes by here,
///  so the log never grows past the bound the wrapper's other logs keep;
///  the reader of the old file keeps it,
///  and the next line stands in the new file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function rotateTheLogWhenFull() { const log = LOG_FILE_OF_THIS_SERVICE; if (log && rotateAFullLog(log, UNPINNED_LOG)) bringStandardStreamsTo(log); }
/// ```
pub(crate) fn rotate_the_log_when_full() {
    let Some(target) = LOG_FILE_OF_THIS_SERVICE.get() else {
        return;
    };
    match rotate_a_full_log(target.as_path(), &UNPINNED_LOG) {
        Ok(true) => {
            // A rotation that could not reopen the live name leaves the service on the old file, whose lines stay in the
            // generation the rotation made.
            let _fresh: std::io::Result<()> = bring_the_standard_streams_to(target.as_path());
        }
        Ok(false) => {}
        Err(_error) => {}
    }
}

/// Controls of the name,
/// the cap and the service's last line stay out of the release executable.
#[cfg(test)]
#[path = "service_server_log_file_of_an_instance_tests.rs"]
mod tests;
