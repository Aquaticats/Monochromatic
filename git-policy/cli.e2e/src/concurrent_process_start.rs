//! What:
//!  Starts a command in its own process group,
//!  captures both streams through pipes and settles on the runtime.
//! Why:
//!  The concurrent suite needs one handle that can be killed by group,
//!  polled for settlement and awaited for the same outcome as the TypeScript runner.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const running = startProcess(spec);
//! running.killGroup();
//! await running.outcome;
//! ```

/// Import the command record and the shared command-start error text.
/// What:
///     `CommandSpec` carries the complete start inputs and `could_not_start` formats the captured refusal.
/// Why:
///     Both starting and running a command to settlement need the same fields and refusal words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { CommandSpec } from './process-fixture.ts';
/// import { FixtureCommandError } from './process-fixture.ts';
/// ```
use crate::concurrent_process_command::{
    CommandSpec,
    could_not_start,
};

/// Import the active group registry and the group kill function.
/// What:
///     Registration makes `killActiveGroups` reach this group and removal happens at settlement.
/// Why:
///     A scenario timeout must be able to end every unsettled group it started.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// activeGroups.add(killGroup);
/// activeGroups.delete(killGroup);
/// ```
use crate::concurrent_process_active_groups::{
    ActiveGroup,
    kill_process_group_pid,
    register_active_group,
    remove_active_group,
};

/// Import the captured result and settlement state.
/// What:
///     `CapturedProcess`,
/// `new_settlement` and `SettlementState` hold the one result.
/// Why:
///     Settling happens in a background task while callers poll and await the state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const outcome = (async function settle() { ... })();
/// ```
use crate::concurrent_process_settlement::{
    CapturedProcess,
    SettlementPublisher,
    SettlementState,
    new_settlement,
};

/// Import the shared outcome record returned by the running handle.
/// What:
///     `ProcessOutcome` is the ledger's settled process record.
/// Why:
///     Attempt and auxiliary records use one shape for all result data.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ProcessOutcome } from './process-fixture.ts';
/// ```
use crate::concurrent_report_ledger_model::ProcessOutcome;

/// Import the shared child start that retries a refused `EAGAIN` start.
/// What:
///     `RetryStart::spawn_retrying` starts the standard-library child within the retry budget.
/// Why:
///     Every child start in the repository goes through the one shared supervisor.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const child = spawn(command, args);
/// ```
use monochromatic_starting_and_watching_programs::a_start_that_is_tried_again_and_output_that_outlives_the_command::start_retry::RetryStart;

/// Import the owned child wait built on a pidfd.
/// What:
///     `adopt` takes a started child and `OwnedChild::wait` awaits its exit without blocking a worker.
/// Why:
///     The shared supervisor owns reaping and keeps a refused start free of a live child.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await once(child, 'close');
/// ```
use monochromatic_starting_and_watching_programs::holding_a_child_waiting_for_it_and_reading_an_open_file_through_it::child_awaited_through_a_pidfd::{
    OwnedChild,
    adopt,
};

/// Import the shared reader of how a finished child ended.
/// What:
///     `outcome_of` separates a normal exit code from a terminating signal number.
/// Why:
///     The captured outcome stores `-1` plus the signal name when a signal ended the child.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// child.exitCode ?? -1; child.signalCode;
/// ```
use monochromatic_starting_and_watching_programs::starting_programs_catching_signals_and_keeping_their_output::how_a_child_program_ended::{
    ChildOutcome,
    outcome_of,
};
/// Import the shared signal name table.
/// What:
///     `signal_name` turns a terminating signal number into Node's `SIGTERM`-style name.
/// Why:
///     The captured outcome stores the same word Node reports.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { signalName } from '@monochromatic-dev/starting-and-watching-programs';
/// ```
use monochromatic_starting_and_watching_programs::naming_a_signal_from_its_number::signal_name::signal_name;

/// Import the owning descriptor and the Unix process group configuration.
/// What:
///     `OwnedFd` owns a pipe end and `CommandExt::process_group` puts the child in a new group.
/// Why:
///     Raw pipe ends move into the runtime's pipe wrappers and the child becomes its group leader.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// spawn(command, args, { detached: true, stdio: [..., 'pipe', 'pipe'] });
/// ```
use std::os::fd::OwnedFd;
/// What:
///  `CommandExt` is the Unix-only trait that adds `process_group` to the standard command builder,
///  which puts the started child in a new process group of its own.
///  Its sibling on the builder is `pre_exec`,
///  which runs arbitrary code in the child before it starts.
/// Why:
///  every wrapper process the suite starts must be its own group leader,
///  so a timeout or cancellation can kill the whole group and nothing else.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// spawn(command, args, { detached: true });
/// ```
use std::os::unix::process::CommandExt;

