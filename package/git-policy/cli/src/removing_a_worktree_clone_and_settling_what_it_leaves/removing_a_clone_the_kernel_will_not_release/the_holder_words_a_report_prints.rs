//! What:
//!  The words that name one holder a person can act on:
//!  its mount namespace,
//!  its mount point and mount number,
//!  the task the root scan read it through,
//!  and that task's program,
//!  process number and the moment it started running.
//! Why:
//!  A mount namespace number alone tells a person nothing to close or wait for,
//!  so the report of a removal and `doctor` both name the process behind the task
//!  with the program the kernel records in `/proc/<pid>/comm`
//!  and the start time `/proc/<pid>/stat` carries.
//!  The scan's file holds the task path and no start time,
//!  so this reader resolves both from the kernel at the moment the report is read,
//!  and says plainly when the program or the start time cannot be read.
//!  Another run adds a sentence for a known holder program in one place,
//!  `a_sentence_for_a_known_holder.rs`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const line = theHolderLineForAReport(namespace, task, mountId, mountPoint, '/proc');
//! // 'namespace mnt:[…] holds it at … (mount 41, read through task /proc/1234/task/1234): process 1234 (catatonit), which has run since …'
//! ```

use super::a_sentence_for_a_known_holder::a_sentence_for_a_known_holder;
use crate::the_parts_that_run_as_root_and_the_scans_they_make::scanning_for_holders_and_reading_the_answer_back::holder_scan_text::escape_path;
use crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::plain_file::read_plain_text;
use crate::waits_logs_names_and_checksums_used_everywhere::text_time_and_records_written_like_javascript::utc_time_stamps_like_javascript::format_iso_milliseconds;
use monochromatic_starting_and_watching_programs::starting_programs_catching_signals_and_keeping_their_output::shown_so_it_cannot_rewrite_the_line::{
    TheWrappingAroundTheName,
    shown_so_it_cannot_rewrite_the_line,
};
use monochromatic_starting_and_watching_programs::which_programs_are_running_and_since_when::when_a_process_started::{
    LINUX_RESOLUTION_MS,
    LINUX_USER_HZ,
    ProcessStart,
    linux_start,
    now_ms,
    parse_linux_stat,
};
use std::path::{
    Component,
    Path,
    PathBuf,
};

/// The tree of process records a report reads when no caller names another.
/// Why:
///  A release reads `/proc` and a control plants a fixture tree there,
///  so the root travels through the functions rather than sitting in each one.
pub(crate) const PROC_ROOT: &str = "/proc";

/// What:
///  The process number the scan's task path names.
/// Why:
///  The scan keeps a thread path such as `/proc/1234/task/1235`,
///  and the process a person acts on is the process number before `task`,
///  not its thread's number.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theProcessNumberOfAScanTask(task: Path): number | undefined
/// ```
pub(crate) fn the_process_number_of_a_scan_task(task: &Path) -> Option<u32> {
    let mut names: Vec<&str> = Vec::new();
    for part in task.components() {
        match part {
            Component::Normal(name) => {
                if let Some(text) = name.to_str() {
                    names.push(text);
                }
            }
            Component::RootDir
            | Component::CurDir
            | Component::ParentDir
            | Component::Prefix(_) => {}
        }
    }
    // What: the component before `task` when the path holds one, which is the process's own folder.
    // Why:  a thread folder sits under its process folder, and that process is what the program and start time belong to.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const at = names.indexOf('task');
    // if (at > 0) return Number(names[at - 1]);
    // ```
    let mut at: Option<usize> = None;
    for (index, name) in names.iter().enumerate() {
        if *name == "task" {
            at = Some(index);
            break;
        }
    }
    if let Some(task_at) = at {
        if task_at > 0 {
            return names[task_at - 1].parse::<u32>().ok();
        }
        return None;
    }
    // What: the last numeric component when the path names a process folder directly, as a fixture does.
    // Why:  a task path without `task` still names one process a person can look at.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const name of [...names].reverse()) { const pid = Number(name); if (Number.isInteger(pid) && pid > 0) return pid; }
    // return undefined;
    // ```
    for name in names.iter().rev() {
        if let Ok(pid) = name.parse::<u32>() {
            return Some(pid);
        }
    }
    return None;
}

