//! What:
//! Answers whether Podman can open the pause process named by `pause.pid` from this user namespace,
//! and whether that process is one of Podman's pause processes.
//! Why:
//! Podman's own shortcut opens `/proc/<pid>/ns/user` and `/proc/<pid>/ns/mnt`,
//! and it reads `/proc/<pid>/environ` in a way that treats every error as "not a pause process";
//! this module makes the same reachability test without reading any process's environment.

/// Import the file-system calls for `/proc`.
use std::fs;
/// Import the open file type used to walk a user namespace upward.
use std::fs::File;
/// Import the descriptor traits the namespace parent call needs.
use std::os::fd::{
    AsRawFd,
    FromRawFd,
    OwnedFd,
};
/// Import the owner and file-identity fields of `/proc` entries.
use std::os::unix::fs::MetadataExt;
/// Import the borrowed and owned path types.
use std::path::{
    Path,
    PathBuf,
};

/// Import the facts the reachability test reads of the computer.
use super::PauseNoteCheck;

/// What:
/// `MOST_NESTED_USER_NAMESPACES: usize` is the kernel's own limit on how deeply user namespaces may nest
/// (`user_namespaces(7)`).
/// Why:
/// `usize` matches the standard library's container lengths and loop counters;
/// `u32` and `i32` are the sibling integer types for stored values rather than lengths.
/// Bounding the walk keeps a broken kernel answer from looping forever.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MOST_NESTED_USER_NAMESPACES = 32
/// ```
const MOST_NESTED_USER_NAMESPACES: usize = 32;

/// What:
/// `fn base_name(bytes: &[u8]) -> &[u8]` is what follows the last slash of a command argument.
/// Why:
/// `/usr/bin/podman` and `podman` are one program;
/// bytes are used because a command line need not be UTF-8.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const baseName = (a: Buffer) => a.subarray(a.lastIndexOf(47) + 1)
/// ```
fn base_name(bytes: &[u8]) -> &[u8] {
    return bytes
        .rsplit(|byte| return *byte == b'/')
        .next()
        .unwrap_or(bytes);
}

/// What:
/// `pub(super) fn is_pause_process(proc_folder: &Path, own_uid: u32) -> bool` says whether the process folder
/// belongs to this account and is one of Podman's pause processes by its program and arguments.
/// Why:
/// `/proc/<pid>/environ` is never read here;
/// Podman's pause process is `catatonit -P` or the `podman pause` fallback named in its own source
/// (`pkg/rootless/rootless_linux.c`,
/// `do_pause`).
/// An unrelated live process keeps the real program starting so Podman can clean a stale number itself.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isPauseProcess = (folder: string, ownUid: number): boolean => { /* comm and cmdline checks */ }
/// ```
pub(super) fn is_pause_process(
    proc_folder: &Path,
    own_uid: u32,
) -> bool {
    let Ok(metadata) = fs::metadata(proc_folder) else {
        return false;
    };
    if metadata.uid() != own_uid {
        return false;
    }
    let Ok(comm_text) = fs::read_to_string(proc_folder.join("comm")) else {
        return false;
    };
    let comm: &str = comm_text.trim();
    let Ok(raw_command_line) = fs::read(proc_folder.join("cmdline")) else {
        return false;
    };
    let arguments: Vec<&[u8]> = raw_command_line
        .split(|byte| return *byte == 0)
        .filter(|part| return !part.is_empty())
        .collect();
    if comm == "catatonit" {
        return arguments.len() == 2 && arguments[0] == b"catatonit" && arguments[1] == b"-P";
    }
    if comm == "podman pause" {
        return arguments.len() == 1 && base_name(arguments[0]) == b"podman";
    }
    return false;
}

/// What:
/// `fn same_namespace(left: &fs::Metadata, right: &fs::Metadata) -> bool` says whether two namespace handles name
/// the same kernel namespace.
/// Why:
/// A namespace is identified by its device and inode number,
/// which `/proc` puts on its `ns/*` handle.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const sameNamespace = (a: Stats, b: Stats) => a.dev === b.dev && a.ino === b.ino
/// ```
fn same_namespace(
    left: &fs::Metadata,
    right: &fs::Metadata,
) -> bool {
    return left.dev() == right.dev() && left.ino() == right.ino();
}

/// What:
/// `fn user_namespace_is_ours_or_below(check: &PauseNoteCheck, target: &File) -> bool` says whether `target`
/// names this process's user namespace or a user namespace below it.
/// Why:
/// Podman can enter a namespace of its own or one below it;
/// `NS_GET_PARENT` walks a namespace upward to the first user namespace,
/// where the kernel answers `EPERM` and the walk stops.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const usernsIsOursOrBelow = (check: PauseNoteCheck, target: File): boolean => { /* ioctl NS_GET_PARENT */ }
/// ```
fn user_namespace_is_ours_or_below(
    check: &PauseNoteCheck,
    target: &File,
) -> bool {
    let own_path: PathBuf = check.proc_root.join("self").join("ns").join("user");
    let Ok(own_metadata) = fs::metadata(own_path) else {
        return false;
    };
    let Ok(target_metadata) = target.metadata() else {
        return false;
    };
    if same_namespace(&own_metadata, &target_metadata) {
        return true;
    }
    let Ok(mut current) = target.try_clone() else {
        return false;
    };
    for _ in 0..MOST_NESTED_USER_NAMESPACES {
        let parent_fd: libc::c_int =
            unsafe { libc::ioctl(current.as_raw_fd(), libc::NS_GET_PARENT) };
        if parent_fd < 0 {
            return false;
        }
        let parent: File = File::from(unsafe { OwnedFd::from_raw_fd(parent_fd) });
        let Ok(parent_metadata) = parent.metadata() else {
            return false;
        };
        if same_namespace(&own_metadata, &parent_metadata) {
            return true;
        }
        current = parent;
    }
    return false;
}

/// What:
/// `pub(super) fn podman_can_reach_the_pause_process(check: &PauseNoteCheck, proc_folder: &Path) -> bool` opens the
/// same namespace handles Podman opens and asks whether its user namespace is ours or below ours.
/// Why:
/// Opening `ns/user` and `ns/mnt` is what Podman itself meets before it calls `check_stale_pause_pid`;
/// a pause process it can open and join or enter is not one this shadow may refuse.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const podmanCanReach = (check: PauseNoteCheck, folder: string): boolean => {
///   const user = tryOpen(`${folder}/ns/user`); const mnt = tryOpen(`${folder}/ns/mnt`);
///   return user !== undefined && mnt !== undefined && usernsIsOursOrBelow(check, user);
/// }
/// ```
pub(super) fn podman_can_reach_the_pause_process(
    check: &PauseNoteCheck,
    proc_folder: &Path,
) -> bool {
    let Ok(user_namespace) = File::open(proc_folder.join("ns").join("user")) else {
        return false;
    };
    if File::open(proc_folder.join("ns").join("mnt")).is_err() {
        return false;
    }
    return user_namespace_is_ours_or_below(check, &user_namespace);
}