/// Import the standard command builder and stream configuration.
/// What:
///     `Command` describes the child and `Stdio` gives it null or pipe streams.
/// Why:
///     The child runs directly without a shell.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawn } from 'node:child_process';
/// ```
use std::process::{
    Command,
    Stdio,
};

/// Import the reference counter shared between a running handle and its group entry.
/// What:
///     `Arc<ActiveGroup>` lets the handle kill its group after the registry entry is gone.
/// Why:
///     `killGroup` remains callable after settlement and must ignore an absent group.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// killGroup();
/// ```
use std::sync::Arc;

/// Import the monotonic clock used for the captured duration.
/// What:
///     `Instant` measures start to settlement in monotonic time.
/// Why:
///     The TypeScript outcome stores rounded milliseconds from `performance.now()`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// Math.round(performance.now() - startedAt);
/// ```
use std::time::Instant;

/// Import the asynchronous pipe read and write traits.
/// What:
///     `read_to_end` drains a receiver and `write_all` writes standard input to its sender.
/// Why:
///     Both streams are drained while the child runs and input is written asynchronously.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// consumeText(child.stdout);
/// child.stdin?.end(spec.input);
/// ```
use tokio::io::{
    AsyncReadExt as _,
    AsyncWriteExt as _,
};

/// Import the runtime pipe ends that register with the reactor before the start.
/// What:
///     `Receiver` reads a child stream and `Sender` writes standard input without blocking a worker.
/// Why:
///     Pipes are made before the start so a failure leaves no child behind.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// child.stdout; child.stderr; child.stdin;
/// ```
use tokio::net::unix::pipe::{
    Receiver,
    Sender,
};

/// What:
///  The pieces of one child start that are not yet wrapped in a running handle.
/// Why:
///  `startProcess` wraps them in a settlement task while `runBytes` collects them directly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { child, stdout, stderr, pid }
/// ```
struct SpawnedChild {
    /// Shared supervisor's owned child,
    /// awaited through its pidfd.
    owned: OwnedChild,
    /// Read end of the child's standard output.
    standard_output: Receiver,
    /// Read end of the child's standard error.
    standard_error: Receiver,
    /// Monotonic moment just before the start.
    started_at: Instant,
    /// Group leader process number.
    pid: u32,
    /// Same number as a signed process group identifier.
    group_pid: i32,
}

/// What:
///  A running child process in its own process group.
/// Why:
///  Callers poll settlement,
///  wait for the captured outcome,
///  read its process number and kill the whole group.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RunningProcess = Readonly<{
///   pid: number;
///   outcome: Promise<ProcessOutcome>;
///   isSettled: () => boolean;
///   killGroup: () => void;
/// }>;
/// ```
pub struct RunningProcess {
    /// Group leader process number.
    pid: u32,
    /// Registry entry whose group number `kill_group` signals.
    group: Arc<ActiveGroup>,
    /// Shared settlement flag and captured result.
    state: Arc<SettlementState>,
}

/// Methods for reading,
/// killing and awaiting a running process.
impl RunningProcess {
    /// What:
    ///  Return the group leader's process number.
    /// Why:
    ///  Scenarios record the started client and service process numbers.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// running.pid
    /// ```
    pub fn pid(&self) -> u32 {
        return self.pid;
    }

    /// What:
    ///  Report whether the leader exited and both output streams closed.
    /// Why:
    ///  Marker waits stop when the watched process settles.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// running.isSettled()
    /// ```
    pub fn is_settled(&self) -> bool {
        return self.state.is_settled();
    }

    /// What:
    ///  Send `SIGKILL` to the whole process group,
    ///  ignoring an already absent group.
    /// Why:
    ///  A scenario timeout ends the wrapper,
    ///  real Git,
    ///  hooks and editors by their shared group number.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// running.killGroup();
    /// ```
    pub fn kill_group(&self) -> Result<(), String> {
        return kill_process_group_pid(self.group.pid);
    }

