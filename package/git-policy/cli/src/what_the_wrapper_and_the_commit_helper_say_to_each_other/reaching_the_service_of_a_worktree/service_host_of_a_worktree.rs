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
//!  Nothing here writes a unit file or asks a reload:
//!  the one thing a manager gives is a cgroup of its own for the server,
//!  and whether this session has a manager of its own to ask is decided here,
//!  once,
//!  when a start is handed its server
//!  (`server_start_through_the_service_manager.rs` of the program library).
//!  A session that names no runtime directory uses the account's standard folder
//!  (`/run/user/<uid>`) when it is a folder of this account and closed to others,
//!  and otherwise gets a folder of its own under its home
//!  (`runtime_directory`),
//!  because a container,
//!  a service's own child and a cron job set none,
//!  and real Git commits on those machines,
//!  so this wrapper must,
//!  while a sandbox without the variable must reach the service the login session already started.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const host = { runtimeDir, stateDir, serviceBinary, git, instance, gitDir };
//! host.socket; host.journal; host.server;
//! ```

use crate::waits_logs_names_and_checksums_used_everywhere::every_name_this_program_answers_to_and_keeps_on_disk::wrapper_names_old_and_new::SERVICE_UNIT;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_socket_paths_and_unit_names_of_one_service_instance::service_instance::SOCKET_DIRECTORY;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_journal_folder_of_an_instance::journal_of;
/// Import the reader of one variable of an environment a command was handed.
/// What:
///  `environment_value` answers the value of one name in a list of name and value pairs.
/// Why:
///  A command's runtime directory and home are read from what it was handed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const value = environment[name];
/// ```
use crate::waits_logs_names_and_checksums_used_everywhere::environment_variables_for_git_children::environment_variables_for_git_children::environment_value;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::finding_starting_and_ending_the_commit_service_and_removing_the_scratch_tree_after_its_landing::service_server_start_what_a_start_needs::ServerToStart;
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

