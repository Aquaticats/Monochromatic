//! What:
//! Whether a process is a pause process of this account,
//! or a command of Podman that has joined no namespace,
//! by its owner,
//! its program and its arguments.
//! Why:
//! Only what is shown here is ever signalled.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function kindOf(env, folder: string, status: string, name: string, args: Buffer[]): Kind
//! export function isPodmanClient(name: string, args: Buffer[]): boolean
//! ```

/// The environment with the system's programs.
use super::PauseEnvironment;
/// The reader of one field of a status text.
use monochromatic_old_leftover_removal::process_table::status_field;
/// What:
///     `fs` is the standard library's file system module.
/// Why:
///     The program a process runs is a link and a file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as fs from 'node:fs'
/// ```
use std::fs;
/// What:
///     `MetadataExt` reads the device and inode numbers of a file.
/// Why:
///     They say whether two paths are one file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `stats.dev`, `stats.ino`
/// ```
use std::os::unix::fs::MetadataExt;
/// What:
///     `Path` is a borrowed file system path and `PathBuf` an owned one.
/// Why:
///     The programs are paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Path = string
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// The names in a status file of the programs that may be,
/// or may be starting,
/// Podman's work.
/// Why:
/// Such a process whose namespaces cannot be read,
/// or that has not joined a namespace,
/// keeps everything.
pub(super) const PODMAN_PROGRAM_NAMES: [&str; 5] =
    ["podman", "podman-remote", "buildah", "conmon", "catatonit"];

/// The programs whose command may join a namespace later,
/// by the name of their first argument.
const PODMAN_CLIENT_NAMES: [&str; 3] = ["podman", "podman-remote", "buildah"];

/// The name a pause process gives itself when no `catatonit` is installed (`do_pause` of Podman's `rootless_linux.c`).
const FALLBACK_PAUSE_NAME: &str = "podman pause";

/// The suffix `/proc` puts after the path of a file that was removed.
const DELETED_SUFFIX: &str = " (deleted)";

/// What a process is to this pass.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum Kind {
    /// Shown by its owner,
    /// program and arguments to be a pause process of this account.
    Pause,
    /// Named like one and not shown to be one.
    NamedLikeOne,
    /// Anything else.
    Other,
}

/// What:
///     `fn base_name(argument: &[u8]) -> &[u8]` is what follows the last slash.
///     `&[u8]` is a borrowed run of bytes.
/// Why:
///     `/usr/bin/podman` and `podman` are one program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const baseName = (a: Buffer) => a.subarray(a.lastIndexOf(47) + 1)
/// ```
fn base_name(argument: &[u8]) -> &[u8] {
    return argument.rsplit(is_slash).next().unwrap_or(argument);
}

/// Whether a byte separates the parts of a path.
fn is_slash(byte: &u8) -> bool {
    return *byte == b'/';
}

/// What:
///     `pub(super) fn is_podman_client(..) -> bool` says whether this process is a `podman` or `buildah` command.
/// Why:
///     One that still stands in this run's user namespace may be about to join any of them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isPodmanClient = (name: string, args: Buffer[]) => CLIENTS.includes(name) || CLIENTS.includes(baseName(args[0]))
/// ```
pub(super) fn is_podman_client(
    name: &str,
    arguments: &[Vec<u8>],
) -> bool {
    let first: &[u8] = match arguments.first() {
        Some(argument) => base_name(argument),
        None => &[],
    };
    for client in PODMAN_CLIENT_NAMES {
        if client == name || client.as_bytes() == first {
            return true;
        }
    }
    return false;
}

/// What:
///     `pub(super) fn kind_of(..) -> Kind` decides whether a process is a pause process of this account,
///     by its owner,
///     its program and its arguments.
/// Why:
///     Nothing else is ever signalled,
///     and anything not read keeps it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function kindOf(env, folder, status, name, args): 'pause' | 'namedLikeOne' | 'other'
/// ```
pub(super) fn kind_of(
    environment: &PauseEnvironment<'_>,
    folder: &Path,
    status: &str,
    name: &str,
    arguments: &[Vec<u8>],
) -> Kind {
    let (programs, arguments_match): (&[PathBuf], bool) = if name == "catatonit" {
        // What: `==` on a list compares it item by item; `b"catatonit"` is the bytes of a text.
        // Why: Podman executes it with exactly these (`rootless_linux.c`, `do_pause`); a pod's infra container has `/catatonit`.
        let exact: bool =
            arguments.len() == 2 && arguments[0] == b"catatonit" && arguments[1] == b"-P";
        (&environment.catatonit_programs, exact)
    } else if name == FALLBACK_PAUSE_NAME {
        let exact: bool = arguments.len() == 1 && base_name(&arguments[0]) == b"podman";
        (&environment.podman_programs, exact)
    } else {
        return Kind::Other;
    };
    // What: the `Uid:` line holds the real, effective, saved and file user ids.
    // Why: all four are this account for a process this account may claim as its own.
    let mut owned: bool = false;
    if let Some(ids) = status_field(status, "Uid") {
        owned = true;
        for id in ids.split_whitespace() {
            owned &= id.parse::<u32>().ok() == Some(environment.own_uid);
        }
    }
    if owned && arguments_match && runs_one_of(folder, programs) {
        return Kind::Pause;
    }
    return Kind::NamedLikeOne;
}

/// What:
///     `fn runs_one_of(..) -> bool` says whether the program the process runs is one of the system's:
///     the same file,
///     or a file that was removed from one of their paths,
///     as an upgrade does.
/// Why:
///     A program of another place with the same name is not Podman's pause process.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function runsOneOf(folder: string, programs: string[]): boolean
/// ```
fn runs_one_of(
    folder: &Path,
    programs: &[PathBuf],
) -> bool {
    let link: PathBuf = folder.join("exe");
    let Ok(target) = fs::read_link(&link) else {
        return false;
    };
    // What: `strip_suffix` answers the text without its ending, or nothing when it does not end so.
    // Why: an upgraded program's path carries the mark of a removed file.
    let removed_from: Option<&str> = match target.to_str() {
        Some(text) => text.strip_suffix(DELETED_SUFFIX),
        None => None,
    };
    // What: `file_of` follows the link to the file the process runs.
    // Why: device and inode name one file whatever path led to it.
    let running: Option<(u64, u64)> = file_of(&link);
    for program in programs {
        if removed_from == program.to_str() && removed_from.is_some() {
            return true;
        }
        let installed: Option<(u64, u64)> = file_of(program);
        if installed.is_some() && installed == running {
            return true;
        }
    }
    return false;
}

/// What:
///     `fn file_of(path: &Path) -> Option<(u64, u64)>` is the device and inode of the file a path leads to,
///     through every link.
///     `(u64, u64)` is a pair of numbers.
/// Why:
///     Two paths are one program when these are equal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const fileOf = (path: string): [number, number] | undefined => { const s = statSync(path); return [s.dev, s.ino] }
/// ```
fn file_of(path: &Path) -> Option<(u64, u64)> {
    let found: fs::Metadata = fs::metadata(path).ok()?;
    return Some((found.dev(), found.ino()));
}
