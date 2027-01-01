//! What:
//!  Runs the commands a conflicting merge starts under bounds on their time,
//!  their process tree's memory and their process count:
//!  the one task that rebuilds built files and the package-links call that fills its build folder,
//!  and answers why a command that did not end cleanly was stopped.
//! Why:
//!  A merge runs code from the branch on this machine.
//!  The owner's answer of 2026-12-16 makes the merge run that task;
//!  a task that never ends,
//!  or takes the machine's memory or process table,
//!  must end as a conflict instead.
//!  The bounds rest on the measurement in
//!  `keep/measurement-one-plugin-build-bash-output-filter.json` of one plugin bundle built through the package task on 2026-12-16:
//!  22,486 ms of wall time,
//!  6 processes in its tree at the widest,
//!  and 905,332 KiB of summed resident memory at the highest,
//!  and on the brief's measurement that all nine plugin bundles took 110 seconds together on a busy machine.
//!  A task that prints more than the capture limit loses the start of its output in the report,
//!  as every captured step of this program does.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // await runTask('pants', ['--no-pantsd', 'export-codegen', task], folder, bounds); // { ok: true } | { ok: false, reason }
//! ```

/// The watchdog that adopts a child,
/// waits for it through its descriptor,
/// and ends its whole tree at a bound.
use monochromatic_starting_and_watching_programs::holding_a_child_waiting_for_it_and_reading_an_open_file_through_it::child_awaited_through_a_pidfd::{
    OwnedChild,
    adopt,
};
/// Starting a child with the retry a refused process start needs.
use monochromatic_starting_and_watching_programs::a_start_that_is_tried_again_and_output_that_outlives_the_command::start_retry::spawn_retrying_without_blocking;
/// Ending a child the caller owns and every process it started,
/// without sending a signal to a number another process could have taken.
use monochromatic_starting_and_watching_programs::starting_programs_catching_signals_and_keeping_their_output::child_awaited_through_a_pidfd_stopping_the_child_and_the_processes_it_started::stop_owned_child;
/// The anonymous files that collect a child's output so no reader can hold it.
use monochromatic_starting_and_watching_programs::a_start_that_is_tried_again_and_output_that_outlives_the_command::output_capture::{
    Capture,
    STEP_OUTPUT_LIMIT,
};
/// The process tree read before a stop,
/// and the start time that proves a member is still the process it names.
use monochromatic_starting_and_watching_programs::the_process_tree_the_device_and_inode_of_an_open_file_and_the_sockets::process_tree::descendants_of_read;
/// Reading a `/proc` file without waiting for a writer that may never come.
use crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::plain_file::read_plain_text_at;
/// Running the `/proc` look off the runtime's worker thread.
use monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::blocking_jobs_within_the_budget::run_blocking_job_within_the_budget;
/// A duration and a monotonic instant.
use std::time::{
    Duration,
    Instant,
};
/// `Path` borrows the directory the task runs in.
use std::path::Path;
/// The child builder,
/// its exit status and its standard streams.
use std::process::{
    Command,
    ExitStatus,
    Output,
};
/// The process-group field is on this Unix extension trait.
#[cfg(unix)]
use std::os::unix::process::CommandExt;

/// What:
///  The bounds one rebuilt-file task runs under.
/// Why:
///  The time,
///  memory and process limits are one value so a control can state small ones and the shipped call states the measured ones.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TaskBounds = { time: Duration; memoryBytes: number; processes: number };
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct TaskBounds {
    /// Longest wall time the task may run.
    pub(crate) time: Duration,
    /// Largest summed resident memory in bytes its process tree may hold.
    pub(crate) memory_bytes: u64,
    /// Most processes its tree may hold at once,
    /// the task itself included.
    pub(crate) processes: usize,
}

/// The shipped bounds of one built-file task.
///
/// Measured on 2026-12-16:
/// one plugin build through the package task took 22,486 ms of wall time,
/// held 6 processes at most and 905,332 KiB of summed resident memory at most
/// (`keep/measurement-one-plugin-build-bash-output-filter.json`),
/// and the brief records all nine bundles taking 110 seconds together on a busy machine.
/// Two minutes is 5.3 times the single build measured and still above the brief's whole-build figure;
/// 4 GiB of resident memory is 4.5 times the highest measured;
/// 64 processes is 10.6 times the widest measured tree.
/// The time bound is the same two minutes the plugin refresh allows one bundle.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const BUILT_FILE_TASK_BOUNDS = { time: 120_000, memoryBytes: 4 * 1024 ** 3, processes: 64 };
/// ```
pub(crate) const BUILT_FILE_TASK_BOUNDS: TaskBounds = TaskBounds {
    time: Duration::from_secs(120),
    memory_bytes: 4 * 1024 * 1024 * 1024,
    processes: 64,
};

