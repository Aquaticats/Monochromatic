//! What:
//!  Which process a process id names:
//!  its start ticks and boot id,
//!  and the PID namespace the id is counted in.
//! Why:
//!  Process ids are reused and meaningful only inside a PID namespace,
//!  so an owner claim records id,
//!  birth text `linux:<ticks>@<boot id>` and namespace,
//!  and every read must distinguish a gone process from an unreadable one.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! import { startTicksFromStat, parseBirth, readBootId, readProcessBirth, readPidNamespace, currentProcessIdentity } from './process-identity.ts';
//! ```

/// Import the environment paths and shared error branches.
use crate::claim_identity_errors::{
    CargoMutantsToolingError,
    ClaimIdentityError,
};
/// Import JavaScript number interpretation and rendering.
use crate::claim_identity_number_text::{
    js_number_to_text,
    parse_js_number,
};
/// Import the reader trait and production reader.
use crate::claim_identity_proc_files::{
    ProcFiles,
    SYSTEM_PROC_FILES,
};
/// Import borrowed filesystem paths.
use std::path::Path;

/// What:
///  Default directory where Linux shows processes.
/// Why:
///  Callers use `/proc` unless a test hands in a fake root.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const defaultProcRoot = '/proc';
/// ```
pub const DEFAULT_PROC_ROOT: &str = "/proc";

/// What:
///  Default file that names the current boot.
/// Why:
///  Birth texts include this id so ticks of an earlier boot do not match.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const bootIdPath = '/proc/sys/kernel/random/boot_id';
/// ```
pub const DEFAULT_BOOT_ID_PATH: &str = "/proc/sys/kernel/random/boot_id";

/// What:
///  Field index of the start time after the state field.
/// Why:
///  `/proc/<pid>/stat` field twenty-two is nineteen fields after field three.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const startTicksIndex = 19;
/// ```
const START_TICKS_INDEX: usize = 19;

/// What:
///  Process states that mean the process has exited.
/// Why:
///  A zombie under an init that never reaps keeps its id forever and must read gone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// new Set(['Z', 'X']);
/// ```
const EXITED_STATES: [&str; 2] = ["Z", "X"];

/// What:
///  The start ticks and boot id parsed from a birth text.
/// Why:
///  Liveness checks compare the boot id and scans compare the start ticks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ParsedBirth = { readonly startTicks: string; readonly boot: string };
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParsedBirth {
    /// Start time in clock ticks since boot.
    pub start_ticks: String,
    /// Boot id after the last `@`.
    pub boot: String,
}

/// What:
///  What names one process.
/// Why:
///  A claim records pid,
///  birth and the PID namespace the id belongs to.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ProcessIdentity = { readonly pid: number; readonly birth: string; readonly namespace?: string };
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProcessIdentity {
    /// Process id counted in its namespace.
    pub pid: u64,
    /// Birth text with start ticks and boot.
    pub birth: String,
    /// PID namespace link text,
    /// absent when it cannot be read.
    pub namespace: Option<String>,
}

/// What:
///  The namespace link text or the unknown sentinel.
/// Why:
///  An unreadable or missing namespace must not be mistaken for a named one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// string | typeof namespaceUnknown;
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PidNamespace {
    /// The link text,
    /// such as `pid:[4026531836]`.
    Named {
        /// Namespace link text.
        namespace: String,
    },
    /// The sentinel `namespaceUnknown`.
    Unknown,
}

/// What:
///  Reads the code of a caught value when it is a typed system failure.
/// Why:
///  The TypeScript helper `errorCodeOf` extracts a Node error code and returns empty
///  for values that are not errors or have no string code.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function errorCodeOf(error: unknown): string;
/// ```
pub fn error_code_of(error: Option<&ClaimIdentityError>) -> &str {
    return match error {
        Some(found) => found.code(),
        None => "",
    };
}

/// What:
///  Cuts the start time out of `/proc/<pid>/stat` text.
/// Why:
///  The command name is parenthesised and may hold spaces and parentheses,
///  so fields are counted after the last closing parenthesis.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function startTicksFromStat(stat: string): string | typeof processGone;
/// ```
pub fn start_ticks_from_stat(stat: &str) -> Result<Option<String>, ClaimIdentityError> {
    let command_end: usize = match stat.rfind(')') {
        Some(index) => index,
        None => {
            return Err(ClaimIdentityError::tooling(
                CargoMutantsToolingError::MissingClosingParenthesis,
            ));
        }
    };
    let fields_text: &str = stat.get(command_end + 2..).unwrap_or("");
    let fields: Vec<&str> = fields_text.trim().split(' ').collect();
    let state: &str = fields.first().copied().unwrap_or("");
    if EXITED_STATES.contains(&state) {
        return Ok(None);
    }
    return match fields.get(START_TICKS_INDEX) {
        Some(start_ticks) if !start_ticks.is_empty() => Ok(Some(start_ticks.to_string())),
        _ => Err(ClaimIdentityError::tooling(
            CargoMutantsToolingError::MissingStartTicks,
        )),
    };
}

