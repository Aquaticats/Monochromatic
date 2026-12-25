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
//!  The file has no cap,
//!  and nothing here truncates it or removes it:
//!  no workload measurement of this log's own writes and no owner decision names a size for it,
//!  and no recorded run lost work to a log that grew,
//!  so it grows while its instance's folder stands.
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

use std::path::{
    Path,
    PathBuf,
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

/// Controls of the name stay out of the release executable.
#[cfg(test)]
#[path = "service_server_log_file_of_an_instance_tests.rs"]
mod tests;
