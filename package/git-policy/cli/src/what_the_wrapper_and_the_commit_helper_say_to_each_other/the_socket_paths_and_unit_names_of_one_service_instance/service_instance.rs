//! What:
//!  Which commit service instance belongs to a worktree:
//! the socket,
//!  the unit instances and the journal directory that its name gives.
//! Why:
//!  One service instance runs per worktree,
//! the way Bazel runs one server per workspace,
//! so a wait in one worktree (a foreign
//!  holder of its index lock,
//! a slow push) never delays another's commits.
//! The name itself,
//!  made from the worktree's own Git directory,
//! is `the_name_a_worktrees_service_instance_answers_to.rs`.
//! The name is a hash because an escaped path
//!  does not fit a unit name for an ordinary home directory,
//! and the hash is the same in the wrapper and in the service,
//!  which are built together.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const socket = join(runtimeDir, 'monochromatic-git-policy-cli', `${instanceOf(gitDir)}.sock`);
//! ```

use crate::waits_logs_names_and_checksums_used_everywhere::every_name_this_program_answers_to_and_keeps_on_disk::wrapper_names_old_and_new::SERVICE_UNIT;
/// The name of a worktree's instance,
/// which a socket and a unit instance are named from.
use crate::the_programs_a_machine_start_runs_and_the_dataset_it_reads::naming_the_commit_service_of_each_worktree_from_its_git_folder::the_name_a_worktrees_service_instance_answers_to::instance_of;
use std::path::{
    Path,
    PathBuf,
};

/// Directory of the sockets under the user's runtime directory.
pub const SOCKET_DIRECTORY: &str = SERVICE_UNIT.current;

/// The socket of the one service every worktree of an account shared until the release that gave each worktree its own.
/// A
///  service still listening here is asked to retire and its units are removed.
/// It is a file of the earlier program,
/// in the
///  earlier program's folder (`SERVICE_UNIT.earlier`,
/// tag `monochromatic-git-policy-cli-v0.5.34`,
/// `service_instance.rs` line
///  26),
/// and keeps that spelling;
/// a rename of this release's names does not reach it.
pub const LEGACY_SOCKET_RELATIVE: &str = "cli-git/service.sock";

/// The bytes of one socket address that hold a path name:
/// `sun_path` of `sockaddr_un`,
/// the zero byte that ends the name included.
/// Why:
///  The kernel counts this field in bytes and refuses a longer name,
/// which no wrapper setting can raise,
/// so a check made in the client has to count the same bytes.
/// Linux and the BSD systems agree on 108 (`sys/un.h`);
/// `one_socket_address_holds_a_name_of_the_longest_length_and_no_more` (`service_instance_tests.rs`) binds both sides of
///  the boundary,
/// so the number is the kernel's and not this doc's.
pub const SOCKET_ADDRESS_BYTES: usize = 108;

/// The longest path name one socket address can carry:
/// the field minus the zero byte that ends the name in it.
/// Why:
///  A name of exactly this many bytes fills the field and ends with the kernel's own zero;
/// one more byte has nowhere to put that zero,
/// and the kernel refuses it at the moment the name is bound.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LONGEST_SOCKET_PATH = 107;
/// ```
pub const LONGEST_SOCKET_PATH: usize = SOCKET_ADDRESS_BYTES - 1;

/// The socket of an instance under the user's runtime directory.
pub fn socket_path(
    runtime_dir: &Path,
    instance: &str,
) -> PathBuf {
    return runtime_dir
        .join(SOCKET_DIRECTORY)
        .join(format!("{instance}.sock"));
}

/// What:
///  The name of the per-user link the service unit runs,
/// directly inside the runtime directory.
/// Why:
///   The unit's text names this link,
/// not the absolute path of whichever release happened to provision first,
/// so an
///  upgrade,
/// a downgrade and two releases used in turn write one byte of the template instead of three absolute paths
///  (`doc/planning/git-wrapper-reload-remedy.md`):
/// the manager holds one text for the whole session and starts the
///  release the link names at that moment.
/// It sits in the runtime directory and not in the unit directory,
/// because the
///  manager reads every file of the unit directory as a possible unit,
/// and it is removed at logout with the runtime directory,
///  so
/// it starts nothing at login.
pub const PROGRAM_LINK: &str = "monochromatic-git-policy-cli-bin";

