//! What:
//!  The process limit a test run holds,
//!  how many campaign cases fit beside it,
//!  and the message for a start that the limit refused.
//! Why:
//!  A Linux control group counts threads as well as processes,
//!  so a `pids.max` limit bounds how many test files and cases may run at once.
//!  The runner supplies budget and worker counts through environment variables.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! import { nearestPidsLimit, ownPidsLimit, casesWithin, casesWithinRun, processLimitMessage, mentionsProcessLimit } from './process-limits.ts';
//! ```

/// Import JavaScript number and limit interpretations.
use crate::claim_identity_number_text::{
    parse_js_number,
    positive_js_integer_from_text,
    positive_js_integer_to_u64,
};
/// Import the reader trait and production reader.
use crate::claim_identity_proc_files::{
    ProcFiles,
    SYSTEM_PROC_FILES,
};
/// Import ordered environment maps and borrowed paths.
use std::collections::BTreeMap;
/// Import path wrapper for settings files.
use std::path::Path;

/// What:
///  Root of the control group filesystem.
/// Why:
///  `nearestPidsLimit` only walks directories below this root.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const cgroupRoot = '/sys/fs/cgroup';
/// ```
pub const CGROUP_ROOT: &str = "/sys/fs/cgroup";

/// What:
///  Environment variable holding how many test files run at once.
/// Why:
///  The runner sizes one file's cases from the run's share.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const fileWorkersVariable = 'MONOCHROMATIC_TEST_FILE_WORKERS';
/// ```
pub const FILE_WORKERS_VARIABLE: &str = "MONOCHROMATIC_TEST_FILE_WORKERS";

/// What:
///  Environment variable holding the whole run's task budget.
/// Why:
///  It bounds total tasks across concurrent test files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const taskBudgetVariable = 'MONOCHROMATIC_TEST_TASK_BUDGET';
/// ```
pub const TASK_BUDGET_VARIABLE: &str = "MONOCHROMATIC_TEST_TASK_BUDGET";

/// What:
///  Environment variable holding the tasks one file needs at least.
/// Why:
///  Each file includes one case at its peak estimate.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const fileTasksVariable = 'MONOCHROMATIC_TEST_FILE_TASKS';
/// ```
pub const FILE_TASKS_VARIABLE: &str = "MONOCHROMATIC_TEST_FILE_TASKS";

/// What:
///  Environment variable holding the tasks one case needs at its peak.
/// Why:
///  The fitting width divides the file's remaining share by this estimate.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const caseTasksVariable = 'MONOCHROMATIC_TEST_CASE_TASKS';
/// ```
pub const CASE_TASKS_VARIABLE: &str = "MONOCHROMATIC_TEST_CASE_TASKS";

/// What:
///  Words that show a program failed to start a process or thread against the limit.
/// Why:
///  Node's failed spawn,
///  its thread creation failure and the C library's message name the same condition.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// ['EAGAIN', 'uv_thread_create', 'pthread_create', 'Resource temporarily unavailable'];
/// ```
const PROCESS_LIMIT_WORDS: [&str; 4] = [
    "EAGAIN",
    "uv_thread_create",
    "pthread_create",
    "Resource temporarily unavailable",
];

/// What:
///  One control group limit that applies to this process.
/// Why:
///  The diagnostic names the directory that sets the limit and its task count.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PidsLimit = { readonly directory: string; readonly limit: number };
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PidsLimit {
    /// Control group directory that sets the limit.
    pub directory: String,
    /// Most tasks the group may hold.
    pub limit: u64,
}

/// What:
///  Inputs of the pure case-width formula.
/// Why:
///  The formula keeps its JavaScript arithmetic shape for captured numeric cases.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { budget?: number; workers: number; fileTasks: number; caseTasks: number; wanted: number };
/// ```
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CasesWithinParameters {
    /// Whole run's task budget,
    /// absent when no runner supplied one.
    pub budget: Option<f64>,
    /// Test files running at once.
    pub workers: f64,
    /// Tasks a file holds at least.
    pub file_tasks: f64,
    /// Tasks one case holds at its peak.
    pub case_tasks: f64,
    /// Wanted width when nothing limits it.
    pub wanted: f64,
}

/// What:
///  Reads one setting file as trimmed text.
/// Why:
///  A missing or unreadable setting is not an error;
///  the caller treats it as absent.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function readSetting(path: string): Promise<readonly string[]>;
/// ```
fn read_setting(
    files: &dyn ProcFiles,
    path: &Path,
) -> Option<String> {
    return match files.read_text(path) {
        Ok(text) => Some(text.trim().to_string()),
        Err(_) => None,
    };
}

