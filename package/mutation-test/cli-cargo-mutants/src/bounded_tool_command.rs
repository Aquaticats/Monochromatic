//! What:
//!  The supervisor that starts one command with `std::process::Command`
//!  and awaits it on tokio with bounded captured output and cleanup.
//! Why:
//!  The Git crate and the mutation engine need one runner that owns what it starts,
//!  bounds every wait and keeps both output streams in anonymous files
//!  so a full pipe or a descendant holding a stream never blocks the wait.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! import { spawn } from 'node:child_process';
//! ```

/// Import the bounded failure records.
use crate::bounded_tool_error::BoundedToolError;
/// Import the shared options record.
use crate::bounded_tool_command_options::{
    BoundedToolOptions,
    OutputTarget,
    StandardInput,
};
/// Import the result record and status conversion.
use crate::bounded_tool_output::{
    BoundedToolOutput,
    SIGNAL_EXIT_STATUS,
    status_and_signal_of,
};
/// Import the shared stop of a child and the processes it started.
use monochromatic_starting_and_watching_programs::starting_programs_catching_signals_and_keeping_their_output::child_awaited_through_a_pidfd_stopping_the_child_and_the_processes_it_started::stop_owned_child;
/// Import the anonymous-file capture and its tail bound.
use monochromatic_starting_and_watching_programs::a_start_that_is_tried_again_and_output_that_outlives_the_command::output_capture::{
    Capture,
    STEP_OUTPUT_LIMIT,
};
/// Import the retrying start that does not block a worker.
use monochromatic_starting_and_watching_programs::a_start_that_is_tried_again_and_output_that_outlives_the_command::start_retry::spawn_retrying_without_blocking;
/// Import the child adopted at its start and awaited through a pidfd.
use monochromatic_starting_and_watching_programs::holding_a_child_waiting_for_it_and_reading_an_open_file_through_it::child_awaited_through_a_pidfd::{
    OwnedChild,
    adopt,
};
/// Import process-group kill for fixture groups.
use crate::bounded_tool_process_group::kill_group;
/// Import stdin/stdout setup calls.
use std::io::{
    Seek,
    SeekFrom,
    Write,
};
/// Import process construction and stream targets.
use std::process::{
    Command,
    ExitStatus,
    Stdio,
};
/// Import the Unix process-group setup method.
use std::os::unix::process::CommandExt;
/// Import the runtime duration type.
use std::time::Duration;

/// What:
///  Keeps the started child and its group owned until the call ends,
///  so dropping the future or returning early still ends them.
/// Why:
///  A cancelled task must not leave a child or a fixture group behind.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// try { await work } finally { endGroup(); }
/// ```
struct RunningGuard {
    /// The adopted child while the call waits.
    owned: Option<OwnedChild>,
    /// The child's process id for hooks.
    process_id: u32,
    /// Its process group when it leads one.
    group: Option<u32>,
    /// Retires the group from the fixture reaper.
    on_ended: Option<Box<dyn FnOnce(u32) + Send>>,
}

/// What:
///  Cleanup on an unwatched drop or early return.
/// Why:
///  A dropped future runs this destructor synchronously and cannot await.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// finally { killGroup(group); owned.endWithTree(); onEnded(pid); }
/// ```
impl Drop for RunningGuard {
    /// End the child tree,
    /// kill its group and retire the group hook.
    fn drop(&mut self) {
        let group: Option<u32> = self.group.take();
        if let Some(number) = group {
            let _killed: bool = kill_group(number);
        }
        if let Some(mut owned) = self.owned.take() {
            let _left_running: bool = owned.end_with_the_processes_it_started();
        }
        if let Some(hook) = self.on_ended.take() {
            hook(self.process_id);
        }
    }
}

