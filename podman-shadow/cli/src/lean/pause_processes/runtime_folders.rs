//! What:
//! The process numbers that an existing `pause.pid` names,
//! in the runtime folders of the environment and in every one the processes of this account refer to.
//! Why:
//! A named pause process is the one the next Podman command of that folder joins,
//! and no process's environment is read to find the folder.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function namedByAPauseFile(env: PauseEnvironment, referredTo: Set<string>, ignored: string | undefined, deadline: Deadline): Set<number> // throws the reason
//! ```

/// The environment with the folders asked in every pass.
use super::{
    PauseEnvironment,
    runtime_folder_pause_file,
};
/// The run's deadline.
use monochromatic_old_leftover_removal::deadline::Deadline;
/// The set of numbers named and of folders already asked.
use std::collections::HashSet;
/// What:
///     `fs` is the standard library's file system module.
/// Why:
///     The files are read with it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as fs from 'node:fs'
/// ```
use std::fs;
/// The borrowed and the owned path.
use std::path::{
    Path,
    PathBuf,
};

/// Folders of the kernel's own file systems,
/// which hold no runtime folder.
const KERNEL_FOLDERS: [&str; 3] = ["/proc", "/sys", "/dev"];

/// What:
///     `fn named_by_a_pause_file(..) -> Result<HashSet<i32>, String>` asks every candidate folder for its `pause.pid`.
///     `ignored` is one file that does not count,
///     `Option<&Path>` being "that file,
///     or none".
/// Why:
///     A file that exists and cannot be read could name any pause process,
///     so it answers no set at all.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function namedByAPauseFile(env, referredTo, ignored?, deadline): Set<number> // throws
/// ```
pub(super) fn named_by_a_pause_file(
    environment: &PauseEnvironment<'_>,
    referred_to: &HashSet<PathBuf>,
    ignored: Option<&Path>,
    deadline: &Deadline,
) -> Result<HashSet<i32>, String> {
    let mut named: HashSet<i32> = HashSet::new();
    // Every folder already asked: a path's folders above it are asked once however many paths share them.
    let mut asked: HashSet<&Path> = HashSet::new();
    // The folders asked in every pass: one that denies the way is a reason to keep, so it is read without forgiving that.
    for folder in &environment.runtime_folders {
        asked.insert(folder.as_path());
        note_the_number(
            &runtime_folder_pause_file(folder),
            ignored,
            false,
            &mut named,
        )?;
    }
    for path in referred_to {
        if deadline.passed() {
            return Err(String::from(
                "the run's deadline passed while the runtime folders were read",
            ));
        }
        // What: `ancestors()` walks the path itself and then each folder above it.
        // Why: the path referred to may lie anywhere below a runtime folder.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (let dir = path; dir; dir = parent(dir)) { ... }
        // ```
        for folder in path.ancestors() {
            // What: `insert` answers false when the set held the value already.
            // Why: then every folder above it was asked too.
            if !asked.insert(folder) {
                break;
            }
            if is_kernel_folder(folder) {
                continue;
            }
            note_the_number(
                &runtime_folder_pause_file(folder),
                ignored,
                true,
                &mut named,
            )?;
        }
    }
    return Ok(named);
}

/// What:
///     `fn is_kernel_folder(folder: &Path) -> bool` says whether a folder lies in one of the kernel's file systems.
/// Why:
///     No runtime folder is there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isKernelFolder = (folder: string) => KERNEL_FOLDERS.some((k) => folder.startsWith(k))
/// ```
fn is_kernel_folder(folder: &Path) -> bool {
    for kernel in KERNEL_FOLDERS {
        if folder.starts_with(kernel) {
            return true;
        }
    }
    return false;
}

/// What:
///     `fn note_the_number(..) -> Result<(), String>` adds the number one `pause.pid` holds.
///     `()` is "no value":
///     only success or the reason.
/// Why:
///     Absent and unreadable are different answers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function noteTheNumber(file: string, ignored: string | undefined, forgiveDenied: boolean, into: Set<number>): void
/// ```
fn note_the_number(
    file: &Path,
    ignored: Option<&Path>,
    forgive_denied: bool,
    named: &mut HashSet<i32>,
) -> Result<(), String> {
    let text: String = match fs::read_to_string(file) {
        Ok(found) => found,
        // What: `matches!` is true when the value fits one of the listed shapes.
        // Why: no such file, a part of the path that is no folder, and a name too long are all "there is no such file".
        // A folder this account may not search, met only by walking up a path, is no runtime folder of this account.
        Err(error)
            if matches!(
                error.kind(),
                std::io::ErrorKind::NotFound
                    | std::io::ErrorKind::NotADirectory
                    | std::io::ErrorKind::InvalidFilename
            ) || (forgive_denied && error.kind() == std::io::ErrorKind::PermissionDenied) =>
        {
            return Ok(());
        }
        Err(error) => {
            return Err(format!("{} could not be read ({error})", file.display()));
        }
    };
    if let Some(other) = ignored
        && same_file(other, file)
    {
        return Ok(());
    }
    // What: `trim` drops surrounding spaces and line ends; `parse` answers the number or an error.
    // Why: a file that holds no number could be one still being written.
    let Ok(pid) = text.trim().parse::<i32>() else {
        return Err(format!("{} holds no process number", file.display()));
    };
    named.insert(pid);
    return Ok(());
}

/// What:
///     `fn same_file(a, b) -> bool` compares two paths with their links resolved.
/// Why:
///     The ignored file may be reached by another spelling.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const sameFile = (a: string, b: string) => realpathSync(a) === realpathSync(b)
/// ```
fn same_file(
    first: &Path,
    second: &Path,
) -> bool {
    // What: `canonicalize` resolves every link; `match` takes the pair of answers.
    // Why: a path that cannot be resolved is not shown to be the ignored one, so it counts as naming.
    return match (fs::canonicalize(first), fs::canonicalize(second)) {
        (Ok(one), Ok(other)) => one == other,
        _ => false,
    };
}
