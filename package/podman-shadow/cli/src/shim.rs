//! What:
//! The shadow mode:
//! when this binary is started as `podman`,
//! it finds the real podman behind itself
//! and replaces itself with it.
//! Why:
//! The shadow adds no wrapper process,
//! keeps standard output and the exit status podman's own,
//! and starts podman in the same process and namespaces.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function runShim(args: Buffer[]): number {
//!   // find the real podman and replace this process with it
//! }
//! ```

/// Import the process-environment module.
use std::env;
/// Import the owned operating-system text type,
/// which lets arguments and paths keep their exact bytes.
use std::ffi::OsString;
/// Import the file-system module for this program's own resolved path.
use std::fs;
/// Import the borrowed and owned path types.
use std::path::PathBuf;

/// Import the fixed values.
use crate::constants::{
    EXEC_FAILED_EXIT_CODE,
    NOT_FOUND_EXIT_CODE,
    SHADOWED_NAME,
};
/// Import the process replacement.
use crate::execute::replace_process;
/// Import the loop guard.
use crate::guard::{
    GUARD_VARIABLE,
    Guard,
    GuardKind,
    MAX_HOPS,
    format_guard,
    is_meant_for,
    parse_guard,
};
/// Import the real podman lookup.
use crate::lookup::find_in_path;

/// What:
/// `fn own_real_path() -> PathBuf` is this program's resolved executable path,
/// or an empty path when it cannot be read.
/// Why:
/// The PATH search skips every candidate that resolves to this path,
/// which is how the link named `podman`
/// finds the real podman behind it.
fn own_real_path() -> PathBuf {
    if let Ok(executable) = env::current_exe() {
        if let Ok(resolved) = fs::canonicalize(&executable) {
            return resolved;
        }
        return executable;
    }
    return PathBuf::new();
}

/// What:
/// `pub fn run_shim(arguments: Vec<OsString>) -> i32` is one shadow run.
/// Why:
/// It returns a status only when podman was not started;
/// a successful start replaces this process and returns nothing.
pub fn run_shim(arguments: Vec<OsString>) -> i32 {
    let mut skipped: Vec<PathBuf> = Vec::new();
    let mut hops: u32 = 0;
    if let Ok(text) = env::var(GUARD_VARIABLE)
        && let Some(guard) = parse_guard(&text)
        && is_meant_for(
            &guard,
            std::process::id(),
            std::os::unix::process::parent_id(),
        )
    {
        skipped = guard.skipped;
        hops = guard.hops;
    }
    if hops >= MAX_HOPS {
        eprintln!(
            "{SHADOWED_NAME}-shadow: stopped after {hops} hops: the {SHADOWED_NAME} found on PATH keeps leading back to this shadow; exit status {EXEC_FAILED_EXIT_CODE} means nothing of {SHADOWED_NAME} ran"
        );
        return EXEC_FAILED_EXIT_CODE;
    }
    let own: PathBuf = own_real_path();
    let path_variable: Option<OsString> = env::var_os("PATH");
    let Some(path_value) = &path_variable else {
        eprintln!(
            "{SHADOWED_NAME}-shadow: PATH is not set, so there is no list of folders to look for the real `{SHADOWED_NAME}` on; set PATH and run the command again"
        );
        return NOT_FOUND_EXIT_CODE;
    };
    let Some(real) = find_in_path(SHADOWED_NAME, path_value, &own, &skipped) else {
        eprintln!("{SHADOWED_NAME}-shadow: no real {SHADOWED_NAME} found on PATH");
        return NOT_FOUND_EXIT_CODE;
    };
    let resolved_real: PathBuf = match fs::canonicalize(&real) {
        Ok(found) => found,
        Err(_) => real.clone(),
    };
    let mut guard_skipped: Vec<PathBuf> = skipped;
    guard_skipped.push(resolved_real);
    guard_skipped.push(own);
    let guard_value: String = format_guard(&Guard {
        kind: GuardKind::Exec,
        pid: std::process::id(),
        hops: hops + 1,
        skipped: guard_skipped,
    });
    return replace_process(&real, &arguments, &guard_value);
}
