//! What:
//! Finds the real tool on PATH while skipping the shadow itself.
//! Why:
//! The shadow is first on PATH under the real tool's name,
//! so a plain PATH search would find the shadow again and run itself forever.
//! The search answers the first candidate this user may execute,
//! which is the candidate a shell and `execvp` would run,
//! so a file whose execute bits belong to another user never ends a search (issue 6774).
//! The list itself is read as operating-system text and split at this platform's separator,
//! so an entry whose bytes are not valid UTF-8 is an entry like any other
//! and never costs the rest of the list (issue 6775).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // real-binary.ts
//! export function findInPath(name: string, pathVariable: string, skip: string): string | undefined { ... }
//! ```

/// What:
/// `use std::ffi::CString;` imports the type that holds a NUL-terminated byte buffer,
/// which is how a C function reads a file name.
/// Its sibling `String` refuses bytes that are not UTF-8 and keeps no terminator,
/// and `OsString` keeps arbitrary bytes but adds none.
/// Why:
/// The access check below is a C function,
/// so the path has to arrive as a buffer ending in a NUL byte.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No equivalent: Node converts a string to a C buffer inside each call.
/// ```
use std::ffi::CString;

/// What:
/// `use std::ffi::OsStr;` imports the borrowed form of operating-system text:
/// the read-only view of a value whose bytes need not be valid UTF-8.
/// Its owned sibling is `OsString`,
/// and the text type `String` only holds valid UTF-8.
/// Why:
/// `PATH` arrives as operating-system text,
/// so the lookup takes it in that shape and never converts it to `String`:
/// the conversion is what refused a list holding bytes that are not text (issue 6775).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No equivalent: a Node string is UTF-16 text, and the byte form is a Buffer.
/// ```
use std::ffi::OsStr;

/// What:
/// `use std::env;` imports the process-environment module for one function,
/// `split_paths`,
/// which splits a path list at this platform's own separator.
/// Why:
/// The colon-separated list is the platform's rule rather than ours to re-spell,
/// and the standard library's splitter reads the value's bytes and answers one entry at a time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { delimiter } from 'node:path';
/// ```
use std::env;

/// What:
/// `use std::fs;` brings the standard library's file-system module into scope under the name `fs`.
/// Why:
/// We ask whether a candidate is a regular file and resolve symlinks below.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as fs from 'node:fs';
/// ```
use std::fs;

/// What:
/// `use std::os::unix::ffi::OsStrExt;` imports a trait
/// (a named bundle of methods,
/// like a TS interface,
/// that types can opt into).
/// Importing it makes `.as_bytes()` available on operating-system text,
/// which gives the path's exact bytes.
/// Why:
/// The access check needs the path's bytes,
/// and a conversion through `String` would mangle a name that is not valid UTF-8.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No equivalent: a Node path is already a byte buffer.
/// ```
use std::os::unix::ffi::OsStrExt;

/// What:
/// Imports `Path` (a borrowed read-only file path)
/// and its sibling `PathBuf` (the owned growable one).
/// Why:
/// `Path` is for arguments we only read,
/// and `PathBuf` is for the path we hand back to the caller to keep.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // TS uses plain strings for both.
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// Imports the check that tells a shadow,
/// of any version,
/// from a real tool.
use crate::shadow_identity::shadow_behind;

