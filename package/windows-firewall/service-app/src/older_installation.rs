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
//!   serviceBinary: string | null, serviceDependencies: string[], currentExe: string): OlderInstallation | null
//! ```

/// What:
///     `OlderInstallation` names the older pieces found before an install.
/// Why:
///     Commands can phrase the refusal their own way from these fields.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type OlderInstallation = {
///   watchList: string | null; otherServiceBinary: string | null;
///   serviceWithoutNewDependencies: boolean;
/// };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct OlderInstallation {
    /// The older version's `watches.json` path when it exists.
    pub watch_list: Option<String>,
    /// The installed `wfwc` service program when it is not this executable.
    pub other_service_binary: Option<String>,
    /// Whether the same service program lacks the dependencies the new install writes.
    pub service_without_new_dependencies: bool,
}

/// What:
///     `classify_older_installation` decides whether an older version is installed.
/// Why:
///     Detection uses the old watch list,
///     the service's exact program and the dependencies only the new install writes,
///     so an older install with no folder is still recognized.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function classifyOlderInstallation(watchesExists: boolean, watchesPath: string,
///   serviceBinary: string | null, serviceDependencies: string[], currentExe: string): OlderInstallation | null
/// ```
pub fn classify_older_installation(
    watches_exists: bool,
    watches_path: &str,
    service_binary: Option<&str>,
    service_dependencies: &[String],
    current_exe: &str,
) -> Option<OlderInstallation> {
    // `if watches_exists` picks the present watch-list path or `None`.
    let watch_list: Option<String> = if watches_exists {
        // `Some(...)` wraps the owned path text for the older-installation record.
        Some(watches_path.to_string())
    } else {
        None
    };
    // `match` compares the configured service program with the running one.
    let (other_service_binary, service_without_new_dependencies): (Option<String>, bool) =
        match service_binary {
            Some(installed)
                if service_program_path(installed) != normalize_path(current_exe.trim()) =>
            {
                (Some(installed.to_string()), false)
            }
            Some(_) if !has_new_service_dependencies(service_dependencies) => (None, true),
            _ => (None, false),
        };
    if watch_list.is_none() && other_service_binary.is_none() && !service_without_new_dependencies {
        return None;
    }
    // `Some(...)` wraps the found older-installation parts for the caller.
    return Some(OlderInstallation {
        watch_list,
        other_service_binary,
        service_without_new_dependencies,
    });
}

/// What:
///     `has_new_service_dependencies` says whether the service names both dependencies the new install writes.
/// Why:
///     The older installer registered no dependencies,
///     so missing base-filtering-engine or event-log dependencies identify its service even when no watch list exists.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function hasNewServiceDependencies(dependencies: string[]): boolean
/// ```
fn has_new_service_dependencies(dependencies: &[String]) -> bool {
    // Two flags record each dependency as the list is walked once.
    let mut has_bfe: bool = false;
    let mut has_eventlog: bool = false;
    for dependency in dependencies {
        if dependency.eq_ignore_ascii_case("BFE") {
            has_bfe = true;
        }
        if dependency.eq_ignore_ascii_case("EventLog") {
            has_eventlog = true;
        }
    }
    return has_bfe && has_eventlog;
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
    // `if let` strips one quoted first argument, otherwise `split_whitespace` takes the first word.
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
    // `.unwrap_or(path)` borrows the original text when the long-path prefix is absent.
    let without_prefix: &str = path.strip_prefix(r"\\?\").unwrap_or(path);
    return without_prefix.replace('/', "\\").to_ascii_lowercase();
}

/// What:
///     `service_config_buffer_words` sizes an aligned `usize` buffer for a Windows service configuration query.
/// Why:
///     `QUERY_SERVICE_CONFIGW` holds pointers,
///     while a `Vec<u8>` only promises one-byte alignment and reading it as that structure is undefined.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function serviceConfigBufferWords(needed: number): number {
///   return Math.ceil(needed / 8);
/// }
/// ```
pub fn service_config_buffer_words(needed: u32) -> usize {
    // `size_of::<usize>()` is the widest native pointer alignment this target has.
    let word_bytes: usize = std::mem::size_of::<usize>();
    // `div_ceil` rounds whole bytes up to whole words without overflowing a small size.
    return (needed as usize).div_ceil(word_bytes).max(1);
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
    // `Vec::new()` starts the sentence fragments in discovery order.
    let mut parts: Vec<String> = Vec::new();
    if let Some(path) = &found.watch_list {
        parts.push(format!("the older watch list {path} exists"));
    }
    if let Some(binary) = &found.other_service_binary {
        parts.push(format!(
            "the installed wfwc service runs {binary}, which is not this program"
        ));
    }
    if found.service_without_new_dependencies {
        parts.push(
            "the installed wfwc service lacks the base filtering engine and event log dependencies this version writes"
                .to_string(),
        );
    }
    return format!(
        "an older wfwc installation was found: {}; install stopped before changing anything",
        parts.join(" and ")
    );
}

/// What:
///     `other_service_problem` names another program the installed wfwc service runs,
///     as one refusal problem for takeover.
/// Why:
///     A service of that name pointing at another program is not an older wfwc,
///     so takeover must refuse it before it changes that program's service.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function otherServiceProblem(found: OlderInstallation): string | undefined {
///   return found.otherServiceBinary === null
///     ? undefined
///     : `the installed wfwc service runs ${found.otherServiceBinary}, which is not this program`;
/// }
/// ```
pub fn other_service_problem(found: &OlderInstallation) -> Option<String> {
    // What:
    //     The `?` after `as_ref()` returns from this function with `None` when no other
    //     service program was found; otherwise it yields a borrowed reference to that path.
    // Why:
    //     One expression handles the missing case without an extra match arm.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const binary = found.otherServiceBinary;
    // if (binary === null) return undefined;
    // ```
    let binary: &String = found.other_service_binary.as_ref()?;
    // What:
    //     `service_program_path` reduces the configured command to its executable path
    //     without quotes,
    //     arguments or case.
    // Why:
    //     Only another executable makes this a different program's service;
    //     an older wfwc also uses `wfwc-svc.exe` in another folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const program = serviceProgramPath(binary);
    // if (program === 'wfwc-svc.exe' || program.endsWith('\\wfwc-svc.exe')) return undefined;
    // ```
    let program: String = service_program_path(binary.as_str());
    if program == "wfwc-svc.exe" || program.ends_with("\\wfwc-svc.exe") {
        return None;
    }
    // What:
    //     `Some(format!(...))` wraps the complete refusal problem text.
    // Why:
    //     The caller puts one string into the plan's problem list without formatting again.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return `the installed wfwc service runs ${binary}, which is not this program`;
    // ```
    return Some(format!(
        "the installed wfwc service runs {binary}, which is not this program"
    ));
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
