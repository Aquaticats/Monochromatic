//! What:
//!  What one wrapper command knows about the commit service of the worktree it runs in:
//!  the folders its files live in,
//!  the worktree's instance,
//!  its address and its journal,
//!  the wrapper's own program and the real Git the service runs.
//! Why:
//!   A command that reaches the service or starts it needs the same paths,
//!  and each of them is derived from the worktree and the account's folders,
//!  never from a service manager:
//!  the address sits beside the worktree's other service files under the runtime directory,
//!  and the journal is under the state directory,
//!  which is where the unit's `StateDirectory=` used to put it,
//!  so an upgrade keeps every record it had.
//!  Nothing here names a manager.
//!  A session that names no runtime directory gets a folder of its own under its home
//!  (`runtime_directory`),
//!  because a container,
//!  a service's own child and a cron job set none,
//!  and real Git commits on those machines,
//!  so this wrapper must.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const host = { runtimeDir, stateDir, serviceBinary, git, instance, gitDir };
//! host.socket; host.journal; host.server;
//! ```

use crate::service_instance::{
    SOCKET_DIRECTORY,
    socket_path,
};
use crate::service_journal_folder_of_an_instance::journal_of;
use crate::service_server_start_by_the_wrapper::ServerToStart;
use crate::wrapper_names_old_and_new::SERVICE_UNIT;
use std::path::{
    Path,
    PathBuf,
};

/// The folder,
/// under the home directory,
/// that holds the account's commit service files when the session names no runtime directory.
/// Why the name:
///  `.run` is four characters,
/// which leaves a socket address the room it needs for an instance name
///  (`the_fallback_folder_leaves_room_for_a_socket_name`),
/// and it says what it holds without a word of this program's own invention.
pub(crate) const FALLBACK_FOLDER: &str = ".run";

/// What one command needs to reach or start a worktree's commit service.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ServiceHost {
    /// The account's runtime folder (`XDG_RUNTIME_DIR`),
    /// where the sockets live and which is emptied at logout,
    /// or the folder below the home that stands in for it (`runtime_directory`).
    pub(crate) runtime_dir: PathBuf,
    /// The account's state folder (`XDG_STATE_HOME`,
    /// else `~/.local/state`),
    /// where the services' journals live.
    pub(crate) state_dir: PathBuf,
    /// The wrapper's own executable,
    /// which is also the service's program.
    pub(crate) service_binary: PathBuf,
    /// The real Git the service runs.
    pub(crate) git: PathBuf,
    /// The worktree's instance name (`service_instance::instance_of`).
    pub(crate) instance: String,
    /// The worktree's own Git directory,
    /// written beside the socket so the sweep of removed worktrees knows whose service it is.
    pub(crate) git_dir: PathBuf,
}

impl ServiceHost {
    /// What:
    ///  The folder every worktree's socket sits in.
    /// Why:
    ///  The wrapper makes it private before a server listens in it,
    ///  and a person told where a service's files are reads this folder.
    pub(crate) fn socket_directory(&self) -> PathBuf {
        return self.runtime_dir.join(SOCKET_DIRECTORY);
    }

    /// The address this worktree's service listens at.
    pub(crate) fn socket(&self) -> PathBuf {
        return socket_path(self.runtime_dir.as_path(), self.instance.as_str());
    }

    /// The folder this worktree's service keeps its journal in.
    pub(crate) fn journal(&self) -> PathBuf {
        return journal_of(
            &self.state_dir.join(SERVICE_UNIT.current),
            self.instance.as_str(),
        );
    }

    /// What starting this worktree's service needs.
    /// Why:
    ///  The address is decided by `service_address_of_a_worktree.rs`,
    ///  which answers a socket file when the runtime directory's path fits one and the kernel's own name when it does not.
    pub(crate) fn server(&self) -> ServerToStart {
        let address: crate::service_server::Bind =
            crate::service_address_of_a_worktree::socket_address_of(
                self.runtime_dir.as_path(),
                self.instance.as_str(),
            );
        return ServerToStart {
            address,
            directory: self.socket_directory(),
            runtime_dir: self.runtime_dir.clone(),
            instance: self.instance.clone(),
            git_dir: self.git_dir.clone(),
            journal: self.journal(),
            git: self.git.clone(),
            program: self.service_binary.clone(),
        };
    }
}

/// What:
///  The account's state folder,
/// as the environment names it.
/// Why:
///   The journal's home must be the one earlier releases used,
/// which is `XDG_STATE_HOME` when it is set and not empty,
/// else `~/.local/state`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// stateDirOf(stateHome, home) // stateHome || home && join(home, '.local/state')
/// ```
pub(crate) fn state_dir_of(
    state_home: Option<&Path>,
    home: Option<&Path>,
) -> Option<PathBuf> {
    if let Some(named) = state_home
        && !named.as_os_str().is_empty()
    {
        return Some(named.to_path_buf());
    }
    let named: &Path = home?;
    return Some(named.join(".local").join("state"));
}

/// What:
///  The folder this account's commit services keep their sockets in when the environment names no runtime folder:
///  `.run` in the home directory.
/// Why:
///   A machine with no login session sets no `XDG_RUNTIME_DIR` (a container,
/// a service's own child,
///  a cron job),
///  and a commit must land there as it does anywhere else:
/// real Git commits there,
///  so this wrapper does.
/// The home is the one place an account has of its own that survives a reboot,
/// and `.run` is four characters,
///  which leaves a socket address the room it needs.
/// A folder the wrapper makes is private (0700);
/// the start sets that at every start (`service_server_start_by_the_wrapper.rs`).
/// An account with neither a named folder nor a home has nowhere of its own to put a socket,
/// and says so instead of guessing a folder that is not its
/// (`landing/service_route.rs`,
///  `NoRoute::NoRuntimeDirectory`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// runtimeDirectory({ named: process.env.XDG_RUNTIME_DIR, home: process.env.HOME }) // `${home}/.run` or undefined
/// ```
pub(crate) fn runtime_directory(
    named: Option<&Path>,
    home: Option<&Path>,
) -> Option<PathBuf> {
    if let Some(directory) = named
        && !directory.as_os_str().is_empty()
    {
        return Some(directory.to_path_buf());
    }
    // The home is the only folder an account certainly has; a folder named by nothing would be anyone's.
    let place: &Path = home?;
    return Some(place.join(FALLBACK_FOLDER));
}

/// Controls of the derived paths stay out of the release executable.
#[cfg(test)]
#[path = "service_host_of_a_worktree_tests.rs"]
mod tests;
