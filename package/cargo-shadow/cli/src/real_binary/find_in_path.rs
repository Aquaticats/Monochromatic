//! What:
//! The search of `PATH` for the real tool,
//! skipping this program itself and every candidate an earlier shadow instance already picked.
//! Why:
//! The shadow is first on `PATH` under the name `cargo`,
//! so a plain search would find the shadow again and run itself forever.
//! The list is read as operating-system text and split at this platform's separator,
//! so an entry whose bytes are not valid UTF-8 is an entry like any other and never costs the rest of the list
//! (issue 6802).
//! Split out of `real_binary.rs`,
//! which still asks these functions and re-exports them,
//! so the path a caller names is the one it named before.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // real_binary/find_in_path.ts
//! export function findInPath(name: string, pathVariable: Buffer, skip: string[]): string | undefined
//! ```

/// Imports the process-environment module for the two functions this search needs:
/// `split_paths`,
/// which splits a path list at this platform's own separator,
/// and the module's own reading of a variable.
/// Why:
/// The separator is the platform's rule,
/// and an entry's bytes are handed over untouched as operating-system text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { delimiter } from 'node:path';
/// ```
use std::env;
/// Imports the file-system module (resolves symlinks,
/// reads permissions).
use std::fs;
/// Imports the borrowed operating-system text type,
/// which is how the list and its entries arrive.
/// Why:
/// `&str` cannot carry the bytes of an entry that is not text (issue 6802).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No equivalent: a Node string is UTF-16 text, and the byte form is a Buffer.
/// ```
use std::ffi::OsStr;
/// Imports the trait that adds `mode` to file permissions,
/// which is where the execute bits live.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // `stats.mode` is always available in Node.
/// ```
use std::os::unix::fs::PermissionsExt;
/// Imports the borrowed and owned path types.
use std::path::{
    Path,
    PathBuf,
};

/// Imports the identity helpers of the module this one was split from.
/// Why:
/// A skip is decided on file identity,
/// never on a pathname alone,
/// so the search reads the same numbers the check does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { hasSkippedIdentity, identityOf, leadsBackTo, runningImageIdentity } from './index.ts';
/// ```
use super::{
    has_skipped_identity,
    identity_of,
    leads_back_to,
    running_image_identity,
};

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
/// `pub fn find_in_path(name: &str, path_variable: impl AsRef<OsStr>, skip: &[PathBuf]) -> Option<PathBuf>` takes three borrowed
/// inputs and returns `Some(path)` when found,
/// `None` when not.
/// `Option` is Rust's "value or nothing" (a TS
/// `T | undefined`).
/// `&[PathBuf]` is a borrowed view of a list of owned paths (siblings:
/// `Vec<PathBuf>`,
/// the owned list).
/// `impl AsRef<OsStr>` is a promise about the argument's type:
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
/// The list is not `&str` because a value the caller's environment holds may carry bytes that are not valid text,
/// and `&str` cannot carry them (issue 6802);
/// a bound rather than `&OsStr` alone so a caller holding text or an owned value calls it directly.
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
    return find_in_path_with_image(name, path_variable, skip, running_image_identity());
}

/// What:
/// `pub fn find_in_path_with_image(name, path_variable, skip, image) -> Option<PathBuf>` is `find_in_path` with the identity of the
/// running executable image given.
/// Why:
/// The identity of the image that is running comes from the open image,
/// not from a pathname:
/// an installer may replace the installed
/// path while the shadow runs,
/// after which the path names another file (or reads with a ` (deleted)` suffix) and a hard link of the
/// image still on PATH would not be recognized.
/// A test gives the identity it took before such a replacement.
/// The list is taken as operating-system text for the reason `find_in_path` gives.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function findInPathWithImage(name: string, pathVariable: Buffer, skip: string[], image: [bigint, bigint] | undefined): string | undefined
/// ```
pub fn find_in_path_with_image(
    name: &str,
    path_variable: impl AsRef<OsStr>,
    skip: &[PathBuf],
    image: Option<(u64, u64)>,
) -> Option<PathBuf> {
    // The skipped executables by file identity: a hard link to the shadow resolves to another pathname than the shadow's own and is
    // still the same file, so the pathname alone cannot tell it (certification, third pass); the running image is one of them.
    let mut skipped: Vec<(u64, u64)> = Vec::new();
    for path in skip {
        if let Some(found) = identity_of(path) {
            skipped.push(found);
        }
    }
    skipped.extend(image);
    // What: `env::split_paths(path_variable.as_ref())` takes the loan the bound promises, reads it as `&OsStr`,
    // and splits it at
    // this platform's own separator (`:` on Linux). Each entry's bytes are handed over untouched, one entry at a time,
    // as an
    // owned `PathBuf`.
    // Why: The separator is the platform's rule,
    // and its reading is the standard library's rather than a second rule of ours;
    // a value that is not valid text splits into the same entries a shell would read (issue 6802).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const directory of pathVariable.split(delimiter)) {
    // ```
    for directory in env::split_paths(path_variable.as_ref()) {
        // What: `directory.as_os_str().is_empty()` asks whether this entry holds no bytes at all.
        // Why: An empty PATH entry means the current directory in a shell; the shadow ignores it on purpose,
        // because that folder
        // is the one the cargo command was pointed at,
        // and a plain file named `cargo` there would become the program that runs it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (directory.length === 0) continue;
        // ```
        if directory.as_os_str().is_empty() {
            continue;
        }
        // What: `directory.join(name)` appends the file name to the entry, giving an owned `PathBuf`.
        // Why: This is the full path of the candidate tool.
        let candidate: PathBuf = directory.join(name);
        if !is_executable_file(&candidate) {
            continue;
        }

        // `fs::canonicalize(&candidate)` resolves every symlink to the final path, so every link to the shadow
        // resolves to the one executable and is recognized under whatever name it was found. The `&&` joins two
        // conditions inside one `if let`.
        if has_skipped_identity(&candidate, &skipped) {
            continue;
        }
        if let Ok(resolved) = fs::canonicalize(&candidate)
            && (skip.contains(&resolved) || leads_back_to(&resolved, skip, &skipped))
        {
            continue;
        }

        // A candidate that is a shadow of any version, or a launcher that leads to one, is skipped without being started:
        // what a file is does not depend on its path or its version (`shadow_identity.rs`).
        if crate::shadow_identity::shadow_behind(&candidate).is_some() {
            continue;
        }

        // `Some(candidate)` wraps the found path in the present case of `Option`: the first real cargo in PATH order wins.
        return Some(candidate);
    }
    return None;
}
