//! What:
//!     Detecting an older wfwc installation before a new install changes anything.
//! Why:
//!     The older version uses the same service name,
//!     data folder and file names,
//!     so installing over it silently loses its watched folders.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function classifyOlderInstallation(watchesExists: boolean, watchesPath: string,
//!   serviceBinary: string | null, currentExe: string): OlderInstallation | null
//! ```

/// What:
///     `OlderInstallation` names the older pieces found before an install.
/// Why:
///     Commands can phrase the refusal their own way from these fields.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type OlderInstallation = { watchList: string | null; otherServiceBinary: string | null };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct OlderInstallation {
    /// The older version's `watches.json` path when it exists.
    pub watch_list: Option<String>,
    /// The installed `wfwc` service program when it is not this executable.
    pub other_service_binary: Option<String>,
}

/// What:
///     `classify_older_installation` decides whether an older version is installed.
/// Why:
///     Detection uses the old watch list and the service's exact program,
///     not only the shared service name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function classifyOlderInstallation(watchesExists: boolean, watchesPath: string,
///   serviceBinary: string | null, currentExe: string): OlderInstallation | null
/// ```
pub fn classify_older_installation(
    watches_exists: bool,
    watches_path: &str,
    service_binary: Option<&str>,
    current_exe: &str,
) -> Option<OlderInstallation> {
    let watch_list: Option<String> = if watches_exists {
        Some(watches_path.to_string())
    } else {
        None
    };
    let other_service_binary: Option<String> = match service_binary {
        Some(installed)
            if service_program_path(installed) != normalize_path(current_exe.trim()) =>
        {
            Some(installed.to_string())
        }
        _ => None,
    };
    if watch_list.is_none() && other_service_binary.is_none() {
        return None;
    }
    return Some(OlderInstallation {
        watch_list,
        other_service_binary,
    });
}

/// What:
///     `service_program_path` reduces an SCM binary path to the compared executable path.
/// Why:
///     Quotes,
///     arguments,
///     case and the long-path prefix do not change which program is configured.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function serviceProgramPath(binary: string): string
/// ```
fn service_program_path(binary: &str) -> String {
    let trimmed: &str = binary.trim();
    let first: &str = if let Some(rest) = trimmed.strip_prefix('"') {
        rest.split('"').next().unwrap_or("")
    } else {
        trimmed.split_whitespace().next().unwrap_or("")
    };
    return normalize_path(first);
}

/// What:
///     `normalize_path` compares Windows paths case-insensitively without the long-path prefix.
/// Why:
///     The SCM text and this executable reach the check in different spellings.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function normalizePath(path: string): string
/// ```
fn normalize_path(path: &str) -> String {
    let without_prefix: &str = path.strip_prefix(r"\\?\").unwrap_or(path);
    return without_prefix.replace('/', "\\").to_ascii_lowercase();
}

/// What:
///     `describe_older_installation` builds the plain install refusal text.
/// Why:
///     The person sees what was found and why install stopped before changing anything.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function describeOlderInstallation(found: OlderInstallation): string
/// ```
pub fn describe_older_installation(found: &OlderInstallation) -> String {
    let mut parts: Vec<String> = Vec::new();
    if let Some(path) = &found.watch_list {
        parts.push(format!("the older watch list {path} exists"));
    }
    if let Some(binary) = &found.other_service_binary {
        parts.push(format!(
            "the installed wfwc service runs {binary}, which is not this program"
        ));
    }
    return format!(
        "an older wfwc installation was found: {}; install stopped before changing anything",
        parts.join(" and ")
    );
}

/// What:
///     `mod tests` declares the sidecar older installation controls.
/// Why:
///     The detection rules are pure and tested on Linux.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // `older_installation_tests.rs` beside `older_installation.rs`.
/// ```
#[cfg(test)]
#[path = "older_installation_tests.rs"]
mod tests;
