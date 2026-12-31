//! What:
//!  The processes a check leaves in its own scope after its command ended,
//!  how each is named and the sentence that says so.
//! Why:
//!  A check's control group holds its children;
//!  a child a test never ended stays there after the check's command returns,
//!  and the runner can list and then end the scope by name.
//!  Nothing here signals a process.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! leftoverProcessesOf({ cgroupPath }); waitForLeftoversGone({ cgroupPath, deadlineMilliseconds });
//! ```

/// Import the order in which JavaScript sorts strings.
use monochromatic_javascript_text::javascript_order;

/// Import the sentence count helper shared by scope messages.
use crate::scope_accounting_bound_lines::counted_text;
/// Import the absent and removed file answers of the kernel.
use crate::scope_accounting_file_error_codes::{
    is_missing,
    is_removed,
};
/// Import the label rule for one process's argument array.
use crate::scope_accounting_process_labels::process_label_of;
/// Import the ordered set used to keep each process number once.
use std::collections::HashSet;
/// Import filesystem reading for the cgroup process lists and child cgroups.
use std::fs;
/// Import the input/output error type for an unreadable cgroup path.
use std::io;
/// Import path types naming one control group and its child cgroups.
use std::path::{
    Path,
    PathBuf,
};
/// Import the monotonic clock used by the real wait.
use std::time::{
    Duration,
    Instant,
};

/// Default milliseconds between two looks at a scope's leftover processes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const defaultPollMilliseconds = 50;
/// ```
pub const DEFAULT_LEFTOVER_POLL_MILLISECONDS: u64 = 50;

/// One process still in a check's scope when its command ended.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ScopeLeftoverProcess = { pid: number; program: string }
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ScopeLeftoverProcess {
    /// The process number the control group listed.
    pub pid: u64,
    /// What the process is called by its own argument array.
    pub program: String,
}

/// The result of asking for the sentence about leftover processes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type LeftoverLine = string | typeof NO_LEFTOVER_PROCESS
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum LeftoverProcessesLine {
    /// The check left no process in its scope.
    NoLeftover,
    /// The sentence ending in a full stop,
    /// which names the processes left in the scope and the command that ends them.
    Line(
        /// The sentence text itself,
        /// ending in a full stop like every other scope report sentence.
        String,
    ),
}

/// Whether an error says the cgroup or its file is gone or being removed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isGone = (error) => isMissing(error) || isRemoved(error);
/// ```
fn is_gone(error: &io::Error) -> bool {
    return is_missing(error) || is_removed(error);
}

/// Read one whole process number from a `cgroup.procs` line,
/// answering nothing for an empty,
/// non-numeric,
/// fractional,
/// zero or negative line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const line = line.trim(); const pid = Number(line); if (Number.isInteger(pid) && pid > 0) ...
/// ```
fn parse_process_number(line: &str) -> Option<u64> {
    let trimmed: &str = line.trim();
    if trimmed.is_empty() {
        return None;
    }
    let parsed: f64 = match trimmed.parse::<f64>() {
        Ok(number) => number,
        Err(_) => {
            // JavaScript also accepts hexadecimal, binary and octal whole-number literals.
            let lower: String = trimmed.to_ascii_lowercase();
            let (radix, digits): (u32, &str) = if let Some(rest) = lower.strip_prefix("0x") {
                (16, rest)
            } else if let Some(rest) = lower.strip_prefix("0b") {
                (2, rest)
            } else {
                let rest: &str = lower.strip_prefix("0o")?;
                (8, rest)
            };
            if digits.is_empty() || digits.starts_with(['+', '-']) {
                return None;
            }
            let whole: u128 = match u128::from_str_radix(digits, radix) {
                Ok(number) => number,
                Err(_) => return None,
            };
            whole as f64
        }
    };
    if !parsed.is_finite() || parsed < 1.0 || parsed.fract() != 0.0 {
        return None;
    }
    if parsed > (u64::MAX as f64) {
        return None;
    }
    return Some(parsed as u64);
}