/// What:
///  Connects the child's standard input from the chosen source.
/// Why:
///  Bytes go into an anonymous memfd so no `/tmp` file exists and no writer pipe can linger.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// command.stdin = input === 'inherit' ? 'inherit' : input === 'null' ? 'ignore' : bytesFile(input.bytes);
/// ```
fn apply_input(
    input: StandardInput,
    command: &mut Command,
) -> Result<(), BoundedToolError> {
    match input {
        StandardInput::Inherit => {
            command.stdin(Stdio::inherit());
        }
        StandardInput::Null => {
            command.stdin(Stdio::null());
        }
        StandardInput::Bytes(bytes) => {
            let descriptor: std::os::fd::OwnedFd = rustix::fs::memfd_create(
                "standard input",
                rustix::fs::MemfdFlags::CLOEXEC,
            )
            .map_err(std::io::Error::from)?;
            let mut file: std::fs::File = std::fs::File::from(descriptor);
            file.write_all(bytes.as_slice())?;
            file.seek(SeekFrom::Start(0))?;
            command.stdin(Stdio::from(file));
        }
    }
    return Ok(());
}

/// What:
///  Connects one output stream to its chosen target.
/// Why:
///  Captured streams use anonymous files and never pipes,
///  so a full pipe or a lingering writer cannot hold the wait.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// command.stdout = target === 'capture' ? captureFile : target === 'inherit' ? 'inherit' : 'ignore';
/// ```
fn apply_output(
    target: OutputTarget,
    captured: Option<Stdio>,
    standard_output: bool,
    command: &mut Command,
) {
    let stream: Stdio = match target {
        OutputTarget::Capture => match captured {
            Some(stdio) => stdio,
            None => Stdio::null(),
        },
        OutputTarget::Inherit => Stdio::inherit(),
        OutputTarget::Discard => Stdio::null(),
    };
    if standard_output {
        let _set: &mut Command = command.stdout(stream);
    } else {
        let _set: &mut Command = command.stderr(stream);
    }
}

/// What:
///  Builds a result snapshot from the capture and the finished status.
/// Why:
///  Every exit path returns at most the last `STEP_OUTPUT_LIMIT` bytes of each captured stream.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const { stdout, stderr, notes } = capture.snapshot(limit);
/// ```
fn snapshot_output(
    capture: Option<&Capture>,
    status: i32,
    signal: Option<String>,
    process_id: Option<u32>,
) -> BoundedToolOutput {
    let (standard_output, standard_error, notes) = match capture {
        Some(files) => {
            let captured = files.snapshot(STEP_OUTPUT_LIMIT);
            (captured.stdout, captured.stderr, captured.notes)
        }
        None => (Vec::new(), Vec::new(), Vec::new()),
    };
    return BoundedToolOutput {
        status,
        signal,
        standard_output,
        standard_error,
        notes,
        process_id,
    };
}

