//! What:
//!  The processes of one running gate container,
//!  named by what they are and charged by their resident set size.
//! Why:
//!  A memory sample says how much is charged and what it is made of;
//!  this reader says who holds it,
//!  naming nextest's exact test process and other programs by their basename and first argument.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! containerProcesses({ cgroupPath, count }); processLabelOf({ argv });
//! ```

/// Import the absent-file answer of the operating system.
use crate::scope_accounting_file_error_codes::is_missing;
/// Import the shared line field splitter.
use crate::gate_measurements_cgroup_memory::fields_of;
/// Import the shared whole-number text predicate.
use crate::gate_verdict_arguments::is_whole_number_text;
/// Import JavaScript-compatible whitespace trimming.
use crate::installation_javascript_text::javascript_trimmed;
/// Import the shared process label reader.
pub use crate::scope_accounting_process_labels::process_label_of;
/// Import filesystem reading for the control-group process lists.
use std::fs;
/// Import the input/output error type for an unreadable process or scope.
use std::io;
/// Import path types naming one control group and its process files.
use std::path::Path;

/// Milliseconds between two reads of a container's processes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const gateProcessPollMilliseconds = 1_000;
/// ```
pub const GATE_PROCESS_POLL_MILLISECONDS: u64 = 1_000;
/// Bytes in one kibibyte,
/// the unit a process status file states its memory in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const bytesPerKibibyte = 1_024;
/// ```
const BYTES_PER_KIBIBYTE: u64 = 1_024;
/// The process lists a container scope keeps,
/// in the order they are read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const processListNames = ['cgroup.procs', join('container', 'cgroup.procs')];
/// ```
const PROCESS_LIST_NAMES: [&str; 2] = ["cgroup.procs", "container/cgroup.procs"];

/// One process of a container,
/// as this reader names it and charges it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ContainerProcess = { pid: number; rssBytes: number; label: string };
/// ```
#[derive(Clone, Debug, Eq, PartialEq, serde::Serialize)]
pub struct ContainerProcess {
    /// The process number on this host.
    pub pid: u64,
    /// Its resident set size,
    /// in bytes.
    #[serde(rename = "rssBytes")]
    pub rss_bytes: u64,
    /// What it is,
    /// which for a test process is the test it runs.
    pub label: String,
}

/// What one process's own files answered about its label and memory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { label: string; rssBytes: number }
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ProcessRead {
    /// The label read from the process's argument array.
    pub label: String,
    /// The process's resident set size in bytes.
    pub rss_bytes: u64,
}

/// One field of a process status file,
/// such as `VmRSS`,
/// as a whole number of bytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function statusField({ status, name }): number | typeof FIGURE_NOT_WRITTEN
/// ```
fn status_field(
    status: &str,
    name: &str,
) -> Option<u64> {
    let wanted_field: String = format!("{name}:");
    for line in status.split('\n') {
        let fields: Vec<String> = fields_of(line);
        if fields.len() < 2 || fields.len() > 3 {
            continue;
        }
        let field: &String = &fields[0];
        if *field != wanted_field {
            continue;
        }
        let value_text: &String = &fields[1];
        if !is_whole_number_text(value_text) {
            continue;
        }
        let parsed: Option<u64> = match value_text.parse::<u64>() {
            Ok(number) => Some(number),
            Err(_) => None,
        };
        let value: u64 = match parsed {
            Some(number) => number,
            None => continue,
        };
        let unit: Option<&str> = fields.get(2).map(String::as_str);
        if unit == Some("kB") {
            return Some(value.saturating_mul(BYTES_PER_KIBIBYTE));
        }
        return Some(value);
    }
    return None;
}

