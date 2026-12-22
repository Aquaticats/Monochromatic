//! Path handling,
//! and specifically the `\\?\` problem.
//!
//! # The trap
//!
//! `std::fs::canonicalize` on Windows returns a **verbatim** path — one prefixed with `\\?\`.
//! That prefix tells the kernel to skip path parsing,
//! which is what lifts the `MAX_PATH` (260 character) limit and is therefore exactly what a
//! recursive walker of deep directory trees needs.
//!
//! But `INetFwRule::ApplicationName` wants an ordinary Win32 path.
//! Storing the verbatim form there produces a rule that:
//!
//! * is accepted by the API without complaint,
//! * looks entirely correct in `wf.msc`,
//! * and never matches any traffic.
//!
//! A silently ineffective firewall rule is the worst failure this program can produce,
//! so the two representations are kept deliberately distinct:
//!
//! - Use:
//!   filesystem I/O during a walk;
//!   form:
//!   verbatim,
//!   `\\?\C:\...`
//! - Use:
//!   `ApplicationName`,
//!   config,
//!   display;
//!   form:
//!   plain,
//!   `C:\...`

/// What:
///     `use std::path::{ Path, PathBuf, };` imports `Path`,
///     `PathBuf` from Rust's standard filesystem path module.
/// Why:
///     This file needs `Path`,
///     `PathBuf` for its job:
///     Path handling,
///     and specifically the `\\?\` problem.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import path from 'node:path';
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// What:
///     `use crate::error::{ Result, WfwcError, };` imports `Result`,
///     `WfwcError` from the sibling module `crate::error` inside this crate.
/// Why:
///     This file needs `Result`,
///     `WfwcError` for its job:
///     Path handling,
///     and specifically the `\\?\` problem.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Result, WfwcError } from './error';
/// ```
use crate::error::{
    Result,
    WfwcError,
};

/// The verbatim prefix.
/// Also `\\?\UNC\server\share` for network paths.
const VERBATIM: &str = r"\\?\";
/// What:
///     `const VERBATIM_UNC: &str = r"\\?\UNC\"` is the verbatim prefix for UNC network paths;
///     its sibling `VERBATIM` covers local paths,
///     and `&str` is a borrowed slice of a literal baked into the binary rather than an owned `String`.
/// Why:
///     `strip_verbatim` and `to_verbatim` compare against this prefix when converting between UNC and verbatim spellings.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const VERBATIM_UNC = "\\\\?\\UNC\\";
/// ```
const VERBATIM_UNC: &str = r"\\?\UNC\";

/// Remove a `\\?\` prefix if present,
/// restoring an ordinary Win32 path.
///
/// UNC paths need care:
/// `\\?\UNC\server\share` is the verbatim spelling of `\\server\share`,
/// so the prefix cannot simply be sliced off — doing that would yield `UNC\server\share`,
/// a relative path pointing nowhere.
pub fn strip_verbatim(path: &Path) -> PathBuf {
    let s = path.to_string_lossy();
    if let Some(rest) = s.strip_prefix(VERBATIM_UNC) {
        return PathBuf::from(format!(r"\\{rest}"));
    } else if let Some(rest) = s.strip_prefix(VERBATIM) {
        return PathBuf::from(rest);
    } else {
        return path.to_path_buf();
    }
}

/// Add a `\\?\` prefix so the path can exceed `MAX_PATH` in filesystem calls.
///
/// Returns the path unchanged if it is already verbatim,
/// or if it is relative — the kernel rejects a verbatim relative path,
/// because skipping path parsing means there is nothing left to resolve `.` or `..` against.
pub fn to_verbatim(path: &Path) -> PathBuf {
    let s = path.to_string_lossy();
    if s.starts_with(VERBATIM) {
        return path.to_path_buf();
    }
    if !path.is_absolute() {
        return path.to_path_buf();
    }
    if let Some(rest) = s.strip_prefix(r"\\") {
        // \\server\share -> \\?\UNC\server\share
        return PathBuf::from(format!("{VERBATIM_UNC}{rest}"));
    }
    return PathBuf::from(format!("{VERBATIM}{s}"));
}

/// True when a path would be rejected by APIs that still honour `MAX_PATH`.
///
/// Used to decide whether a warning is worth showing;
/// the walker uses verbatim paths unconditionally rather than switching on this.
pub fn exceeds_max_path(path: &Path) -> bool {
    /// What:
    ///     `const MAX_PATH: usize = 260` is the classic Win32 path-length limit in characters;
    ///     `usize` is the character-count type the comparison below uses.
    /// Why:
    ///     It gives the warning threshold a name instead of a bare number in the comparison.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const MAX_PATH = 260;
    /// ```
    const MAX_PATH: usize = 260;
    return path.to_string_lossy().chars().count() >= MAX_PATH;
}

/// Turn a user-supplied program path into the exact string to store in `ApplicationName`.
///
/// Resolves symlinks and relative segments via `canonicalize`,
/// then strips the verbatim prefix that `canonicalize` adds.
/// The result is an absolute,
/// plain Win32 path.
///
/// Errors if the file does not exist.
/// That is deliberate for `wfwc allow` and `wfwc block`:
/// a rule naming a path that is not there is almost always a typo,
/// and it will never match anything.
/// `watch` reconciliation does not use this — it walks real directory entries,
/// which exist by construction.
pub fn resolve_program(path: &Path) -> Result<String> {
    let canonical = std::fs::canonicalize(path).map_err(|e| {
        return WfwcError::Invalid(format!(
            "cannot resolve program path {}: {e}\n\
             hint: the path must exist and be an absolute or relative path to an executable",
            path.display()
        ));
    })?;

    if canonical.is_dir() {
        return Err(WfwcError::Invalid(format!(
            "{} is a directory, not an executable\n\
             hint: to cover a whole folder use `wfwc allow` or `wfwc block` on it",
            canonical.display()
        )));
    }

    let plain = strip_verbatim(&canonical);

    // Belt and braces. If this ever fires, a rule was about to be written that
    // would look right and do nothing.
    debug_assert!(
        !plain.to_string_lossy().starts_with(VERBATIM),
        "verbatim prefix must never reach ApplicationName"
    );

    return Ok(plain.to_string_lossy().to_string());
}

/// The file stem used to make a rule name readable,
/// e.g. `Discord` from `C:\...\Discord.exe`.
/// Falls back to the whole file name,
/// then to `program`.
pub fn program_stem(path: &str) -> String {
    return Path::new(path)
        .file_stem()
        .or_else(|| return Path::new(path).file_name())
        .map(|s| return s.to_string_lossy().to_string())
        .unwrap_or_else(|| return "program".to_string());
}

/// What:
///     `mod tests;` declares the sidecar test module for this file.
/// Why:
///     It keeps tests in their own file and out of the shipped binary,
///     and the child module can reach private items in its parent.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // `scan_path.test.ts` next to the source file; tests may import internal helpers.
/// ```
#[cfg(test)]
#[path = "scan_path_tests.rs"]
mod tests;