/// The permission bits that let an account other than the owner use a folder.
/// Why:
///  the standard runtime folder holds the account's sockets and its manager's own files,
///  so a folder another account can enter may be shared or redirected,
///  and this program uses it only when no such bit is set.
const PERMISSION_BITS_FOR_OTHERS: u32 = 0o077;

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
    /// The worktree's instance name (`the_name_a_worktrees_service_instance_answers_to::instance_of`).
    pub(crate) instance: String,
    /// The worktree's own Git directory,
    /// written beside the socket so the sweep of removed worktrees knows whose service it is.
    pub(crate) git_dir: PathBuf,
    /// What:
    ///  The runtime directory the environment named (`XDG_RUNTIME_DIR`),
    ///  and nothing when this program fell back to a folder of its own under the home.
    /// Why:
    ///  The enhancement asks a service manager only for the session whose bus this is,
    ///  so a folder this program fell back to is no session and is never asked
    ///  (`server_start_through_the_service_manager.rs` of the program library,
    ///  and issue 6293).
    pub(crate) named_runtime_dir: Option<PathBuf>,
    /// What:
    ///  The session bus address the environment gave this command (`DBUS_SESSION_BUS_ADDRESS`).
    /// Why:
    ///  The manager is found by that bus,
    ///  so its socket's directory is what says whether that manager belongs to this runtime directory at all.
    pub(crate) bus_address: Option<String>,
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
    ///  which answers a socket file when the runtime directory's path fits one and the kernel's own name when it does not,
    ///  and the manager this command may ask is decided here,
    ///  once,
    /// from the two session facts the environment gave.
    pub(crate) fn server(&self) -> ServerToStart {
        let address: crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::finding_starting_and_ending_the_commit_service_and_removing_the_scratch_tree_after_its_landing::service_server_socket_address::Bind =
            crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::finding_starting_and_ending_the_commit_service_and_removing_the_scratch_tree_after_its_landing::service_address_of_a_worktree::socket_address_of(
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
            manager:
                monochromatic_starting_and_watching_programs::starting_a_background_server_apart_from_the_command_that_needs_it::server_start_through_the_service_manager::manager_of_this_session(
                    self.named_runtime_dir.as_deref(),
                    self.runtime_dir.as_path(),
                    self.bus_address.as_deref(),
                ),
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
///  The standard runtime folder when `folder` is a directory of `account` with no permission bit for group or others,
///  and nothing otherwise.
/// Why:
///  Only such a folder is the account's own private runtime directory;
///  a folder of another account or one others may use could hand this program's sockets to another account.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function usableStandardRuntimeFolder(folder, account) {
///   const facts = stat(folder); // absent or unreadable: undefined
///   if (!facts.isDirectory() || facts.uid !== account) return undefined;
///   if ((facts.mode & 0o077) !== 0) return undefined;
///   return folder;
/// }
/// ```
#[cfg(unix)]
fn usable_standard_runtime_folder(
    folder: &Path,
    account: u32,
) -> Option<PathBuf> {
    // What:     `std::os::unix::fs::MetadataExt` adds the owner id and permission mode to file metadata.
    // Why:      the two facts that decide whether the standard folder belongs to this account alone are
    //           Unix metadata fields.
    use std::os::unix::fs::MetadataExt;
    // What:     the folder's metadata, or `None` when it is missing or cannot be read.
    // Why:      a folder that is not there is no standard runtime directory, which falls back to the home.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const facts = statSync(folder, { throwIfNoEntry: false });
    // ```
    let facts: std::fs::Metadata = std::fs::metadata(folder).ok()?;
    if !facts.is_dir() {
        return None;
    }
    if facts.uid() != account {
        return None;
    }
    if facts.mode() & PERMISSION_BITS_FOR_OTHERS != 0 {
        return None;
    }
    return Some(folder.to_path_buf());
}

/// What:
///  No usable standard runtime folder on a system without Unix file metadata.
/// Why:
///  `/run/user/<uid>` is a Unix convention,
///  and no such folder is chosen elsewhere.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function usableStandardRuntimeFolder(folder, account) { return undefined; }
/// ```
#[cfg(not(unix))]
fn usable_standard_runtime_folder(
    _folder: &Path,
    _account: u32,
) -> Option<PathBuf> {
    return None;
}

/// What:
///  This process's numeric account id on Unix,
///  and zero on a system without Unix account ids.
/// Why:
///  the standard runtime folder's owner is compared with the account this program runs as.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function currentAccount() { return process.geteuid(); }
/// ```
#[cfg(unix)]
fn current_account() -> u32 {
    return rustix::process::geteuid().as_raw();
}

/// What:
///  A stand-in account id on a system without Unix account ids.
/// Why:
///  no standard folder is chosen on such a system,
///  so the owner comparison never decides anything.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function currentAccount() { return 0; }
/// ```
#[cfg(not(unix))]
fn current_account() -> u32 {
    return 0;
}

/// What:
///  The runtime folder chosen from a named folder,
///  an injected standard folder candidate and an owner id.
/// Why:
///  The choice has four outcomes a control must reach with a folder of its own:
///  a named folder is obeyed,
///  a usable standard folder is kept,
///  and a missing,
///  other-account or open standard folder falls back to the home;
///  the owner id is injected so a control can test another account without becoming one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function runtimeDirectoryChosenFrom(named, home, standard, account) {
///   if (named && named !== '') return named;
///   if (standard && usableStandardFolder(standard, account)) return standard;
///   return home ? join(home, '.run') : undefined;
/// }
/// ```
pub(crate) fn runtime_directory_chosen_from(
    named: Option<&Path>,
    home: Option<&Path>,
    standard_folder: Option<&Path>,
    account: u32,
) -> Option<PathBuf> {
    if let Some(directory) = named
        && !directory.as_os_str().is_empty()
    {
        return Some(directory.to_path_buf());
    }
    if let Some(directory) = standard_folder
        && let Some(usable) = usable_standard_runtime_folder(directory, account)
    {
        return Some(usable);
    }
    // The home is the only folder an account certainly has; a folder named by nothing would be anyone's.
    let place: &Path = home?;
    return Some(place.join(FALLBACK_FOLDER));
}

/// What:
///  The folder this account's commit services keep their sockets in when the environment names no runtime folder:
///  the account's standard folder when it is usable,
///  and otherwise `.run` in the home directory.
/// Why:
///   A machine with no login session sets no `XDG_RUNTIME_DIR` (a container,
/// a service's own child,
///  a cron job),
///  and a commit must land there as it does anywhere else:
/// real Git commits there,
///  so this wrapper does.
///  A sandbox without the variable must reach the commit service a login session already started in `/run/user/<uid>`,
///  so that folder is used when it is there,
///  is a folder of this account,
///  and is closed to others
///  (issue 7253).
///  Where it is absent or fails one of those checks,
///  the home is the one place an account has of its own that survives a reboot,
///  and `.run` is four characters,
///  which leaves a socket address the room it needs.
/// A folder the wrapper makes is private (0700);
/// the start sets that at every start (`service_server_start_by_the_wrapper.rs`).
/// An account with neither a named folder,
///  a usable standard folder,
///  nor a home has nowhere of its own to put a socket,
/// and says so instead of guessing a folder that is not its
/// (`asking_the_commit_service_to_save_a_commit/sending_a_commit_request_to_the_service_and_starting_it/service_route.rs`,
///  `NoRoute::NoRuntimeDirectory`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// runtimeDirectory({ named: process.env.XDG_RUNTIME_DIR, standard: `/run/user/${uid}`, home: process.env.HOME }) // standard or `${home}/.run`
/// ```
pub(crate) fn runtime_directory(
    named: Option<&Path>,
    home: Option<&Path>,
) -> Option<PathBuf> {
    // What:     the standard folder candidate this build may use, and this process's account id to judge it.
    // Why:      the candidate comes from the one file that reads session places, so a test build names a
    //           folder of its own and never this machine's `/run/user/<uid>`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const standard = standardRuntimeFolder(); const account = geteuid();
    // ```
    let standard: Option<PathBuf> =
        crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::reaching_the_service_of_a_worktree::session_runtime_directory_and_bus_address::standard_runtime_folder();
    let account: u32 = current_account();
    return runtime_directory_chosen_from(named, home, standard.as_deref(), account);
}

/// What:
///  The same answer for a command handed its environment:
///  the two variables are read from that list,
///  not from this process.
///  `&[(OsString, OsString)]` is a borrowed list of name and value pairs,
///  each the bytes the system gave.
/// Why:
///  `service status` and `doctor` must find the service the commit path finds (issue 7253).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// runtimeDirectoryOfAnEnvironment(env) // runtimeDirectory(env.XDG_RUNTIME_DIR, env.HOME)
/// ```
pub(crate) fn runtime_directory_of_an_environment(
    environment: &[(std::ffi::OsString, std::ffi::OsString)]
) -> Option<PathBuf> {
    // What: the value of one name in the list, or nothing; `.map(PathBuf::from)` reads the value as a path.
    // Why:  the one function below judges an empty name itself.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const named = env.XDG_RUNTIME_DIR;
    // ```
    let named: Option<PathBuf> =
        environment_value(environment, "XDG_RUNTIME_DIR").map(PathBuf::from);
    return runtime_directory(
        named.as_deref(),
        home_of_an_environment(environment).as_deref(),
    );
}

/// What:
///  The home an environment names,
///  or nothing for none or an empty one.
/// Why:
///  An empty name would put a socket folder into whatever directory the command stands in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const home = env.HOME || undefined;
/// ```
pub(crate) fn home_of_an_environment(
    environment: &[(std::ffi::OsString, std::ffi::OsString)]
) -> Option<PathBuf> {
    return match environment_value(environment, "HOME") {
        Some(value) if !value.is_empty() => Some(PathBuf::from(value)),
        _ => None,
    };
}

/// What:
///  The same answer for this process:
///  the session's runtime directory,
///  then the fallbacks.
/// Why:
///  Every step that looks for a running service or its units looks where the commit path put them.
///  A library test build passes no home,
///  so it never looks below the account's own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// runtimeDirectoryOfThisSession() // runtimeDirectory(sessionRuntimeDirectory(), process.env.HOME)
/// ```
pub(crate) fn runtime_directory_of_this_session() -> Option<PathBuf> {
    let named: Option<PathBuf> =
        crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::reaching_the_service_of_a_worktree::session_runtime_directory_and_bus_address::runtime_directory();
    // `cfg!(test)` is true only in the library's own test build.
    let home: Option<PathBuf> = match cfg!(test) {
        true => None,
        false => match std::env::var_os("HOME") {
            Some(value) if !value.is_empty() => Some(PathBuf::from(value)),
            _ => None,
        },
    };
    return runtime_directory(named.as_deref(), home.as_deref());
}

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
/// function runtimeDirectoryOfServiceAddress(address, session): string | undefined
/// ```
pub(crate) fn runtime_directory_of_a_service_address(
    address: &crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::finding_starting_and_ending_the_commit_service_and_removing_the_scratch_tree_after_its_landing::service_server_socket_address::Bind
) -> Option<PathBuf> {
    // What: `if let` takes the path out of the address, and `?` leaves when a parent lacks.
    // Why:  only an address that is a socket file under `SOCKET_DIRECTORY` names a runtime folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (address.kind === 'path' && basename(dirname(address.path)) === SOCKET_DIRECTORY) return dirname(dirname(address.path));
    // ```
    if let crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::finding_starting_and_ending_the_commit_service_and_removing_the_scratch_tree_after_its_landing::service_server_socket_address::Bind::Path(socket) = address
        && let Some(folder) = socket.parent()
        && folder.file_name() == Some(std::ffi::OsStr::new(SOCKET_DIRECTORY))
        && let Some(runtime) = folder.parent()
    {
        return Some(runtime.to_path_buf());
    }
    return runtime_directory_of_this_session();
}

/// Controls of the derived paths stay out of the release executable.
#[cfg(test)]
#[path = "service_host_of_a_worktree_tests.rs"]
mod tests;