    /// What:
    ///  Wait for settlement and return its captured outcome.
    /// Why:
    ///  Run helpers and scenarios await one record with streams,
    ///  exit code,
    ///  signal and rounded duration.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// await running.outcome
    /// ```
    pub async fn outcome(&self) -> ProcessOutcome {
        let captured: Arc<CapturedProcess> = self.state.wait().await;
        return captured.process_outcome();
    }
}

/// What:
///  Start one command in a new process group and begin capturing its streams.
/// Why:
///  `startProcess` returns immediately while settlement runs as a runtime task.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function startProcess(spec: CommandSpec): RunningProcess {
///   const child = spawn(spec.command, [...spec.args], { cwd: spec.cwd, env: spec.env, detached: true, stdio: [input ? 'pipe' : 'ignore', 'pipe', 'pipe'] });
///   ...
///   return { pid, outcome, isSettled, killGroup };
/// }
/// ```
pub fn start_process(spec: CommandSpec) -> Result<RunningProcess, String> {
    let spawned: SpawnedChild = spawn_command(spec, true)?;
    let pid: u32 = spawned.pid;
    let group_pid: i32 = spawned.group_pid;
    let owned: OwnedChild = spawned.owned;
    let standard_output: Receiver = spawned.standard_output;
    let standard_error: Receiver = spawned.standard_error;
    let started_at: Instant = spawned.started_at;
    let group: Arc<ActiveGroup> = register_active_group(group_pid);
    let (state, publisher): (Arc<SettlementState>, SettlementPublisher) = new_settlement();
    let task_group: Arc<ActiveGroup> = Arc::clone(&group);
    tokio::spawn(async move {
        let captured: CapturedProcess =
            collect_process(owned, standard_output, standard_error, started_at).await;
        // Remove the group before publishing so a caller that awaits the outcome sees no live registry entry.
        remove_active_group(task_group.id);
        publisher.publish(captured);
    });
    return Ok(RunningProcess {
        pid,
        group,
        state,
    });
}

/// What:
///  Run one command to settlement and return its exact captured result.
/// Why:
///  `runBytes` needs the raw bytes and does not register a group or expose a handle.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const child = spawn(spec.command, spec.args, { cwd: spec.cwd, env: spec.env, stdio: ['ignore', 'pipe', 'pipe'] });
/// const [stdout, stderr] = await Promise.all([consumeBuffer(child.stdout), consumeText(child.stderr)]);
/// ```
pub(crate) async fn run_to_settlement(
    spec: CommandSpec,
    isolate_process_group: bool,
) -> Result<CapturedProcess, String> {
    let spawned: SpawnedChild = spawn_command(spec, isolate_process_group)?;
    let owned: OwnedChild = spawned.owned;
    let standard_output: Receiver = spawned.standard_output;
    let standard_error: Receiver = spawned.standard_error;
    let started_at: Instant = spawned.started_at;
    return Ok(collect_process(owned, standard_output, standard_error, started_at).await);
}