/// The process numbers one `cgroup.procs` file holds,
/// empty when the file is gone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function numbersInFile(path: string): Promise<number[]>
/// ```
fn numbers_in_file(path: &Path) -> io::Result<Vec<u64>> {
    let text: String = match fs::read_to_string(path) {
        Ok(found) => found,
        Err(error) => {
            if is_gone(&error) {
                return Ok(Vec::new());
            }
            return Err(error);
        }
    };
    let mut numbers: Vec<u64> = Vec::new();
    for line in text.split('\n') {
        if let Some(pid) = parse_process_number(line) {
            numbers.push(pid);
        }
    }
    return Ok(numbers);
}

/// The child cgroups inside one control group,
/// empty when the group is gone or has none.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function childCgroupsOf(cgroupPath: string): Promise<string[]>
/// ```
fn child_cgroups_of(cgroup_path: &Path) -> io::Result<Vec<PathBuf>> {
    let entries = match fs::read_dir(cgroup_path) {
        Ok(found) => found,
        Err(error) => {
            if is_gone(&error) {
                return Ok(Vec::new());
            }
            return Err(error);
        }
    };
    let mut children: Vec<PathBuf> = Vec::new();
    for entry_result in entries {
        let entry = entry_result?;
        let file_type = entry.file_type()?;
        if file_type.is_dir() {
            children.push(entry.path());
        }
    }
    return Ok(children);
}

/// Every process number one scope's control group lists,
/// from it and every child cgroup below it,
/// each once in the order first seen.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function processNumbersOf(cgroupPath: string): Promise<number[]>
/// ```
fn process_numbers_of(cgroup_path: &Path) -> io::Result<Vec<u64>> {
    let mut pending: Vec<PathBuf> = vec![cgroup_path.to_path_buf()];
    let mut seen: HashSet<u64> = HashSet::new();
    let mut numbers: Vec<u64> = Vec::new();
    while let Some(current) = pending.pop() {
        let listed: Vec<u64> = numbers_in_file(&current.join("cgroup.procs"))?;
        for pid in listed {
            if seen.insert(pid) {
                numbers.push(pid);
            }
        }
        let children: Vec<PathBuf> = child_cgroups_of(&current)?;
        for child in children {
            pending.push(child);
        }
    }
    return Ok(numbers);
}

/// Read one process's own argument array from `/proc` and label it,
/// answering nothing when the process ended before the read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function programOf(pid: number): Promise<string | typeof NO_PROGRAM_NAME>
/// ```
fn program_of(pid: u64) -> io::Result<Option<String>> {
    let path: PathBuf = Path::new("/proc").join(pid.to_string()).join("cmdline");
    let bytes: Vec<u8> = match fs::read(&path) {
        Ok(found) => found,
        Err(error) => {
            if is_missing(&error) {
                return Ok(None);
            }
            return Err(error);
        }
    };
    let text: String = String::from_utf8_lossy(&bytes).into_owned();
    let mut argv: Vec<String> = Vec::new();
    for argument in text.split('\0') {
        if !argument.is_empty() {
            argv.push(argument.to_string());
        }
    }
    return Ok(process_label_of(&argv));
}

/// The processes still in one check's scope,
/// in the order the cgroup lists them,
/// with process observations supplied by the caller.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function leftoverProcessesOfWith({ cgroupPath, programOf }): Promise<ScopeLeftoverProcess[]>
/// ```
pub fn leftover_processes_of_with(
    cgroup_path: &Path,
    read_program: &mut dyn FnMut(u64) -> io::Result<Option<String>>,
) -> io::Result<Vec<ScopeLeftoverProcess>> {
    let pids: Vec<u64> = process_numbers_of(cgroup_path)?;
    let mut processes: Vec<ScopeLeftoverProcess> = Vec::new();
    for pid in pids {
        let program: Option<String> = read_program(pid)?;
        if let Some(label) = program {
            processes.push(ScopeLeftoverProcess {
                pid,
                program: label,
            });
        }
    }
    return Ok(processes);
}

