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
//!  A file's size cap and its truncation at a start are not here:
//!  round A2 owns the cap,
//!  its measurement and its truncation,
//!  and this file is the name alone,
//!  which is what a caller and a control need to find the log.
//!  A file the wrapper opens is 0600 and a folder it makes is 0700
//!  (`service_server_start_spawns_a_detached_process.rs`):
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