/// The per-user link the service unit's `ExecStart=` names.
pub fn program_link(runtime_dir: &Path) -> PathBuf {
    return runtime_dir.join(PROGRAM_LINK);
}

/// The folder the releases before this one wrote their notes in,
/// inside the directory the manager reads unit files from.
/// Why:
///   This release keeps its notes in the folder its instances' own files live in
/// (`service_files_of_a_stopped_instance_note_beside_socket.rs`),
/// and a path an earlier release's unit text names does not move with this release's notes:
/// it stays where that release wrote it.
pub(crate) const EARLIER_RELEASES_NOTES_FOLDER: &str =
    "monochromatic-git-policy-cli-worktree-notes";

/// What:
///  The bytes `socket_path` adds to the runtime directory it is given:
/// the separating slash,
/// the folder of the sockets,
/// another slash,
/// the instance name and `.sock`.
/// Why:
///   A person whose runtime directory is too long is told the longest one this program can serve,
/// and that number comes from this shape:
/// naming the shape once keeps the check and the longest directory from drifting apart.
/// A control holds this to `socket_path` over several directories and instances.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// socketPathSuffixBytes('3f9a…') // 67
/// ```
pub fn socket_path_suffix_bytes(instance: &str) -> usize {
    return 1 + SOCKET_DIRECTORY.len() + 1 + instance.len() + ".sock".len();
}

/// What:
///  The longest runtime directory whose socket path still fits one socket address,
/// in bytes.
/// Why:
///   The runtime directory is the part a person chooses (`XDG_RUNTIME_DIR`),
/// so it is the part a remedy can shorten.
/// For the instance names this program writes (32 hexadecimal digits) it is 40 bytes,
/// which is 26 fewer than the shortest runtime directory a systemd user session has (`/run/user/1000`,
///  14 bytes).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// longestRuntimeDirectory('3f9a…') // 40
/// ```
pub fn longest_runtime_directory(instance: &str) -> usize {
    return LONGEST_SOCKET_PATH.saturating_sub(socket_path_suffix_bytes(instance));
}

/// The socket of the worktree whose own Git directory is `git_dir`.
pub fn socket_for(
    runtime_dir: &Path,
    git_dir: &Path,
) -> PathBuf {
    return socket_path(runtime_dir, instance_of(git_dir).as_str());
}

/// The name of the socket unit instance of a worktree.
pub fn socket_unit_instance(instance: &str) -> String {
    return format!("{}@{instance}.socket", SERVICE_UNIT.current);
}

/// The name of the service unit instance of a worktree.
pub fn service_unit_instance(instance: &str) -> String {
    return format!("{}@{instance}.service", SERVICE_UNIT.current);
}

/// The name of the socket unit instance that the earlier release (`cli-git@<instance>.socket`) gave the same worktree.
/// The
///  instance is the same text as this release's:
/// both hash the real path of the worktree's own Git directory with the same
///  FNV-1a constants (tag `monochromatic-git-policy-cli-v0.5.34`,
/// `the_name_a_worktrees_service_instance_answers_to.rs`,
/// `instance_of` and `socket_unit_instance`),
///  so the earlier unit of one worktree is never the unit of another.
pub fn earlier_socket_unit_instance(instance: &str) -> String {
    return format!("{}@{instance}.socket", SERVICE_UNIT.earlier);
}

/// The name of the service unit instance that the earlier release gave the same worktree.
pub fn earlier_service_unit_instance(instance: &str) -> String {
    return format!("{}@{instance}.service", SERVICE_UNIT.earlier);
}

/// The socket file of the earlier release's unit for an instance (`ListenStream=%t/cli-git/%i.sock`),
/// which the manager makes
///  and removes.
pub fn earlier_socket_path(
    runtime_dir: &Path,
    instance: &str,
) -> PathBuf {
    return runtime_dir
        .join(SERVICE_UNIT.earlier)
        .join(format!("{instance}.sock"));
}

/// Instance controls stay out of the release executable.
#[cfg(test)]
#[path = "service_instance_tests.rs"]
mod tests;