/// What:
///  Takes a birth text apart into start ticks and boot id.
/// Why:
///  Only texts of the `linux:<ticks>@<boot id>` spelling prove anything;
///  another spelling yields none.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function parseBirth(birth: string): ParsedBirth | typeof birthNotParsed;
/// ```
pub fn parse_birth(birth: &str) -> Option<ParsedBirth> {
    let prefix: &str = "linux:";
    if !birth.starts_with(prefix) {
        return None;
    }
    // What: `?` returns none when the separator is missing or a slice is not text.
    // Why:  a birth text of another spelling proves nothing about the process.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const separator = birth.lastIndexOf('@');
    // ```
    let separator: usize = birth.rfind('@')?;
    if separator <= prefix.len() {
        return None;
    }
    let start_ticks: &str = birth.get(prefix.len()..separator)?;
    let boot: &str = birth.get(separator + 1..)?;
    if start_ticks.is_empty() || boot.is_empty() {
        return None;
    }
    return Some(ParsedBirth {
        start_ticks: start_ticks.to_string(),
        boot: boot.to_string(),
    });
}

/// What:
///  Converts a filesystem path to the lossy text used in messages.
/// Why:
///  TypeScript diagnostics embed path strings.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// String(path);
/// ```
fn path_message(path: &Path) -> String {
    return path.to_string_lossy().into_owned();
}

/// What:
///  Reads the current boot id through an injected reader.
/// Why:
///  Tests give a fake boot file and failures;
///  production reads `/proc`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await readFile('/proc/sys/kernel/random/boot_id', 'utf8');
/// ```
pub fn read_boot_id_with(
    files: &dyn ProcFiles,
    boot_id_path: &Path,
) -> Result<String, ClaimIdentityError> {
    return match files.read_text(boot_id_path) {
        Ok(text) => Ok(text.trim().to_string()),
        Err(system) => Err(ClaimIdentityError::tooling(
            CargoMutantsToolingError::BootIdUnreadable {
                path: path_message(boot_id_path),
                cause: ClaimIdentityError::system(system).js_string(),
            },
        )),
    };
}

/// What:
///  Reads the current boot id from the given path.
/// Why:
///  A record could not be told from one of an earlier boot if the id is unavailable.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await readBootId();
/// ```
pub fn read_boot_id(boot_id_path: &Path) -> Result<String, ClaimIdentityError> {
    return read_boot_id_with(&SYSTEM_PROC_FILES, boot_id_path);
}

/// What:
///  Reads a process's `stat` text through an injected reader.
/// Why:
///  A missing record or `ESRCH` means gone;
///  another failure becomes an application refusal instead of a false death.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function readStat({ pid, readText, procRoot }): Promise<string | typeof processGone>;
/// ```
fn read_stat(
    files: &dyn ProcFiles,
    pid: u64,
    proc_root: &Path,
) -> Result<Option<String>, ClaimIdentityError> {
    let stat_path: std::path::PathBuf = proc_root.join(pid.to_string()).join("stat");
    let read: Result<String, crate::claim_identity_errors::SystemError> =
        files.read_text(stat_path.as_path());
    return match read {
        Ok(text) => Ok(Some(text)),
        Err(system) => {
            let error: ClaimIdentityError = ClaimIdentityError::system(system);
            if error.is_process_gone() {
                Ok(None)
            } else {
                Err(ClaimIdentityError::tooling(
                    CargoMutantsToolingError::ProcessStatUnreadable {
                        pid,
                        path: path_message(stat_path.as_path()),
                        cause: error.js_string(),
                    },
                ))
            }
        }
    };
}