/// What:
///  Returns the directory name above a POSIX path as Node's `path.dirname` does.
/// Why:
///  The control group walk climbs one directory at a time and stops at the root.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// path.dirname(directory);
/// ```
fn posix_dirname(path: &str) -> String {
    if path.is_empty() {
        return String::from(".");
    }
    let bytes: &[u8] = path.as_bytes();
    let mut end: usize = bytes.len();
    while end > 1 && bytes[end - 1] == b'/' {
        end -= 1;
    }
    let trimmed: &str = match path.get(..end) {
        Some(text) => text,
        None => path,
    };
    return match trimmed.rfind('/') {
        None => String::from("."),
        Some(0) => String::from("/"),
        Some(index) => {
            let parent: &str = trimmed.get(..index).unwrap_or_default();
            if parent.is_empty() {
                String::from("/")
            } else {
                parent.to_string()
            }
        }
    };
}

/// What:
///  Finds the nearest control group that sets a positive whole `pids.max`.
/// Why:
///  Limits above the nearest group are shared with other work and say nothing about this run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await nearestPidsLimit(directory);
/// ```
pub fn nearest_pids_limit_with(
    files: &dyn ProcFiles,
    cgroup_root: &str,
    directory: &str,
) -> Vec<PidsLimit> {
    let mut current: String = directory.to_string();
    loop {
        if !current.starts_with(cgroup_root) {
            return Vec::<PidsLimit>::new();
        }
        let setting_path: String = format!("{current}/pids.max");
        if let Some(text) = read_setting(files, Path::new(setting_path.as_str())) {
            let parsed: f64 = parse_js_number(text.as_str());
            if let Some(limit) = positive_js_integer_to_u64(parsed) {
                return vec![PidsLimit {
                    directory: current,
                    limit,
                }];
            }
        }
        if current == cgroup_root {
            return Vec::<PidsLimit>::new();
        }
        current = posix_dirname(current.as_str());
    }
}

/// What:
///  Finds the nearest process limit at or above a control group.
/// Why:
///  Production starts at `/sys/fs/cgroup`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await nearestPidsLimit(directory);
/// ```
pub fn nearest_pids_limit(
    cgroup_root: &str,
    directory: &str,
) -> Vec<PidsLimit> {
    return nearest_pids_limit_with(&SYSTEM_PROC_FILES, cgroup_root, directory);
}

/// What:
///  Finds the process limit of the running process through an injected reader.
/// Why:
///  The unified cgroup membership line names the group whose limit applies.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await ownPidsLimit();
/// ```
pub fn own_pids_limit_with(
    files: &dyn ProcFiles,
    proc_root: &Path,
    cgroup_root: &str,
) -> Vec<PidsLimit> {
    let membership_path: std::path::PathBuf = proc_root.join("self").join("cgroup");
    let membership: String = match read_setting(files, membership_path.as_path()) {
        Some(text) => text,
        None => return Vec::<PidsLimit>::new(),
    };
    let mut found_line: Option<&str> = None;
    for entry in membership.split('\n') {
        if entry.starts_with("0::") {
            found_line = Some(entry);
            break;
        }
    }
    let line: &str = match found_line {
        Some(found) => found,
        None => return Vec::<PidsLimit>::new(),
    };
    let group_suffix: &str = line.get("0::".len()..).unwrap_or_default();
    let directory: String = format!("{cgroup_root}{group_suffix}");
    return nearest_pids_limit_with(files, cgroup_root, directory.as_str());
}

/// What:
///  Finds this process's control group limit.
/// Why:
///  Production reads `/proc/self/cgroup` beneath `/sys/fs/cgroup`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await ownPidsLimit();
/// ```
pub fn own_pids_limit(
    proc_root: &Path,
    cgroup_root: &str,
) -> Vec<PidsLimit> {
    return own_pids_limit_with(&SYSTEM_PROC_FILES, proc_root, cgroup_root);
}

/// What:
///  JavaScript `Math.min` including its NaN rule.
/// Why:
///  Rust's `f64::min` returns the other operand on NaN while JavaScript returns NaN.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// Math.min(wanted, fitting);
/// ```
fn js_min(
    left: f64,
    right: f64,
) -> f64 {
    if left.is_nan() || right.is_nan() {
        return f64::NAN;
    }
    if left < right {
        return left;
    }
    return right;
}