/// What:
///  The program and process words for one process number,
///  read from the kernel's records under `proc_root`.
/// Why:
///  A person needs the program to know what to close or wait for,
///  the number to name it,
///  and the start time to tell a reused number apart;
///  a process that has ended or a record that cannot be read is said plainly rather than dropped.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const words = theProcessWordsForAProcessNumber(4242, '/proc');
/// // 'process 4242 (catatonit), which has run since 2026-12-15T17:20:14.000Z'
/// ```
pub(crate) fn the_process_words_for_a_process_number(
    process_number: u32,
    proc_root: &Path,
) -> String {
    let program: Option<String> = the_program_of_a_process(process_number, proc_root);
    // What: the program name as a sentence may show it, or the words saying it is unknown.
    // Why:  the name is another program's own text and lands in a line a person reads,
    //  so an escape or a closing parenthesis in it cannot rewrite that line.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const shown = program === undefined ? 'program unknown' : shownSoItCannotRewriteTheLine(program, Parentheses);
    // ```
    let shown_program: String = match program.as_deref() {
        Some(name) => {
            shown_so_it_cannot_rewrite_the_line(name, TheWrappingAroundTheName::Parentheses)
        }
        None => String::from("program unknown"),
    };
    // What: the clause naming the process, its program and when it started, or what could not be read.
    // Why:  a process that ended since the scan cannot give a start time now, and the report says so rather than inventing one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const start = linuxStart(processNumber, procRoot, nowMs());
    // if (start.kind === 'running') return `process ${pid} (${shown}), which has run since ${iso(start.startedAtMs)}`;
    // if (start.kind === 'missing') return `process ${pid} (${shown}), which has ended since the scan, so its start time is unknown`;
    // return `process ${pid} (${shown}), whose start time is unknown (${start.reason})`;
    // ```
    let process_words: String = match the_start_of_a_process(process_number, proc_root) {
        ProcessStart::Running {
            started_at_ms,
            ..
        } => format!(
            "process {process_number} ({shown_program}), which has run since {}",
            format_iso_milliseconds(started_at_ms as i64)
        ),
        ProcessStart::Missing => format!(
            "process {process_number} ({shown_program}), which has ended since the scan, so its start time is unknown"
        ),
        ProcessStart::Unknown(reason) => format!(
            "process {process_number} ({shown_program}), whose start time is unknown ({reason})"
        ),
    };
    // What: the one sentence another run may add for a known holder program.
    // Why:  Podman's idle process is a holder a person releases in a particular way,
    //  and another run writes that sentence in the one place this build leaves empty.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const extra = aSentenceForAKnownHolder(program, processNumber);
    // return extra === undefined ? processWords : `${processWords}. ${extra}`;
    // ```
    return match a_sentence_for_a_known_holder(program.as_deref(), process_number) {
        Some(sentence) => format!("{process_words}. {sentence}"),
        None => process_words,
    };
}

/// What:
///  The program one process runs,
///  read from the first record the profile allows.
/// Why:
///  The wrapper's `git` profile may read the process's stat record but not its comm file,
///  and root's `zed` profile may read its thread comm file but not its stat record for another account;
///  each reader takes the first of the three that answers and says the program unknown only when all fail.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const program = firstOf([comm, taskComm, statCommand]);
/// ```
fn the_program_of_a_process(
    process_number: u32,
    proc_root: &Path,
) -> Option<String> {
    let process: PathBuf = proc_root.join(process_number.to_string());
    let candidates: [PathBuf; 2] = [
        process.join("comm"),
        process
            .join("task")
            .join(process_number.to_string())
            .join("comm"),
    ];
    for path in candidates {
        let Ok(text) = read_plain_text(path.as_path()) else {
            continue;
        };
        let name: &str = text.trim();
        if !name.is_empty() {
            return Some(String::from(name));
        }
    }
    let stat: String = read_plain_text(process.join("stat").as_path()).ok()?;
    let opened: usize = stat.find('(')?;
    let closed: usize = stat.rfind(')')?;
    if closed <= opened {
        return None;
    }
    let name: &str = stat.get(opened + 1..closed)?.trim();
    if name.is_empty() {
        return None;
    }
    return Some(String::from(name));
}

