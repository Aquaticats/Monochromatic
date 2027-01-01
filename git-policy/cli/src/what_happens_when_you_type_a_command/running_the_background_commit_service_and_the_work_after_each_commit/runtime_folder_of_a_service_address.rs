//! What:
//!  The runtime folder a serving commit service belongs to,
//!  read from the address it listens at.
//! Why:
//!  The upkeep of the service looks at every instance of the account,
//!  and their notes and sockets stand in that folder.
//!  It stands here and not beside the paths of a worktree's service,
//!  because root's part of the program reads those paths and never this one.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // runtime_folder_of_a_service_address.ts
//! export function runtimeFolderOfAServiceAddress(address: Bind): string | undefined
//! ```

/// The address a service listens at,
/// whose path names the runtime folder.
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::finding_starting_and_ending_the_commit_service_and_removing_the_scratch_tree_after_its_landing::service_server_socket_address::Bind;
/// The runtime folder of this session,
/// for an address that names none.
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::reaching_the_service_of_a_worktree::service_host_of_a_worktree::runtime_directory_of_this_session;
/// The name of the folder every socket of the account's services stands in.
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_socket_paths_and_unit_names_of_one_service_instance::service_instance::SOCKET_DIRECTORY;
/// The operating system's own text,
/// which a file name is compared as.
use std::ffi::OsStr;
/// The owned path the folder is answered as.
use std::path::PathBuf;

/// What:
///  The runtime folder a service listens in,
///  read from its address when that is a path under the socket folder,
///  else from this session's places.
/// Why:
///  A service started with `--path` by its tests or its wrapper has its runtime folder in that path,
///  while the manager starts one with the session's `XDG_RUNTIME_DIR`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function runtimeFolderOfAServiceAddress(address: Bind): string | undefined
/// ```
pub(super) fn runtime_folder_of_a_service_address(address: &Bind) -> Option<PathBuf> {
    // What: `if let` takes the path out of the address,
    //  and each `&& let` goes one folder up when there is one.
    // Why:  only an address that is a socket file under `SOCKET_DIRECTORY` names a runtime folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (address.kind === 'path' && basename(dirname(address.path)) === SOCKET_DIRECTORY) return dirname(dirname(address.path));
    // ```
    if let Bind::Path(socket) = address
        && let Some(folder) = socket.parent()
        && folder.file_name() == Some(OsStr::new(SOCKET_DIRECTORY))
        && let Some(runtime) = folder.parent()
    {
        return Some(runtime.to_path_buf());
    }
    return runtime_directory_of_this_session();
}

/// Controls of the folder stay out of the release executable.
#[cfg(test)]
#[path = "runtime_folder_of_a_service_address_tests.rs"]
mod tests;