/// How often the watchdog looks at a running task's tree and elapsed time.
/// Why not the ten milliseconds the library's child waits use:
/// measured on 2026-12-17 in the package's control,
/// looking every ten milliseconds scanned
/// `/proc` a hundred times a second and used 500 ms of the wrapper's processor time
/// for a task that ran 800 ms.
/// Half a second still stops a task within half a second of the 120 second bound,
/// the 4 GiB memory bound and the 64 process bound,
/// and the child's exit is still noticed at once through its pidfd while `owned.wait` is awaited.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const TASK_BOUND_POLL = 500;
/// ```
const TASK_BOUND_POLL: Duration = Duration::from_millis(500);

/// The most bytes of one `/proc/<pid>/status` file this reads,
/// the same one mebibyte the plain-file reader allows for a small file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PROC_STATUS_LIMIT = 1 << 20;
/// ```
const PROC_STATUS_LIMIT: u64 = 1 << 20;

/// The bytes a built-file task may print into one captured stream;
/// its last bytes are kept and the rest is reported as left out.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const TASK_OUTPUT_LIMIT = 8 * 1024 * 1024;
/// ```
const TASK_OUTPUT_LIMIT: usize = STEP_OUTPUT_LIMIT;

/// What:
///  How many processes and how much resident memory one process tree uses now.
/// Why:
///  The watchdog compares these with the bounds and names the measured figure when one is passed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TreeUse = { processes: number; residentKiB: number };
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct TreeUse {
    /// Living processes in the tree,
    /// the task included.
    processes: usize,
    /// Sum of their `VmRSS` figures in KiB.
    resident_kib: u64,
}

/// The `VmRSS` figure of one `/proc/<pid>/status` text,
/// in KiB.
fn resident_kib_of_status(text: &str) -> Option<u64> {
    for line in text.lines() {
        if let Some(rest) = line.strip_prefix("VmRSS:")
            && let Some(figure) = rest.split_whitespace().next()
        {
            return figure.parse().ok();
        }
    }
    return None;
}

/// What:
///  Count the living processes below `root` and sum their resident memory.
/// Why:
///  The memory and process bounds are checked against the task's whole tree,
///  not only its leader,
///  because Pants starts node and node may start a helper.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function treeUseOf(root: number): TreeUse { return { processes: 1 + descendants.length, residentKiB: sumRss(root) + sumRss(descendants) }; }
/// ```
fn tree_use_of(root: u32) -> TreeUse {
    let mut pids: Vec<i32> = vec![i32::try_from(root).unwrap_or(0)];
    if let Ok(pid) = i32::try_from(root)
        && let Some(descendants) = descendants_of_read(pid)
    {
        for member in descendants {
            pids.push(member.pid);
        }
    }
    let mut resident_kib: u64 = 0;
    let mut processes: usize = 0;
    for pid in pids {
        if pid <= 0 {
            continue;
        }
        let path: String = format!("/proc/{pid}/status");
        let Ok(text) = read_plain_text_at(Path::new(path.as_str()), PROC_STATUS_LIMIT) else {
            continue;
        };
        processes += 1;
        resident_kib =
            resident_kib.saturating_add(resident_kib_of_status(text.as_str()).unwrap_or(0));
    }
    return TreeUse {
        processes,
        resident_kib,
    };
}

/// The reason a task that passed a bound is ended with,
/// naming the bound and what it read.
fn over_bound(
    bounds: TaskBounds,
    used: TreeUse,
) -> Option<String> {
    if used.processes > bounds.processes {
        return Some(format!(
            "its process tree held {} processes, above the bound of {}",
            used.processes, bounds.processes
        ));
    }
    if used.resident_kib.saturating_mul(1024) > bounds.memory_bytes {
        return Some(format!(
            "its process tree held {} KiB of resident memory, above the bound of {} bytes",
            used.resident_kib, bounds.memory_bytes
        ));
    }
    return None;
}

