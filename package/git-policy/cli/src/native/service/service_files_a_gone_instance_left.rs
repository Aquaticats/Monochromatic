//! What:
//!  The files a gone instance's service left:
//!  its note and its socket file,
//!  and the removal of the two.
//! Why:
//!  A stopped instance's socket file is left where it was,
//! and a file that stays makes the survey count the instance again and the next sweep end it again.
//! The worktree is gone,
//! so nothing will make that address listen again,
//! and the two files are leftovers nothing reads.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! for (const path of [notePath(runtimeDir, instance), socketPath(runtimeDir, instance)]) await rm(path);
//! ```

use crate::diagnostic_log::warn;
use crate::service_files_of_a_stopped_instance_note_beside_socket::{
    TAG,
    note_path,
};
use crate::service_instance::socket_path;

/// What:
///  Removes the files that say an instance has a service once that service is gone:
/// its note and its socket file.
/// Why:
///   A stopped instance's socket file is left where it was,
/// and a file that stays makes the survey count the instance again and the next sweep end it again.
/// The worktree is gone,
/// so nothing will make that address listen again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const path of [notePath(runtimeDir, instance), socketPath(runtimeDir, instance)]) await rm(path);
/// ```
pub fn forget_stopped_instance(
    runtime_dir: &std::path::Path,
    instance: &str,
) {
    for path in [
        note_path(runtime_dir, instance),
        socket_path(runtime_dir, instance),
    ] {
        if let Err(error) = std::fs::remove_file(path.as_path())
            && error.kind() != std::io::ErrorKind::NotFound
        {
            warn(
                TAG,
                format!(
                    "{} could not be removed after the service of {instance} was ended ({error})",
                    path.display()
                )
                .as_str(),
            );
        }
    }
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "service_files_a_gone_instance_left_tests.rs"]
mod tests;