/// Read one process's own files,
/// answering nothing when it ended between the listing and this read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function processOf(pid): Promise<{ label: string; rssBytes: number } | typeof NO_PROCESS_READ>
/// ```
fn read_process_of(pid: &str) -> io::Result<Option<ProcessRead>> {
    let cmdline_path = Path::new("/proc").join(pid).join("cmdline");
    let cmdline_bytes: Vec<u8> = match fs::read(&cmdline_path) {
        Ok(found) => found,
        Err(error) => {
            if is_missing(&error) {
                return Ok(None);
            }
            return Err(error);
        }
    };
    let cmdline_text: String = String::from_utf8_lossy(&cmdline_bytes).into_owned();
    let mut argv: Vec<String> = Vec::new();
    for argument in cmdline_text.split('\0') {
        if !argument.is_empty() {
            argv.push(argument.to_string());
        }
    }
    let status_path = Path::new("/proc").join(pid).join("status");
    let status_bytes: Vec<u8> = match fs::read(&status_path) {
        Ok(found) => found,
        Err(error) => {
            if is_missing(&error) {
                return Ok(None);
            }
            return Err(error);
        }
    };
    let status_text: String = String::from_utf8_lossy(&status_bytes).into_owned();
    let label: Option<String> = process_label_of(&argv);
    let rss_bytes: Option<u64> = status_field(&status_text, "VmRSS");
    let found_label: String = match label {
        Some(found) => found,
        None => return Ok(None),
    };
    let found_rss: u64 = match rss_bytes {
        Some(found) => found,
        None => return Ok(None),
    };
    return Ok(Some(ProcessRead {
        label: found_label,
        rss_bytes: found_rss,
    }));
}

/// The process numbers one list of one container's scope holds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function listedNumbersOf({ cgroupPath, name }): Promise<string[]>
/// ```
fn listed_numbers_of(
    cgroup_path: &Path,
    name: &str,
) -> io::Result<Vec<String>> {
    let path = cgroup_path.join(name);
    let bytes: Vec<u8> = match fs::read(&path) {
        Ok(found) => found,
        Err(error) => {
            if is_missing(&error) {
                return Ok(Vec::new());
            }
            return Err(error);
        }
    };
    let text: String = String::from_utf8_lossy(&bytes).into_owned();
    let mut numbers: Vec<String> = Vec::new();
    for line in text.split('\n') {
        if !javascript_trimmed(line).is_empty() {
            numbers.push(line.to_string());
        }
    }
    return Ok(numbers);
}

/// The process numbers one container's cgroup lists,
/// from every list it keeps,
/// each once in first-seen order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function processNumbersOf(cgroupPath): Promise<string[]>
/// ```
fn process_numbers_of(cgroup_path: &Path) -> io::Result<Vec<String>> {
    let mut numbers: Vec<String> = Vec::new();
    for name in PROCESS_LIST_NAMES {
        let listed: Vec<String> = listed_numbers_of(cgroup_path, name)?;
        for number in listed {
            if !numbers.contains(&number) {
                numbers.push(number);
            }
        }
    }
    return Ok(numbers);
}

/// The processes of one container,
/// heaviest first,
/// with process observation supplied by the caller.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function containerProcesses({ cgroupPath, count }): Promise<ContainerProcess[]>
/// ```
pub fn container_processes_with(
    cgroup_path: &Path,
    count: usize,
    read_process: &mut dyn FnMut(&str) -> io::Result<Option<ProcessRead>>,
) -> io::Result<Vec<ContainerProcess>> {
    let pids: Vec<String> = process_numbers_of(cgroup_path)?;
    let mut processes: Vec<ContainerProcess> = Vec::new();
    for pid in pids {
        let observed: ProcessRead = match read_process(pid.as_str())? {
            Some(found) => found,
            None => continue,
        };
        let pid_number: Option<u64> = match pid.parse::<u64>() {
            Ok(number) => Some(number),
            Err(_) => None,
        };
        if let Some(number) = pid_number {
            processes.push(ContainerProcess {
                pid: number,
                rss_bytes: observed.rss_bytes,
                label: observed.label,
            });
        }
    }
    processes.sort_by(|left, right| return right.rss_bytes.cmp(&left.rss_bytes));
    processes.truncate(count);
    return Ok(processes);
}

/// The processes of one container,
/// heaviest first,
/// read from the process table.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function containerProcesses({ cgroupPath, count }): Promise<ContainerProcess[]>
/// ```
pub fn container_processes(
    cgroup_path: &Path,
    count: usize,
) -> io::Result<Vec<ContainerProcess>> {
    return container_processes_with(
        cgroup_path,
        count,
        &mut |pid: &str| return read_process_of(pid),
    );
}

/// Sidecar tests for status parsing and process ordering.
#[cfg(test)]
#[path = "gate_measurements_processes_tests.rs"]
mod tests;