/// The text a failed task leaves for the merge's message,
/// with its captured standard error's tail.
fn task_failure_text(
    status: ExitStatus,
    stderr_bytes: &[u8],
) -> String {
    let stderr: String = String::from_utf8_lossy(stderr_bytes).trim().to_owned();
    if stderr.is_empty() {
        return format!("the task ended with {status}");
    }
    return format!("the task ended with {status}: {stderr}");
}

/// Build the command that runs one Pants target in one folder.
pub(crate) fn task_command(
    task: &str,
    folder: &Path,
) -> Result<Command, String> {
    let mut command: Command = Command::new("pants");
    command
        .arg("--no-pantsd")
        .arg("export-codegen")
        .arg(task)
        .current_dir(folder);
    #[cfg(unix)]
    command.process_group(0);
    return Ok(command);
}

/// What:
///  Run one command under `bounds`,
///  stopping and reaping its whole tree at the first bound passed,
///  or at its exit,
///  and answer its captured result when it ended on its own.
/// Why:
///  The rebuilt-file task and the `chromapm package-links` call share these bounds,
///  and a caller that reads the command's own exit status chooses how to word its failure,
///  while a bound passed is an error naming the bound and what it read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function run_command(command, bounds): Promise<{ status, stdout, stderr }>
/// ```
pub(crate) async fn run_command_under_bounds(
    command: &mut Command,
    bounds: TaskBounds,
) -> Result<Output, String> {
    let capture: Capture = match Capture::new() {
        Ok(found) => found,
        Err(error) => return Err(format!("its output could not be captured: {error}")),
    };
    let (out, err) = match capture.stdio() {
        Ok(found) => found,
        Err(error) => return Err(format!("its output pipes could not be made: {error}")),
    };
    command.stdout(out).stderr(err);
    let child: std::process::Child = match spawn_retrying_without_blocking(command).await {
        Ok(found) => found,
        Err(error) => return Err(format!("it could not be started: {error}")),
    };
    let mut owned: OwnedChild = adopt(child);
    let began: Instant = Instant::now();
    loop {
        match tokio::time::timeout(TASK_BOUND_POLL, owned.wait()).await {
            Ok(Ok(status)) => {
                let captured = capture.snapshot(TASK_OUTPUT_LIMIT);
                return Ok(Output {
                    status,
                    stdout: captured.stdout,
                    stderr: captured.stderr,
                });
            }
            Ok(Err(error)) => {
                return Err(format!("waiting for it failed: {error}"));
            }
            Err(_) => {
                if began.elapsed() >= bounds.time {
                    let reason: String = format!(
                        "it did not end within {} seconds, the bound one built-file task may run",
                        bounds.time.as_secs()
                    );
                    stop_owned_child(owned, None).await;
                    return Err(reason);
                }
                let pid: u32 = owned.id();
                let measured =
                    run_blocking_job_within_the_budget(move || return tree_use_of(pid)).await;
                let used: TreeUse = match measured {
                    Ok(found) => found,
                    Err(refusal) => {
                        let reason: String =
                            format!("its process tree could not be read: {refusal}");
                        stop_owned_child(owned, None).await;
                        return Err(reason);
                    }
                };
                if let Some(over) = over_bound(bounds, used) {
                    stop_owned_child(owned, None).await;
                    return Err(over);
                }
            }
        }
    }
}

/// What:
///  Run one task under `bounds`,
///  stopping and reaping its whole tree at the first bound passed,
///  or at its exit.
/// Why:
///  The task is branch code this merge runs;
///  the watchdog reaches no process by a number taken from outside the child it owns,
///  and a bound passed is reported with the task's captured error output.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function run_task(command, bounds): Promise<void> { const output = await runCommandUnderBounds(command, bounds); if (!output.status.success()) throw taskFailureText(output.status, output.stderr); }
/// ```
pub(crate) async fn run_task_under_bounds(
    command: &mut Command,
    bounds: TaskBounds,
) -> Result<(), String> {
    let output: Output = run_command_under_bounds(command, bounds).await?;
    if output.status.success() {
        return Ok(());
    }
    return Err(task_failure_text(output.status, output.stderr.as_slice()));
}

/// Controls of the task bounds stay out of the release executable.
#[cfg(test)]
#[path = "built_files_in_conflict_task_tests.rs"]
mod tests;