/// What:
///  Reads a process's birth text through an injected reader.
/// Why:
///  Tests use disposable process trees and controlled refusals.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await readProcessBirth({ pid, procRoot });
/// ```
pub fn read_process_birth_with(
    files: &dyn ProcFiles,
    pid: u64,
    proc_root: &Path,
    boot_id_path: &Path,
) -> Result<Option<String>, ClaimIdentityError> {
    let stat: String = match read_stat(files, pid, proc_root)? {
        Some(text) => text,
        None => return Ok(None),
    };
    let start_ticks: String = match start_ticks_from_stat(stat.as_str())? {
        Some(text) => text,
        None => return Ok(None),
    };
    let boot: String = read_boot_id_with(files, boot_id_path)?;
    return Ok(Some(format!("linux:{start_ticks}@{boot}")));
}

/// What:
///  Reads a process's birth text from the given process root.
/// Why:
///  A live owner is compared by its id and birth.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await readProcessBirth({ pid, procRoot });
/// ```
pub fn read_process_birth(
    pid: u64,
    proc_root: &Path,
    boot_id_path: &Path,
) -> Result<Option<String>, ClaimIdentityError> {
    return read_process_birth_with(&SYSTEM_PROC_FILES, pid, proc_root, boot_id_path);
}

/// What:
///  Reads the PID namespace link text through an injected reader.
/// Why:
///  Tests give fake links and missing or unreadable links.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await readPidNamespace({ pid, procRoot });
/// ```
pub fn read_pid_namespace_with(
    files: &dyn ProcFiles,
    pid: u64,
    proc_root: &Path,
) -> PidNamespace {
    let link_path: std::path::PathBuf = proc_root.join(pid.to_string()).join("ns").join("pid");
    return match files.read_link(link_path.as_path()) {
        Ok(target) => PidNamespace::Named {
            namespace: target,
        },
        Err(_) => PidNamespace::Unknown,
    };
}

/// What:
///  Reads the PID namespace link text of a process.
/// Why:
///  An unreadable or missing link returns unknown without failing the caller.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await readPidNamespace({ pid, procRoot });
/// ```
pub fn read_pid_namespace(
    pid: u64,
    proc_root: &Path,
) -> PidNamespace {
    return read_pid_namespace_with(&SYSTEM_PROC_FILES, pid, proc_root);
}

/// What:
///  Gathers this process's id,
///  birth and namespace through an injected reader.
/// Why:
///  A `/proc` that reports a different id belongs to another PID namespace,
///  so the record must stop instead of naming the wrong process.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await currentProcessIdentity();
/// ```
pub fn current_process_identity_with(
    files: &dyn ProcFiles,
    self_pid: u64,
    proc_root: &Path,
    boot_id_path: &Path,
) -> Result<ProcessIdentity, ClaimIdentityError> {
    let self_stat_path: std::path::PathBuf = proc_root.join("self").join("stat");
    let self_stat: String = files.read_text(self_stat_path.as_path())?;
    let first_field: &str = self_stat.split(' ').next().unwrap_or("");
    let reported: f64 = parse_js_number(first_field);
    if reported != self_pid as f64 {
        return Err(ClaimIdentityError::tooling(
            CargoMutantsToolingError::CurrentProcMismatch {
                reported: js_number_to_text(reported),
                own: self_pid,
            },
        ));
    }
    let birth: String = match read_process_birth_with(files, self_pid, proc_root, boot_id_path)? {
        Some(value) => value,
        None => {
            return Err(ClaimIdentityError::tooling(
                CargoMutantsToolingError::CurrentProcessUnidentified {
                    pid: self_pid,
                },
            ));
        }
    };
    let namespace: Option<String> = match read_pid_namespace_with(files, self_pid, proc_root) {
        PidNamespace::Named {
            namespace,
        } => Some(namespace),
        PidNamespace::Unknown => None,
    };
    return Ok(ProcessIdentity {
        pid: self_pid,
        birth,
        namespace,
    });
}

/// What:
///  Gathers this process's identity from the given process and boot paths.
/// Why:
///  Callers with a disposable fake root avoid reading host process state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await currentProcessIdentity();
/// ```
pub fn current_process_identity(
    self_pid: u64,
    proc_root: &Path,
    boot_id_path: &Path,
) -> Result<ProcessIdentity, ClaimIdentityError> {
    return current_process_identity_with(&SYSTEM_PROC_FILES, self_pid, proc_root, boot_id_path);
}

/// Sidecar unit controls for this module.
#[cfg(test)]
#[path = "claim_identity_process_identity_tests.rs"]
mod tests;

/// Sidecar unit controls for current process identity.
#[cfg(test)]
#[path = "claim_identity_process_identity_current_tests.rs"]
mod current_tests;