/// What:
///  JavaScript `Math.max` including its NaN rule.
/// Why:
///  Rust's `f64::max` differs from JavaScript for NaN.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// Math.max(1, Math.min(wanted, fitting));
/// ```
fn js_max(
    left: f64,
    right: f64,
) -> f64 {
    if left.is_nan() || right.is_nan() {
        return f64::NAN;
    }
    if left > right {
        return left;
    }
    return right;
}

/// What:
///  Computes how many campaign cases one test file may run at once.
/// Why:
///  The width keeps every file within its share of the run's task budget and at least one case.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function casesWithin({ budget, workers, fileTasks, caseTasks, wanted }): number;
/// ```
pub fn cases_within(parameters: &CasesWithinParameters) -> f64 {
    let budget: f64 = match parameters.budget {
        Some(value) => value,
        None => return parameters.wanted,
    };
    let share: f64 = budget / parameters.workers;
    let fitting: f64 =
        ((share - (parameters.file_tasks - parameters.case_tasks)) / parameters.case_tasks).floor();
    return js_max(1.0, js_min(parameters.wanted, fitting));
}

/// What:
///  Reads one positive whole number from an environment map.
/// Why:
///  Runner settings keep JavaScript number parsing and whole-number rules.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const value = Number(process.env[name]);
/// return Number.isInteger(value) && value > 0 ? [value] : [];
/// ```
fn positive_from_environment(
    environment: &BTreeMap<String, String>,
    name: &str,
) -> Option<f64> {
    let text: &String = environment.get(name)?;
    return positive_js_integer_from_text(text.as_str());
}

/// What:
///  Computes the campaign case width for this run from an environment map.
/// Why:
///  A missing budget or setting falls back to the wanted width.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function casesWithinRun(wanted: number): number;
/// ```
pub fn cases_within_run(
    environment: &BTreeMap<String, String>,
    wanted: f64,
) -> f64 {
    let budget: f64 = match positive_from_environment(environment, TASK_BUDGET_VARIABLE) {
        Some(value) => value,
        None => return wanted,
    };
    let workers: f64 = match positive_from_environment(environment, FILE_WORKERS_VARIABLE) {
        Some(value) => value,
        None => return wanted,
    };
    let file_tasks: f64 = match positive_from_environment(environment, FILE_TASKS_VARIABLE) {
        Some(value) => value,
        None => return wanted,
    };
    let case_tasks: f64 = match positive_from_environment(environment, CASE_TASKS_VARIABLE) {
        Some(value) => value,
        None => return wanted,
    };
    return cases_within(&CasesWithinParameters {
        budget: Some(budget),
        workers,
        file_tasks,
        case_tasks,
        wanted,
    });
}

/// What:
///  Explains that a program failed to start a process or thread against the limit.
/// Why:
///  The message names the limit and the ways to raise it or lower concurrency.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await processLimitMessage(program);
/// ```
pub fn process_limit_message_with(
    files: &dyn ProcFiles,
    program: &str,
    proc_root: &Path,
    cgroup_root: &str,
) -> String {
    let found: Option<PidsLimit> = own_pids_limit_with(files, proc_root, cgroup_root)
        .into_iter()
        .next();
    let location: String = match found {
        Some(limit) => {
            format!(
                "{}/pids.max is {} tasks, threads included",
                limit.directory, limit.limit
            )
        }
        None => String::from(
            "no control group sets a limit, so the per-user limit (`ulimit -u`) or the host is the cause",
        ),
    };
    return format!(
        "{program} could not start a process or a thread, so the process limit was reached: {location}. Raise the limit (systemd `TasksMax=`), or lower the number of test files and cases that run at once; the runner sizes the files from `{FILE_TASKS_VARIABLE}` and the limit."
    );
}

/// What:
///  Builds the process-limit diagnostic from the production filesystem.
/// Why:
///  Callers with no injected paths receive the production message.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await processLimitMessage(program);
/// ```
pub fn process_limit_message(
    program: &str,
    proc_root: &Path,
    cgroup_root: &str,
) -> String {
    return process_limit_message_with(&SYSTEM_PROC_FILES, program, proc_root, cgroup_root);
}

/// What:
///  Tells whether program output names a failed process or thread start.
/// Why:
///  Callers add the process-limit explanation only when a telltale word appears.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// processLimitWords.some((word) => text.includes(word));
/// ```
pub fn mentions_process_limit(text: &str) -> bool {
    for word in PROCESS_LIMIT_WORDS {
        if text.contains(word) {
            return true;
        }
    }
    return false;
}

/// Sidecar unit controls for this module.
#[cfg(test)]
#[path = "claim_identity_process_limits_tests.rs"]
mod tests;
