//! What:
//!  Runs one program without a shell under a deadline,
//!  in its own process group,
//!  with captured output bounded per stream,
//!  and stops the whole group on a deadline or an overflow.
//! Why:
//!  The gate command runner and the container client both need one bounded,
//!  shell-free start whose process group is ended and whose child is reaped;
//!  program start,
//!  retry and pidfd waits come from the shared supervisor.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const started = spawn(command, args, { detached: true, stdio: ... });
//! await waitForStop({ stdout, stderr, closed, deadline });
//! ```

/// Import the shared bounded child wait that reaps a ceiling-ended child.
use monochromatic_starting_and_watching_programs::holding_a_child_waiting_for_it_and_reading_an_open_file_through_it::child_awaited_through_a_pidfd::adopt;
/// Import the adopted child that owns the unreaped process and its pidfd.
use monochromatic_starting_and_watching_programs::holding_a_child_waiting_for_it_and_reading_an_open_file_through_it::child_awaited_through_a_pidfd::OwnedChild;
/// Import the start retry that retries a refused process-table start.
use monochromatic_starting_and_watching_programs::a_start_that_is_tried_again_and_output_that_outlives_the_command::start_retry::spawn_retrying_without_blocking;
/// Import the bounded stream read and its completion event.
use crate::gate_child_captured_stream::CapturedStreamBytes;
/// Import the completion event of one captured stream's read task.
use crate::gate_child_captured_stream::ReadDone;
/// Import which captured stream a read task finished.
use crate::gate_child_captured_stream::StreamKind;
/// Import the bounded read of one captured pipe.
use crate::gate_child_captured_stream::read_bounded;
/// Import the process-group stop shared with the container cleanup.
use crate::gate_child_process_group::stop_process_group;
/// Import the outcome record the bounded runner answers.
use crate::gate_child_types::GateChildProcessOutcome;
/// Import the child exit status and its signal accessor.
use std::os::unix::process::ExitStatusExt;
/// Import the command extension that makes the child lead a process group.
use std::os::unix::process::CommandExt;
/// Import the owned descriptor conversion for pipe read ends.
use std::os::fd::OwnedFd;
/// Import filesystem command construction and standard streams.
use std::process::{
    Command,
    Stdio,
};
/// Import the duration and monotonic instants of the deadline.
use std::time::{
    Duration,
    Instant,
};
/// Import the tokio pipe receiver type.
use tokio::net::unix::pipe::Receiver;
/// Import the unbounded channel that reports each captured stream's end.
use tokio::sync::mpsc;

/// Declares the request record,
/// options record,
/// failure type and refused-start sentence of one bounded run.
#[path = "gate_child_bounded_process_request_and_failure.rs"]
mod request_and_failure;
/// Re-export the bounded run's request record,
/// failure branches and refused-start sentence.
pub use request_and_failure::{
    GateChildBoundedError,
    GateChildBoundedRequest,
    spawn_problem_text,
};
/// Re-export the bounded run's options record so crate callers reach it through this module.
pub(crate) use request_and_failure::BoundedProgramOptions;

/// Run one program under its deadline and report its exit and captured output.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function runBoundedProgram(request): Promise<CommandOutcome> { ... }
/// ```
pub async fn run_bounded_program(
    request: GateChildBoundedRequest,
) -> Result<GateChildProcessOutcome, GateChildBoundedError> {
    let options = BoundedProgramOptions {
        program: request.program,
        args: request.args,
        environment: request.environment,
        working_directory: request.working_directory,
        capture: request.capture,
        capture_limit_bytes: request.capture_limit_bytes,
        deadline_milliseconds: Some(request.deadline_milliseconds),
    };
    return run_bounded_program_options(options).await;
}