/// What:
/// `fn may_the_caller_execute(path: &Path) -> bool` declares a private function over a borrowed read-only path
/// that answers true when this process's effective user is allowed to execute the file.
/// Why:
/// The kernel decides that right from the whole of the file's state
/// (the owner's bits when the caller is the owner,
/// the group's when the caller is in the file's group,
/// otherwise other users',
/// and a file system mounted without execution),
/// and no reading of the mode number alone gives the same answer:
/// a mode of `011` sets execute bits for two classes of user the caller is not in,
/// so a test of "any execute bit" says yes where the kernel says no.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function mayTheCallerExecute(path: string): boolean { return accessSync(path, fs.constants.X_OK) === 0; }
/// ```
pub(crate) fn may_the_caller_execute(path: &Path) -> bool {
    // What:     `path.as_os_str().as_bytes()` reads the path's exact bytes, and `CString::new(...)` copies them into
    // an owned buffer with a NUL byte appended. It answers `Result`: `Ok(buffer)` on success and `Err` when the
    // bytes already hold a NUL, which no file name can.
    // Why:      The C function below reads a NUL-terminated buffer and nothing else.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let buffer: Buffer;
    // try { buffer = Buffer.from(path + '\0'); } catch { return false; }
    // ```
    let nul_terminated: Result<CString, std::ffi::NulError> =
        CString::new(path.as_os_str().as_bytes());

    // What:     `match ... { Ok(text) => text, Err(_) => return false }` takes the buffer out of the `Result`, and
    // leaves the function with `false` in the failure case; `Err(_)` throws the error value away unread.
    // Why:      A path that cannot be passed to the check has no candidate behind it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let cPath: Buffer;
    // if (nulTerminated.ok) { cPath = nulTerminated.value; } else { return false; }
    // ```
    let c_call_path: CString = match nul_terminated {
        Ok(text) => text,
        Err(_) => return false,
    };

    // What:     `unsafe { ... }` is a block inside which the compiler stops checking memory safety, because it cannot
    // see inside C code. `libc::euidaccess(c_call_path.as_ptr(), libc::X_OK)` asks the C library's `euidaccess`,
    // which is `access(2)` with the effective user and group rather than the real ones; `libc::X_OK` is its "may
    // this be executed" mode. It answers 0 when the caller may execute the file and -1 when it may not.
    // Why:      This is the system's own answer to the question the kernel asks at `execve`,
    // and no reimplementation of the mode bits gives it for a set-user-identifier file, an ACL or a file system
    // that records no permissions.
    // Gotcha:   `unsafe` does not mean the call is dangerous here; it means the compiler cannot prove it safe.
    // SAFETY: the pointer is a NUL-terminated buffer this function owns, and the mode is a constant.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const answer = nativeEuidAccess(cPath, X_OK);
    // ```
    let answer: libc::c_int = unsafe { libc::euidaccess(c_call_path.as_ptr(), libc::X_OK) };

    // What:     `answer == 0` is true when the caller may execute the file, and it is the tail expression, so it is
    // the answer.
    // Why:      Hand the yes-or-no form of the system's answer to the search below.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return answer === 0;
    // ```
    return answer == 0;
}