/// What:
///  When one process started,
///  from uptime when the profile allows it,
///  and from the boot time otherwise.
/// Why:
///  `/proc/uptime` is refused under both the `git` and the `zed` profile on this machine,
///  while `/proc/stat` and the process's own stat record are allowed;
///  the boot time's whole seconds give the start to the tick the stat record carries.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const start = linuxStart(pid) ?? startFromBootTime(pid, btime);
/// ```
fn the_start_of_a_process(
    process_number: u32,
    proc_root: &Path,
) -> ProcessStart {
    let start: ProcessStart = linux_start(i64::from(process_number), proc_root, now_ms());
    if !matches!(start, ProcessStart::Unknown(_)) {
        return start;
    }
    let process: PathBuf = proc_root.join(process_number.to_string());
    let stat_path: PathBuf = process.join("stat");
    let stat: String = match read_plain_text(stat_path.as_path()) {
        Ok(text) => text,
        Err(error) if matches!(error.raw_os_error(), Some(libc::ENOENT) | Some(libc::ESRCH)) => {
            return ProcessStart::Missing;
        }
        Err(error) => {
            return ProcessStart::Unknown(format!(
                "reading {} failed: {error}",
                stat_path.display()
            ));
        }
    };
    let Some((state, ticks)) = parse_linux_stat(stat.as_str()) else {
        return ProcessStart::Unknown(String::from("Malformed Linux process stat."));
    };
    if state == "Z" || state == "X" {
        return ProcessStart::Missing;
    }
    let Some(boot_time) = the_boot_time(proc_root) else {
        return ProcessStart::Unknown(String::from("Malformed /proc/stat."));
    };
    let ticks_ms: f64 = (ticks as f64) * 1000.0 / (LINUX_USER_HZ as f64);
    return ProcessStart::Running {
        started_at_ms: boot_time * 1000.0 + ticks_ms,
        resolution_ms: LINUX_RESOLUTION_MS,
    };
}

/// The machine's boot time in seconds since the epoch,
/// from `/proc/stat`'s `btime` row.
fn the_boot_time(proc_root: &Path) -> Option<f64> {
    let text: String = read_plain_text(proc_root.join("stat").as_path()).ok()?;
    for line in text.lines() {
        let Some(rest) = line.strip_prefix("btime ") else {
            continue;
        };
        let seconds: f64 = rest.trim().parse().ok()?;
        if seconds.is_finite() {
            return Some(seconds);
        }
    }
    return None;
}

/// What:
///  The process words for the task path one scan row carries.
/// Why:
///  A scan row names the task it read a namespace's table through,
///  and the process number is read from that path so a report never needs another field.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const words = theProcessWordsForAScanTask(Path.from('/proc/1234/task/1234'), '/proc');
/// ```
pub(crate) fn the_process_words_for_a_scan_task(
    task: &Path,
    proc_root: &Path,
) -> String {
    let Some(process_number) = the_process_number_of_a_scan_task(task) else {
        return String::from("a process whose number the scan's task path does not name");
    };
    return the_process_words_for_a_process_number(process_number, proc_root);
}

/// What:
///  One holder namespace and one mount of it,
///  as a report a person acts on names it.
/// Why:
///  The scan keeps a namespace and its mounts,
///  and a person releases the mount through the process the scan read it through,
///  so one line names the namespace,
///  the mount point and number,
///  the task path,
///  and the process's program,
///  number and start time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const line = theHolderLineForAReport(namespace, task, mountId, mountPoint, '/proc');
/// ```
pub(crate) fn the_holder_line_for_a_report(
    namespace: &str,
    task: &Path,
    mount_id: u64,
    mount_point: &Path,
    proc_root: &Path,
) -> String {
    let process_words: String = the_process_words_for_a_scan_task(task, proc_root);
    return format!(
        "namespace {namespace} holds it at {} (mount {mount_id}, read through task {}): {process_words}",
        escape_path(mount_point),
        escape_path(task)
    );
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "the_holder_words_a_report_prints_tests.rs"]
mod tests;