/// The processes still in one check's scope,
/// read from the process table.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function leftoverProcessesOf({ cgroupPath }): Promise<ScopeLeftoverProcess[]>
/// ```
pub fn leftover_processes_of(cgroup_path: &Path) -> io::Result<Vec<ScopeLeftoverProcess>> {
    return leftover_processes_of_with(cgroup_path, &mut program_of);
}

/// Wait until no process is left in one check scope,
/// bounded by deadline and poll intervals,
/// with the look,
/// elapsed time and pause supplied by the caller.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function waitForLeftoversGone({ cgroupPath, deadlineMilliseconds, pollMilliseconds = 50 })
/// ```
pub fn wait_for_leftovers_gone_by(
    look: &mut dyn FnMut() -> io::Result<Vec<ScopeLeftoverProcess>>,
    elapsed_milliseconds: &mut dyn FnMut() -> u64,
    pause: &mut dyn FnMut(u64),
    deadline_milliseconds: u64,
    poll_milliseconds: u64,
) -> io::Result<Vec<ScopeLeftoverProcess>> {
    loop {
        let leftovers: Vec<ScopeLeftoverProcess> = look()?;
        if leftovers.is_empty() {
            return Ok(Vec::new());
        }
        if elapsed_milliseconds() >= deadline_milliseconds {
            return Ok(leftovers);
        }
        pause(poll_milliseconds);
    }
}

/// Wait until no process is left in one check scope,
/// bounded by the caller's deadline and poll interval.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function waitForLeftoversGone({ cgroupPath, deadlineMilliseconds, pollMilliseconds = 50 })
/// ```
pub fn wait_for_leftovers_gone(
    cgroup_path: &Path,
    deadline_milliseconds: u64,
    poll_milliseconds: u64,
) -> io::Result<Vec<ScopeLeftoverProcess>> {
    let started: Instant = Instant::now();
    return wait_for_leftovers_gone_by(
        &mut || return leftover_processes_of(cgroup_path),
        &mut || return u64::try_from(started.elapsed().as_millis()).unwrap_or(u64::MAX),
        &mut |milliseconds: u64| {
            return std::thread::sleep(Duration::from_millis(milliseconds));
        },
        deadline_milliseconds,
        poll_milliseconds,
    );
}

/// The distinct program names of a check's leftover processes,
/// sorted in JavaScript code-unit order and joined by commas.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function leftoverProgramNamesOf({ processes }): string
/// ```
pub fn leftover_program_names_of(processes: &[ScopeLeftoverProcess]) -> String {
    let mut names: Vec<String> = Vec::new();
    for process in processes {
        if !names.contains(&process.program) {
            names.push(process.program.clone());
        }
    }
    names.sort_by(|left, right| return javascript_order(left.as_str(), right.as_str()));
    return names.join(", ");
}

/// The sentence naming the processes a check left in its scope,
/// or the statement that it left none.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function leftoverProcessesLine({ task, processes }): string | typeof NO_LEFTOVER_PROCESS
/// ```
pub fn leftover_processes_line(
    task: &str,
    processes: &[ScopeLeftoverProcess],
) -> LeftoverProcessesLine {
    if processes.is_empty() {
        return LeftoverProcessesLine::NoLeftover;
    }
    let names: String = leftover_program_names_of(processes);
    let counted: String = counted_text(processes.len() as i64, "process", "processes");
    return LeftoverProcessesLine::Line(format!(
        "{task}: left {counted} in its scope after the check ended: {names}. The scope was ended, so no process of it is left."
    ));
}

/// Sidecar tests for leftover process lines,
/// readers and waits.
#[cfg(test)]
#[path = "scope_accounting_leftover_processes_tests.rs"]
mod tests;

/// Sidecar tests for captured leftover process names,
/// lines and labels.
#[cfg(test)]
#[path = "scope_accounting_leftover_processes_line_tests.rs"]
mod line_tests;
