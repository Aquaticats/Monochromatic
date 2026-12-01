//! What:
//! Finds the real `pnpm` on PATH while skipping the shadow itself.
//! Why:
//! The shadow is first on PATH under the name `pnpm`,
//! so a plain PATH search would find the shadow again and run
//! itself forever.
//! Every candidate that resolves to this executable is skipped,
//! not only the first,
//! because a
//! repository directory and a global directory can both hold a link to it.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // real-binary.ts
//! export function findInPath(name: string, pathVariable: Buffer, skip: string): string | undefined { ... }
//! ```

/// Imports the process-environment module,
/// whose `split_paths` reads a list of folders from operating-system text.
/// Why:
/// A `PATH` value is a list of folders separated by this platform's own separator,
/// and the standard library's reading of that list is the rule the shadow follows.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No equivalent: this is Rust's own reading of the platform's path list.
/// ```
use std::env;

/// What:
/// `use std::ffi::OsStr;` imports the borrowed operating-system text type (siblings:
/// `&str`,
/// which must be valid UTF-8,
/// and `&[u8]`,
/// which carries no path meaning),
/// and `impl AsRef<OsStr>` in the signature below accepts any type that can lend itself in that form.
/// Why:
/// A `PATH` value may hold bytes that are not valid UTF-8,
/// and a `&str` cannot carry them (issue 6751).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No 1:1 equivalent: every Node string is text.
/// ```
use std::ffi::OsStr;

/// Imports the file-system module (resolves symlinks,
/// reads permissions).
use std::fs;

/// What:
/// `use std::os::unix::fs::PermissionsExt;` imports a trait (a named bundle of methods that types opt into,
/// like a
/// TS interface) that makes `.mode()` available on file permissions.
/// Why:
/// The execute bits live in the Unix mode number.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No equivalent: in TS `stats.mode` is always available.
/// ```
use std::os::unix::fs::PermissionsExt;

/// Imports the borrowed and owned path types.
use std::path::{
    Path,
    PathBuf,
};

/// Imports the check that tells a shadow,
/// of any version,
/// from a real tool.
use crate::shadow_identity::shadow_behind;

/// What:
/// `const EXECUTE_BITS: u32 = 0o111;` is an unsigned 32-bit integer (siblings:
/// `i32`,
/// `u64`).
/// The `0o` prefix writes
/// it in base 8:
/// the owner,
/// group and other execute bits.
/// Why:
/// A file is runnable when any of those bits is set;
/// `u32` because `.mode()` returns that type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const EXECUTE_BITS = 0o111;
/// ```
const EXECUTE_BITS: u32 = 0o111;

/// What:
/// `fn is_executable_file(path: &Path) -> bool` is a private function over a borrowed path.
/// Why:
/// The search must ignore directories,
/// missing files and files without an execute bit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isExecutableFile(path: string): boolean { return statSync(path, { throwIfNoEntry: false })?.isFile() === true && (statSync(path).mode & 0o111) !== 0; }
/// ```
fn is_executable_file(path: &Path) -> bool {
    if !path.is_file() {
        return false;
    }
    // `fs::metadata(path)` returns a `Result`; `if let Ok(metadata)` runs the block only on success.
    if let Ok(metadata) = fs::metadata(path) {
        return (metadata.permissions().mode() & EXECUTE_BITS) != 0;
    }
    return false;
}

/// What:
/// `pub fn find_in_path(name: &str, path_variable: impl AsRef<OsStr>, skip: &[PathBuf]) -> Option<PathBuf>` takes three
/// borrowed inputs and returns `Some(path)` when found,
/// `None` when not.
/// `Option` is Rust's "value or nothing" (a TS
/// `T | undefined`).
/// `&[PathBuf]` is a borrowed view of a list of owned paths (siblings:
/// `Vec<PathBuf>`,
/// the owned list).
/// `impl AsRef<OsStr>` is a trait bound,
/// a promise the caller's type meets:
/// the list may arrive as `&OsStr`,
/// `&OsString`,
/// `&str` or `&String`,
/// and every one of them can lend itself as operating-system text.
/// Why:
/// `skip` holds resolved paths the loop must never return:
/// the shadow's own executable,
/// and every candidate an earlier
/// shadow instance already picked (`guard.rs`),
/// because a launcher or other link that leads back to the shadow resolves to
/// a path that is not the shadow's own.
/// `PathBuf` (owned) and not `&Path` (borrowed) because the result outlives the
/// borrowed inputs.
/// The list is not `&str` because a value the environment holds may carry bytes that are not valid UTF-8,
/// and `&str` cannot carry them (issue 6751);
/// a bound and not `&OsStr` alone so a caller holding text (`&str`) or owned bytes (`&OsString`) calls it directly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function findInPath(name: string, pathVariable: Buffer, skip: string[]): string | undefined
/// ```
pub fn find_in_path(
    name: &str,
    path_variable: impl AsRef<OsStr>,
    skip: &[PathBuf],
) -> Option<PathBuf> {
    // What:     `path_variable.as_ref()` takes the loan the bound promises and answers it as `&OsStr`;
    // `env::split_paths(...)` splits it at this platform's own separator (`:` on Linux)
    // and answers one entry at a time as an owned `PathBuf`, with each entry's bytes handed over untouched,
    // so a value that is not valid UTF-8 splits into the same entries a shell would read.
    // Why:      The list's separator is the platform's rule, and its reading is the standard library's rather than a
    // second rule of ours (issue 6751).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const directory of splitPaths(pathVariable)) {
    // ```
    for directory in env::split_paths(path_variable.as_ref()) {
        // What:     `directory.as_os_str().is_empty()` asks whether this entry holds no bytes at all; `.as_os_str()`
        // lends the entry in the borrowed form, and `.is_empty()` answers the question in one word.
        // Why:      An empty PATH entry means the current directory in a shell; the shadow ignores it on purpose,
        // because the folder a command is run from would then choose the program that runs.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (directory.length === 0) continue;
        // ```
        if directory.as_os_str().is_empty() {
            continue;
        }
        // What:     `directory.join(name)` appends the file name to the entry, giving an owned `PathBuf`.
        // Why:      This is the full path of the candidate program.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const candidate: string = path.join(directory, name);
        // ```
        let candidate: PathBuf = directory.join(name);
        // What:     `is_executable_file(&candidate)` asks whether that path is a file this user may run; `!` in front
        // turns a `false` answer into the `continue` below.
        // Why:      A folder, a missing name and a file without an execute bit are all passed over.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (!isExecutableFile(candidate)) continue;
        // ```
        if !is_executable_file(&candidate) {
            continue;
        }

        // `fs::canonicalize(&candidate)` resolves every symlink to the final path, so every link to the shadow
        // resolves to the one executable and is recognized under whatever name it was found. The `&&` joins two
        // conditions inside one `if let`.
        if let Ok(resolved) = fs::canonicalize(&candidate)
            && skip.contains(&resolved)
        {
            continue;
        }

        // A candidate that is a shadow of any version, or a launcher that leads to one, is skipped without being started:
        // what a file is does not depend on its path (`shadow_identity.rs`).
        if shadow_behind(&candidate).is_some() {
            continue;
        }

        // `Some(candidate)` wraps the found path in the present case of `Option`: the first real pnpm in PATH order wins.
        return Some(candidate);
    }
    return None;
}