/// What:
///  Starts and waits for one command with the chosen options,
///  awaiting the child on the current tokio runtime.
/// Why:
///  The runner uses the shared retrying start and pidfd wait,
///  keeps bounded output in anonymous files,
///  and ends the tree at a deadline or on drop.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const result = await supervise(command, options);
/// ```
pub async fn run_bounded_command_awaiting(
    command: &mut Command,
    options: BoundedToolOptions,
) -> Result<BoundedToolOutput, BoundedToolError> {
    let BoundedToolOptions {
        deadline,
        standard_input,
        standard_output,
        standard_error,
        process_group,
        on_started,
        on_ended,
    } = options;
    let program: String = command.get_program().to_string_lossy().into_owned();
    let capture: Option<Capture> = if standard_output == OutputTarget::Capture
        || standard_error == OutputTarget::Capture
    {
        Some(Capture::new()?)
    } else {
        None
    };
    if let Some(files) = capture.as_ref() {
        let (out, err) = files.stdio()?;
        apply_output(standard_output, Some(out), true, command);
        apply_output(standard_error, Some(err), false, command);
    } else {
        apply_output(standard_output, None, true, command);
        apply_output(standard_error, None, false, command);
    }
    apply_input(standard_input, command)?;
    if process_group {
        let _grouped: &mut Command = command.process_group(0);
    }
    let child: std::process::Child = match spawn_retrying_without_blocking(command).await {
        Ok(started) => started,
        Err(source) => {
            return Err(BoundedToolError::Start {
                program,
                source,
            });
        }
    };
    let process_id: u32 = child.id();
    if let Some(hook) = on_started {
        hook(process_id);
    }
    let mut guard: RunningGuard = RunningGuard {
        owned: Some(adopt(child)),
        process_id,
        group: if process_group {
            Some(process_id)
        } else {
            None
        },
        on_ended,
    };
    let wait_step: WaitStep = match deadline {
        Some(limit) => {
            let owned: &mut OwnedChild = match guard.owned.as_mut() {
                Some(existing) => existing,
                None => {
                    return Err(BoundedToolError::Wait {
                        program,
                        source: std::io::Error::other("the child was already taken"),
                    });
                }
            };
            match tokio::time::timeout(limit, owned.wait()).await {
                Ok(finished) => WaitStep::Finished(finished),
                Err(_) => WaitStep::Deadline(limit),
            }
        }
        None => {
            let owned: &mut OwnedChild = match guard.owned.as_mut() {
                Some(existing) => existing,
                None => {
                    return Err(BoundedToolError::Wait {
                        program,
                        source: std::io::Error::other("the child was already taken"),
                    });
                }
            };
            WaitStep::Finished(owned.wait().await)
        }
    };
    match wait_step {
        WaitStep::Finished(Ok(status)) => {
            let _reaped: Option<OwnedChild> = guard.owned.take();
            finish_group(&mut guard);
            let (exit_status, signal) = status_and_signal_of(status);
            return Ok(snapshot_output(
                capture.as_ref(),
                exit_status,
                signal,
                Some(process_id),
            ));
        }
        WaitStep::Finished(Err(source)) => {
            drop(guard);
            return Err(BoundedToolError::Wait {
                program,
                source,
            });
        }
        WaitStep::Deadline(limit) => {
            if let Some(owned) = guard.owned.take() {
                stop_owned_child(owned, None).await;
            }
            finish_group(&mut guard);
            let output: BoundedToolOutput = snapshot_output(
                capture.as_ref(),
                SIGNAL_EXIT_STATUS,
                Some(String::from("SIGKILL")),
                Some(process_id),
            );
            return Err(BoundedToolError::Deadline {
                program,
                deadline: limit,
                output: Box::new(output),
            });
        }
    }
}

/// What:
///  How the wait for one child ended.
/// Why:
///  The finished and timed-out branches clean up differently.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type WaitStep = { kind: 'finished'; result: Result<ExitStatus> } | { kind: 'deadline'; limit: Duration };
/// ```
enum WaitStep {
    /// The wait answered with an exit status or an error.
    Finished(/** The exit status or the wait error. */ std::io::Result<ExitStatus>),
    /// The deadline passed with the child still waiting.
    Deadline(/** The bound that expired while the child still ran. */ Duration),
}

/// What:
///  Kills the child's process group when it leads one and retires its hook.
/// Why:
///  A fixture program's background descendants must end even after its leader exits.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// killGroup(group); onEnded(pid);
/// ```
fn finish_group(guard: &mut RunningGuard) {
    let group: Option<u32> = guard.group.take();
    if let Some(number) = group {
        let _killed: bool = kill_group(number);
    }
    if let Some(hook) = guard.on_ended.take() {
        hook(guard.process_id);
    }
}

/// What:
///  Runs one command synchronously through the same supervisor.
/// Why:
///  A caller outside the runtime gets the same cleanup,
///  and a multi-thread runtime caller blocks in place instead of nesting.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// runSync(command, options);
/// ```
pub fn run_bounded_command(
    command: &mut Command,
    options: BoundedToolOptions,
) -> Result<BoundedToolOutput, BoundedToolError> {
    return crate::bounded_tool_runtime_bridge::run_future_to_completion(
        run_bounded_command_awaiting(command, options),
    );
}
