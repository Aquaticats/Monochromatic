//! What:
//! Finds the real `podman` on `PATH` while passing over this shadow's own program,
//! every shadow program that carries the shared identity,
//! and every path an earlier shadow in the same chain already picked.
//! Why:
//! This shadow stands first on `PATH` under the name `podman`,
//! so a plain search would find this link again and run a ring without end.
//! Every candidate is judged by what its file is and by where a launcher record leads,
//! never by its path alone,
//! because a copy of the shadow can stand under another path.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function findInPath(name: string, pathVariable: Buffer, own: string, skip: string[]): string | undefined
//! ```

/// Import the process-environment module,
/// whose `split_paths` reads a PATH value as the platform's list.
use std::env;
/// Import the borrowed operating-system text type,
/// which carries bytes that are not valid UTF-8.
use std::ffi::{
    CString,
    OsStr,
};
/// Import the file-system module,
/// which follows links and opens a candidate for its identity check.
use std::fs;
/// Import the trait that turns a path into bytes for the system's execute-access call.
use std::os::unix::ffi::OsStrExt;
/// Import the borrowed and owned path types.
use std::path::{
    Path,
    PathBuf,
};

/// Import the check for a shadow identity in a candidate or through its launcher record.
use crate::identity::shadow_behind;

/// What:
/// `fn may_execute(path: &Path) -> bool` asks the system with `euidaccess` and `X_OK` whether this account may run
/// the candidate.
/// Why:
/// A mode of `0010` sets an execute bit for a group the owner is not in;
/// asking the kernel's own question gives the answer a shell's search would get.
fn may_execute(path: &Path) -> bool {
    let bytes: &[u8] = path.as_os_str().as_bytes();
    let text: CString = match CString::new(bytes) {
        Ok(value) => value,
        Err(_) => return false,
    };
    // What: `unsafe { libc::euidaccess(...) }` calls the C function that checks access for the effective account.
    // Why: the standard library has no wrapper for the execute question, and a NUL-free path is what the call reads.
    //
    // In TS you'd write (pseudocode):
    // // No equivalent: Node has no execute-access check.
    let answer: libc::c_int = unsafe { libc::euidaccess(text.as_ptr(), libc::X_OK) };
    return answer == 0;
}

/// What:
/// `fn is_runnable_candidate(candidate: &Path) -> bool` answers whether the candidate is an ordinary file this account
/// may run.
/// Why:
/// A folder,
/// a dangling link,
/// a socket and a file without execute permission are not programs;
/// `fs::metadata` follows a symbolic link so the file behind the link is what is judged.
fn is_runnable_candidate(candidate: &Path) -> bool {
    let metadata: fs::Metadata = match fs::metadata(candidate) {
        Ok(found) => found,
        Err(_) => return false,
    };
    if !metadata.is_file() {
        return false;
    }
    return may_execute(candidate);
}

/// What:
/// `pub fn find_in_path(name: &str, path_variable: impl AsRef<OsStr>, own: &Path, skip: &[PathBuf]) -> Option<PathBuf>`
/// searches the `PATH` value in its own order and answers the first runnable `name` that is not a shadow.
/// Why:
/// `own` is this shadow's resolved program and `skip` holds the resolved paths earlier shadows in the chain picked;
/// both are compared after resolving links,
/// so a link or launcher that leads back to the shadow is passed over.
pub fn find_in_path(
    name: &str,
    path_variable: impl AsRef<OsStr>,
    own: &Path,
    skip: &[PathBuf],
) -> Option<PathBuf> {
    for directory in env::split_paths(path_variable.as_ref()) {
        if directory.as_os_str().is_empty() {
            continue;
        }
        let candidate: PathBuf = directory.join(name);
        if !is_runnable_candidate(&candidate) {
            continue;
        }
        let resolved: PathBuf = match fs::canonicalize(&candidate) {
            Ok(found) => found,
            Err(_) => continue,
        };
        if resolved == own || skip.contains(&resolved) {
            continue;
        }
        if shadow_behind(&candidate).is_some() {
            continue;
        }
        return Some(candidate);
    }
    return None;
}

/// What:
/// The real program on `PATH`,
/// or else the one in the folders of the system.
/// `path_variable` is `None` when the caller handed over no `PATH`.
/// Why:
/// Whoever starts this shadow by its whole path wants podman,
/// whatever `PATH` it hands over,
/// and the installed podman would answer it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function findOnPathOrInTheSystem(name: string, path: string | undefined, system: string, own: string, skip: string[]): string | undefined {
///   return (path === undefined ? undefined : findInPath(name, path, own, skip)) ?? findInPath(name, system, own, skip);
/// }
/// ```
pub fn find_on_path_or_in_the_system(
    name: &str,
    path_variable: Option<&OsStr>,
    system_folders: &str,
    own: &Path,
    skip: &[PathBuf],
) -> Option<PathBuf> {
    // What: `if let Some(...) = a && let Some(...) = b` runs its block when both hold a value.
    // Why: a program on `PATH` always comes before one of the system.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const onPath = path === undefined ? undefined : findInPath(name, path, own, skip);
    // if (onPath !== undefined) return onPath;
    // ```
    if let Some(folders) = path_variable
        && let Some(found) = find_in_path(name, folders, own, skip)
    {
        return Some(found);
    }
    return find_in_path(name, system_folders, own, skip);
}