/// What:
///  Build and start one child with its pipes attached,
///  releasing the parent's stream copies before returning.
/// Why:
///  Both `startProcess` and `runBytes` share the same direct start and capture setup.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const child = spawn(program, args, { cwd, env, detached, stdio });
/// ```
fn spawn_command(
    spec: CommandSpec,
    isolate_process_group: bool,
) -> Result<SpawnedChild, String> {
    let CommandSpec {
        command: program,
        args,
        cwd,
        env,
        input,
    } = spec;
    let runtime_present: bool = tokio::runtime::Handle::try_current().is_ok();
    if !runtime_present {
        return Err(could_not_start(program.as_path()));
    }
    let started_at: Instant = Instant::now();
    let mut child_command: Command = Command::new(&program);
    child_command.args(args);
    child_command.current_dir(cwd);
    child_command.env_clear();
    child_command.envs(env);
    if isolate_process_group {
        child_command.process_group(0);
    }
    let mut pending_input: Option<(Sender, String)> = None;
    match input {
        Some(text) => {
            let (stdin_reader, stdin_writer) = match std::io::pipe() {
                Ok(pair) => pair,
                Err(_refused) => return Err(could_not_start(program.as_path())),
            };
            let sender: Sender = match Sender::from_owned_fd(OwnedFd::from(stdin_writer)) {
                Ok(opened) => opened,
                Err(_refused) => return Err(could_not_start(program.as_path())),
            };
            child_command.stdin(Stdio::from(stdin_reader));
            pending_input = Some((sender, text));
        }
        None => {
            child_command.stdin(Stdio::null());
        }
    }
    let (stdout_reader, stdout_writer) = match std::io::pipe() {
        Ok(pair) => pair,
        Err(_refused) => return Err(could_not_start(program.as_path())),
    };
    let (stderr_reader, stderr_writer) = match std::io::pipe() {
        Ok(pair) => pair,
        Err(_refused) => return Err(could_not_start(program.as_path())),
    };
    let standard_output: Receiver = match Receiver::from_owned_fd(OwnedFd::from(stdout_reader)) {
        Ok(opened) => opened,
        Err(_refused) => return Err(could_not_start(program.as_path())),
    };
    let standard_error: Receiver = match Receiver::from_owned_fd(OwnedFd::from(stderr_reader)) {
        Ok(opened) => opened,
        Err(_refused) => return Err(could_not_start(program.as_path())),
    };
    child_command.stdout(Stdio::from(stdout_writer));
    child_command.stderr(Stdio::from(stderr_writer));
    let child = match child_command.spawn_retrying() {
        Ok(started) => started,
        Err(_refused) => return Err(could_not_start(program.as_path())),
    };
    child_command.stdin(Stdio::null());
    child_command.stdout(Stdio::null());
    child_command.stderr(Stdio::null());
    let pid: u32 = child.id();
    let group_pid: i32 = match i32::try_from(pid) {
        Ok(converted) => converted,
        Err(_too_large) => {
            let mut unstarted: OwnedChild = adopt(child);
            let _left_running: bool = unstarted.end_and_reap();
            return Err(could_not_start(program.as_path()));
        }
    };
    let owned: OwnedChild = adopt(child);
    if let Some((mut sender, text)) = pending_input {
        tokio::spawn(async move {
            match sender.write_all(text.as_bytes()).await {
                Ok(()) => {}
                // A child that exits without reading all its input closes the read end; Node ignores that refusal too.
                Err(_refused) => {}
            }
        });
    }
    return Ok(SpawnedChild {
        owned,
        standard_output,
        standard_error,
        started_at,
        pid,
        group_pid,
    });
}

/// What:
///  Await the child's exit and both pipes to their ends,
///  then assemble the captured result.
/// Why:
///  Settlement waits for stream close as Node's `close` event does,
///  so a descendant holding a pipe keeps the outcome open.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await once(child, 'close');
/// const [stdout, stderr] = await streams;
/// return { exitCode: child.exitCode ?? -1, ...(child.signalCode ? { signal: child.signalCode } : {}), stdout, stderr, durationMs };
/// ```
async fn collect_process(
    mut owned: OwnedChild,
    mut standard_output: Receiver,
    mut standard_error: Receiver,
    started_at: Instant,
) -> CapturedProcess {
    let waiting = owned.wait();
    let reading_output = read_all_output(&mut standard_output);
    let reading_error = read_all_output(&mut standard_error);
    let (waited, output_bytes, error_bytes) = tokio::join!(waiting, reading_output, reading_error);
    let (exit_code, signal): (i32, Option<String>) = match waited {
        Ok(status) => match outcome_of(status) {
            ChildOutcome::Exited(code) => (code, None),
            ChildOutcome::Signaled(number) => (-1, signal_name(number).map(String::from)),
        },
        Err(error) => {
            tracing::warn!(
                tag = "concurrentProcess",
                message = error.to_string().as_str()
            );
            (-1, None)
        }
    };
    let elapsed_milliseconds: f64 = started_at.elapsed().as_secs_f64() * 1000.0;
    return CapturedProcess {
        exit_code,
        signal,
        stdout: output_bytes,
        stderr: error_bytes,
        duration_ms: elapsed_milliseconds.round(),
    };
}

/// What:
///  Read one pipe until every writer closes.
/// Why:
///  Draining both streams while the child runs prevents a full pipe from blocking it,
///  and a descendant holding a pipe keeps this read open.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const chunks = []; for await (const chunk of stream) chunks.push(chunk); return Buffer.concat(chunks);
/// ```
async fn read_all_output(pipe: &mut Receiver) -> Vec<u8> {
    let mut bytes: Vec<u8> = Vec::new();
    if let Err(error) = pipe.read_to_end(&mut bytes).await {
        tracing::warn!(
            tag = "concurrentProcess",
            message = error.to_string().as_str()
        );
    }
    return bytes;
}
