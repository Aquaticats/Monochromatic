//! What:
//!  The processes of one running gate container,
//!  named by what they are and charged by their resident set size.
//! Why:
//!  A memory sample says how much is charged;
//!  this reader says who holds it,
//!  naming nextest's exact test process and other programs by their basename and
//!  first argument.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! containerProcesses({ cgroupPath, count }); processLabelOf({ argv });
//! ```

/// Import the absent-file answer of the operating system.
use crate::scope_accounting_file_error_codes::is_missing;
/// Import JavaScript-compatible trimming.
use crate::installation_javascript_text::javascript_trimmed;
/// Import the shared whole-number text predicate.
use crate::gate_verdict_arguments::is_whole_number_text;
/// Import the label rule already ported for scope accounting.
pub use crate::scope_accounting_process_labels::process_label_of;
/// Import filesystem reading for the process files and cgroup lists.
use std::fs;
/// Import the input/output error type for an unreadable process or scope.
use std::io;
/// Import path types naming one control group and its process files.
use std::path::Path;

/// Milliseconds between two reads of a container's processes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const gateProcessPollMilliseconds = 1_000;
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
const PROCESS_LIST_NAMES: [&str; 2] = [
    "cgroup.procs",
    "container/cgroup.procs",
];

/// One process of a container,
/// as this reader names it and charges it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ContainerProcess = { pid: number; rssBytes: number; label: string };
/// ```
#[derive(Clone, Debug, Eq, PartialEq, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GateChildContainerProcess {
    /// The process number on this host.
    pub pid: u64,
    /// Its resident set size,
    /// in bytes.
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
pub struct GateChildProcessRead {
    /// The label read from the process's argument array.
    pub label: String,
    /// The process's resident set size in bytes.
    pub rss_bytes: u64,
}

/// Split one status line into non-empty tab-or-space separated fields.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// line.trim().replaceAll('\t', ' ').split(' ').filter((field) => field !== '');
/// ```
fn line_fields(line: &str) -> Vec<String> {
    let trimmed: &str = javascript_trimmed(line);
    let mut fields: Vec<String> = Vec::new();
    for field in trimmed.split([' ', '\t']) {
        if !field.is_empty() {
            fields.push(field.to_owned());
        }
    }
    return fields;
}

/// One field of a process's status file,
/// such as `VmRSS`,
/// as a whole number of bytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function statusField({ status, name }): number | typeof FIGURE_NOT_WRITTEN
/// ```
pub fn status_field(
    status: &str,
    name: &str,
) -> Option<u64> {
    let wanted: String = format!("{name}:");
    for line in status.split('\n') {
        let fields: Vec<String> = line_fields(line);
        if fields.len() < 2 || fields.len() > 3 {
            continue;
        }
        if fields[0] != wanted {
            continue;
        }
        let value_text: &str = fields[1].as_str();
        if !is_whole_number_text(value_text) {
            continue;
        }
        let value: u64 = match value_text.parse::<u64>() {
            Ok(number) => number,
            Err(_) => continue,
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
fn read_process_of(pid: &str) -> io::Result<Option<GateChildProcessRead>> {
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
    let cmdline_text: String = String::from_utf8_lossy(cmdline_bytes.as_slice()).into_owned();
    let mut argv: Vec<String> = Vec::new();
    for argument in cmdline_text.split('\0') {
        if !argument.is_empty() {
            argv.push(argument.to_owned());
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
    let status_text: String = String::from_utf8_lossy(status_bytes.as_slice()).into_owned();
    let label: Option<String> = process_label_of(argv.as_slice());
    let rss_bytes: Option<u64> = status_field(status_text.as_str(), "VmRSS");
    let found_label: String = match label {
        Some(found) => found,
        None => return Ok(None),
    };
    let found_rss: u64 = match rss_bytes {
        Some(found) => found,
        None => return Ok(None),
    };
    return Ok(Some(GateChildProcessRead {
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
    let bytes: Vec<u8> = match fs::read(path) {
        Ok(found) => found,
        Err(error) => {
            if is_missing(&error) {
                return Ok(Vec::new());
            }
            return Err(error);
        }
    };
    let text: String = String::from_utf8_lossy(bytes.as_slice()).into_owned();
    let mut numbers: Vec<String> = Vec::new();
    for line in text.split('\n') {
        if !javascript_trimmed(line).is_empty() {
            numbers.push(line.to_owned());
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
    read_process: &mut dyn FnMut(&str) -> io::Result<Option<GateChildProcessRead>>,
) -> io::Result<Vec<GateChildContainerProcess>> {
    let pids: Vec<String> = process_numbers_of(cgroup_path)?;
    let mut processes: Vec<GateChildContainerProcess> = Vec::new();
    for pid in pids {
        let observed: Option<GateChildProcessRead> = read_process(pid.as_str())?;
        let found: GateChildProcessRead = match observed {
            Some(found) => found,
            None => continue,
        };
        let number: Option<u64> = match pid.trim().parse::<u64>() {
            Ok(parsed) => Some(parsed),
            Err(_) => None,
        };
        if let Some(parsed) = number {
            processes.push(GateChildContainerProcess {
                pid: parsed,
                rss_bytes: found.rss_bytes,
                label: found.label,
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
) -> io::Result<Vec<GateChildContainerProcess>> {
    return container_processes_with(
        cgroup_path,
        count,
        &mut |pid: &str| return read_process_of(pid),
    );
}
