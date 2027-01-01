//! What:
//!     Showing a path in the letter case Windows writes on disk when Windows is present.
//! Why:
//!     Commands and their Linux tests share one call that changes nothing in a Linux test.

/// What:
///     `disk_case_path` returns a path with the letter case Windows stores on disk,
///     or the known path unchanged when the file is gone or on Linux.
/// Why:
///     Every screen uses one spelling of a path without adding disk reads to pure Linux tests.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function diskCasePath(path: string): string
/// ```
pub(crate) fn disk_case_path(path: &str) -> String {
    // What: `wfwc_rule_core::is_windows_itself` checks the one classifier for `System`.
    // Why: Windows itself has no file on disk whose letter case could be read.
    if wfwc_rule_core::is_windows_itself(&wfwc_rule_core::WindowsPath::new(path)) {
        return path.to_string();
    }
    // On Windows the shared Windows access reads each path component once and caches the answer.
    #[cfg(windows)]
    {
        return wfwc_windows_access::disk_case_path(path);
    }
    // On Linux the pure command code keeps the path it was given.
    #[cfg(not(windows))]
    {
        return path.to_string();
    }
}

/// What:
///     `mod tests` declares the sidecar controls for the command path-case wrapper.
/// Why:
///     The controls prove a path keeps its text when no Windows disk lookup exists.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // `path_case_tests.rs` beside `path_case.rs`.
/// ```
#[cfg(test)]
#[path = "path_case_tests.rs"]
mod tests;