/// What:
/// `pub fn find_in_path(...) -> Option<PathBuf>` declares a public function with three borrowed inputs
/// (`&str` text slices,
/// the path list and a `&Path`) that returns an `Option<PathBuf>`:
/// `Some(path)` when found and `None` when not (Rust's replacement for returning `undefined`).
/// `PathBuf` is the owned path (the sibling `&Path` is the borrowed one).
/// `impl AsRef<OsStr>` is a trait bound,
/// a promise the caller's type meets:
/// the list may arrive as `&OsStr`,
/// `&OsString`,
/// `&str` or `&String`,
/// and every one of them can lend itself as operating-system text.
/// Why:
/// The `link` subcommand calls it once per shadowed name,
/// and the shadow mode calls it for the real tool.
/// The list is not `&str` because a value the caller's environment holds may carry bytes that are not valid UTF-8,
/// and `&str` cannot carry them (issue 6775);
/// a bound and not `&OsStr` alone so a caller holding text (`&str`) or owned bytes (`&OsString`) calls it directly.
/// `skip` is the shadow executable's own canonical path,
/// so the loop never returns the shadow.
/// The result is `PathBuf` and not `&Path` because it outlives the borrowed inputs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function findInPath(name: string, pathVariable: Buffer, skip: string): string | undefined {
///   for (const directory of pathVariable.split(':')) {
///     if (directory === '') continue;
///     const candidate = path.join(directory, name);
///     if (!fs.statSync(candidate, { throwIfNoEntry: false })?.isFile()) continue;
///     if (!mayTheCallerExecute(candidate)) continue;
///     if (fs.realpathSync(candidate) === skip) continue;
///     if (shadowBehind(candidate) !== undefined) continue;
///     return candidate;
///   }
///   return undefined;
/// }
/// ```
pub fn find_in_path(
    name: &str,
    path_variable: impl AsRef<OsStr>,
    skip: &Path,
) -> Option<PathBuf> {
    // What:     `path_variable.as_ref()` takes the loan the bound promises and answers it as `&OsStr`;
    // `env::split_paths(...)` splits that at this platform's own separator (`:` on Linux)
    // and answers one entry at a time as an owned `PathBuf`, with each entry's bytes handed over untouched,
    // so a value that is not valid UTF-8 splits into the same entries a shell would read.
    // Why:      The list's separator is the platform's rule, and its reading is the standard library's rather than a
    // second rule of ours (issue 6775).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const directory of pathVariable.split(delimiter)) {
    // ```
    for directory in env::split_paths(path_variable.as_ref()) {
        // What:     `directory.as_os_str().is_empty()` asks whether this entry holds no bytes at all; `.as_os_str()`
        // lends the entry in the unowned form, and `.is_empty()` answers the question in one word.
        // Why:      A shell and `execvp` read an empty entry as the folder the search stands in, and the shadow skips
        // it on purpose: the folder a search is pointed at would otherwise choose the program that runs the search,
        // so a plain file named `grep` (`grep needle .` in a downloads folder) would become the tool.
        // This is a deliberate difference from a shell, and the one case it loses is a tool reachable only through
        // the empty entry: a search stands in a folder holding the real tool, and that tool is nowhere else on PATH.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (directory.length === 0) continue;
        // ```
        if directory.as_os_str().is_empty() {
            continue;
        }

        // What:     `directory.join(name)` appends the file name to the entry, giving an owned `PathBuf` (type
        // annotation `: PathBuf` written out so the reader sees it).
        // Why:      This is the full path of the candidate tool.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const candidate: string = path.join(directory, name);
        // ```
        let candidate: PathBuf = directory.join(name);

        // What:     `candidate.is_file()` asks the file system whether the path names a regular file (following
        // symlinks). Missing paths answer false rather than failing.
        // Why:      Skip directories and missing entries cheaply.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (!fs.statSync(candidate, { throwIfNoEntry: false })?.isFile()) continue;
        // ```
        if !candidate.is_file() {
            continue;
        }

        // What:     `&candidate` lends the path to the check without giving it away.
        // Why:      The system's answer decides whether this caller could run it at all,
        // which is the question a shell asks of every candidate in turn.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (!mayTheCallerExecute(candidate)) continue;
        // ```
        if !may_the_caller_execute(&candidate) {
            continue;
        }

        // What:     `if let Ok(real) = fs::canonicalize(&candidate)` resolves every symlink to the final path and runs
        // the block only on success. `&candidate` lends the path.
        // Why:      The shadow links (`rg`, `grep`, `find`) all resolve to the one `search-shadow` executable, so
        // comparing resolved paths recognizes the shadow whatever name it was found under.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const real = fs.realpathSync(candidate);
        // if (real === skip) continue;
        // ```
        if let Ok(real) = fs::canonicalize(&candidate)
            && real == skip
        {
            continue;
        }

        // A candidate that is a shadow of any version, or a launcher that leads to one, is skipped without being started:
        // what a file is does not depend on its path (`shadow_identity.rs`).
        // A candidate whose bytes cannot be read (execute and no read right) is no verdict, so it is kept.
        if shadow_behind(&candidate).is_some() {
            continue;
        }

        // What:     `return Some(candidate);` wraps the found path in `Some` (the "present" case of `Option`) and
        // returns it.
        // Why:      Hand the caller the first real tool in PATH order.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return candidate;
        // ```
        return Some(candidate);
    }

    // What:     `return None;` returns the "absent" case of `Option`.
    // Why:      No directory on PATH held a candidate this user may execute.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return undefined;
    // ```
    return None;
}