/// Run one program under an optional deadline and report its exit and captured output.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function runBoundedProgramOptions(options): Promise<CommandOutcome> { ... }
/// ```
pub(crate) async fn run_bounded_program_options(
    request: BoundedProgramOptions,
) -> Result<GateChildProcessOutcome, GateChildBoundedError> {
    let mut command: Command = Command::new(request.program.as_str());
    command.args(request.args.as_slice());
    command.stdin(Stdio::null());
    if let Some(environment) = request.environment.as_ref() {
        command.env_clear();
        command.envs(environment);
    }
    if let Some(directory) = request.working_directory.as_ref() {
        command.current_dir(directory);
    }
    // A leading group lets the stop reach helpers the program started, as the TypeScript's detached spawn does.
    command.process_group(0);
    let mut output_receiver: Option<Receiver> = None;
    let mut error_receiver: Option<Receiver> = None;
    if request.capture {
        let (output_read, output_write) = match std::io::pipe() {
            Ok(pair) => pair,
            Err(error) => {
                return Err(GateChildBoundedError::Refused {
                    message: error.to_string(),
                });
            }
        };
        let (error_read, error_write) = match std::io::pipe() {
            Ok(pair) => pair,
            Err(error) => {
                return Err(GateChildBoundedError::Refused {
                    message: error.to_string(),
                });
            }
        };
        command.stdout(Stdio::from(output_write));
        command.stderr(Stdio::from(error_write));
        let output_fd: OwnedFd = output_read.into();
        let error_fd: OwnedFd = error_read.into();
        match Receiver::from_owned_fd(output_fd) {
            Ok(receiver) => {
                output_receiver = Some(receiver);
            }
            Err(error) => {
                return Err(GateChildBoundedError::Refused {
                    message: error.to_string(),
                });
            }
        }
        match Receiver::from_owned_fd(error_fd) {
            Ok(receiver) => {
                error_receiver = Some(receiver);
            }
            Err(error) => {
                return Err(GateChildBoundedError::Refused {
                    message: error.to_string(),
                });
            }
        }
    } else {
        command.stdout(Stdio::inherit());
        command.stderr(Stdio::inherit());
    }
    let child = match spawn_retrying_without_blocking(&mut command).await {
        Ok(started) => started,
        Err(error) => {
            return Err(GateChildBoundedError::Refused {
                message: spawn_problem_text(request.program.as_str(), &error),
            });
        }
    };
    drop(command);
    let mut owned: OwnedChild = adopt(child);
    // What:     `process_group_id` is the number the started child leads, equal to its process number.
    // Why:      `OwnedChild::wait` clears its child on reap and then `id()` answers zero, so save it before waiting.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const processGroupId: number = owned.id();
    // ```
    let process_group_id: u32 = owned.id();
    let deadline: Option<Instant> = request
        .deadline_milliseconds
        .map(|milliseconds| return Instant::now() + Duration::from_millis(milliseconds));
    let (sender, mut receiver) = mpsc::unbounded_channel::<ReadDone>();
    let mut handles: Vec<tokio::task::JoinHandle<()>> = Vec::new();
    if let Some(output) = output_receiver {
        let task_sender = sender.clone();
        let limit: usize = request.capture_limit_bytes;
        handles.push(tokio::spawn(async move {
            let result: Result<CapturedStreamBytes, String> = read_bounded(output, limit)
                .await
                .map_err(|error| return error.to_string());
            let _sent: Result<(), mpsc::error::SendError<ReadDone>> = task_sender.send(ReadDone {
                stream: StreamKind::Output,
                result,
            });
        }));
    }
    if let Some(error_stream) = error_receiver {
        let task_sender = sender.clone();
        let limit: usize = request.capture_limit_bytes;
        handles.push(tokio::spawn(async move {
            let result: Result<CapturedStreamBytes, String> = read_bounded(error_stream, limit)
                .await
                .map_err(|read_error| return read_error.to_string());
            let _sent: Result<(), mpsc::error::SendError<ReadDone>> = task_sender.send(ReadDone {
                stream: StreamKind::Error,
                result,
            });
        }));
    }
    drop(sender);
    let mut child_status: Option<std::process::ExitStatus> = None;
    let mut child_done: bool = false;
    let mut output_done: bool = !request.capture;
    let mut error_done: bool = !request.capture;
    let mut output_bytes: Vec<u8> = Vec::new();
    let mut error_bytes: Vec<u8> = Vec::new();
    let mut overflowed: bool = false;
    let mut overflow_stream: &'static str = "stdout";
    let mut timed_out: bool = false;
    let mut read_failure: Option<String> = None;
    while !(child_done && output_done && error_done) && !timed_out && !overflowed {
        if read_failure.is_some() {
            break;
        }
        let remaining: Duration = deadline
            .map(|at| return at.saturating_duration_since(Instant::now()))
            .unwrap_or(Duration::ZERO);
        let timer = tokio::time::sleep(remaining);
        tokio::select! {
            waited = owned.wait(), if !child_done => {
                match waited {
                    Ok(status) => {
                        child_status = Some(status);
                        child_done = true;
                    }
                    Err(error) => {
                        read_failure = Some(error.to_string());
                        child_done = true;
                    }
                }
            }
            event = receiver.recv(), if !(output_done && error_done) => {
                match event {
                    Some(done) => {
                        match done.result {
                            Ok(captured) => {
                                if done.stream == StreamKind::Output {
                                    output_bytes = captured.bytes;
                                    if captured.overflowed {
                                        overflowed = true;
                                        overflow_stream = "stdout";
                                    }
                                    output_done = true;
                                } else {
                                    error_bytes = captured.bytes;
                                    if captured.overflowed {
                                        overflowed = true;
                                        overflow_stream = "stderr";
                                    }
                                    error_done = true;
                                }
                            }
                            Err(message) => {
                                read_failure = Some(message);
                                if done.stream == StreamKind::Output {
                                    output_done = true;
                                } else {
                                    error_done = true;
                                }
                            }
                        }
                    }
                    None => {
                        output_done = true;
                        error_done = true;
                    }
                }
            }
            _ = timer, if deadline.is_some() => {
                timed_out = true;
            }
        }
    }
    if timed_out {
        // What:     `stop_process_group` now receives the saved group id after the leader may already be reaped.
        // Why:      the group can still hold a descendant that keeps the captured output pipes open.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // await stopProcessGroup(processGroupId, owned);
        // ```
        let _reaped: Option<i32> = stop_process_group(process_group_id, &mut owned).await;
        for handle in handles {
            handle.abort();
        }
        return Err(GateChildBoundedError::TimedOut {
            deadline_milliseconds: request.deadline_milliseconds.unwrap_or_default(),
        });
    }
    if overflowed {
        let _reaped: Option<i32> = stop_process_group(process_group_id, &mut owned).await;
        for handle in handles {
            handle.abort();
        }
        return Err(GateChildBoundedError::Overflow {
            limit_bytes: request.capture_limit_bytes,
            stream_name: overflow_stream,
            stdout: String::from_utf8_lossy(output_bytes.as_slice()).into_owned(),
            stderr: String::from_utf8_lossy(error_bytes.as_slice()).into_owned(),
        });
    }
    if let Some(message) = read_failure {
        let _reaped: Option<i32> = stop_process_group(process_group_id, &mut owned).await;
        for handle in handles {
            handle.abort();
        }
        return Err(GateChildBoundedError::Refused {
            message,
        });
    }
    for handle in handles {
        handle.abort();
    }
    let status: Option<i32> = child_status.and_then(|ended| return ended.code());
    let signal: Option<i32> = child_status.and_then(|ended| return ended.signal());
    let stdout: String = String::from_utf8_lossy(output_bytes.as_slice()).into_owned();
    let stderr: String = String::from_utf8_lossy(error_bytes.as_slice()).into_owned();
    return Ok(GateChildProcessOutcome {
        status,
        signal,
        stdout,
        stderr,
    });
}
