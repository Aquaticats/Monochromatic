//! What:
//!  A small native driver that holds live step commands for the guest execution signal tests.
//!  It calls the production step executor or holds synthetic child groups,
//!  writes the process numbers it holds and waits for a signal.
//! Why:
//!  Signal dispositions belong to the whole process,
//!  so a test must signal a driver process of its own and never the test process.
//!  This binary lets an integration test send a signal to a process group that
//!  runs the production live-step watch and stops its step groups.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! await runStepCommand({ logDirectory, program, argumentWords, log, timeoutMilliseconds });
//! ```

/// Gives this test binary an empty home before main.
#[cfg(test)]
use monochromatic_empty_home as _;

/// What:
///  `Parser` is clap's derive that turns a struct's fields into long options
///  and parses one argument array into that struct.
/// Why:
///  `ProbeCommand::parse()` reads the probe's `--mode`,
///  `--program`,
///  `--argument` and `--record` options,
///  so a mistyped option answers with clap's own refusal instead of a half-built command.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Command } from 'commander';
/// ```
use clap::Parser;

/// What:
///  `SupervisorProgramRunner` is the production runner that starts a step command and watches its output.
/// Why:
///  `run_one_step` hands it to the production step helper,
///  so the probe runs a real step command rather than a stand-in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { SupervisorProgramRunner } from './mvm-guest-program-runner.ts';
/// ```
use git_policy_cli_container_tests::guest_execution_program_runner::SupervisorProgramRunner;
/// What:
///  `run_step_command` runs one step command under a time bound and returns its outcome.
/// Why:
///  `run_one_step` calls it with the typed request,
///  which is the production path the signal tests observe.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runStepCommand } from './mvm-guest-step-command.ts';
/// ```
use git_policy_cli_container_tests::guest_execution_step_commands::run_step_command;

/// What:
///  `GuestStepCommandRequest` is the typed request every guest driver hands the step command:
///  log directory,
///  program,
///  argument words,
///  log name and timeout.
/// Why:
///  `run_one_step` builds one from the probe's options,
///  so the probe sends the same request shape as a guest driver.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { GuestStepCommandRequest } from './mvm-guest-step-command-the-step-ending.ts';
/// ```
use git_policy_cli_container_tests::guest_script_step_ending::GuestStepCommandRequest;

/// What:
///  `hold_the_live_step` registers one started process group with the live-step watch so a signal stops it,
///  and `keep_the_watch_while_a_step_starts` installs the watched signals' handlers for the length of its value.
/// Why:
///  `watch_kept` and `hold_two_steps` keep the production watch alive and hold the groups they started.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { holdTheLiveStep } from './mvm-guest-live-steps.ts';
/// ```
use git_policy_cli_container_tests::guest_execution_live_steps_process::{
    hold_the_live_step,
    keep_the_watch_while_a_step_starts,
};

/// What:
///  `Command` builds and spawns a child program,
///  and `Stdio` chooses what a child's standard streams point at (here the null device);
///  their sibling `std::process::Child` is the running child a spawn returns.
/// Why:
///  `watch_kept` and `hold_two_steps` start inert `true` or stand-in children with all three streams on `/dev/null`,
///  so no test stream is held open.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawn } from 'node:child_process';
/// ```
use std::process::{
    Command,
    Stdio,
};

/// What:
///  `CommandExt` adds the Unix-only `pre_exec` hook to a command,
///  which runs in the child between fork and exec;
///  its sibling `Command` alone can only set options the parent decides.
/// Why:
///  the probe puts every child in its own process group with `setpgid` in that hook,
///  because the live watch stops each step by its group.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// spawn(program, args, { detached: true });
/// ```
use std::os::unix::process::CommandExt;

/// What:
///  `c_int` is C's signed int width that the C library's `signal` takes as a signal number;
///  its sibling `i32` matches on Linux but is the Rust integer type,
///  not C's.
/// Why:
///  `handler_installed` passes a signal number to `c_signal`,
///  whose declared signature must match C's.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// os.constants.signals[signal];
/// ```
use std::ffi::c_int;

/// What:
///  `write` replaces one file's whole contents in a call;
///  its sibling `std::io::Write::write_all` writes to an already open stream.
/// Why:
///  the probe writes its record (process numbers or the `ended` marker) to the `--record` path
///  so the test can read it before sending its signal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// writeFileSync(recordPath, text);
/// ```
use std::fs::write;
/// What:
///  `Duration` is a length of time in seconds and nanoseconds,
///  not a moment on the clock;
///  its sibling `Instant` marks a moment.
/// Why:
///  the waiting loops sleep for `Duration::from_secs(600)` until the test's signal ends the process.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// setTimeout(() => {}, 600_000);
/// ```
use std::time::Duration;

/// What:
///  `InterruptSignal` is the production list of the signals the live-step watch installs
///  (SIGHUP,
///  SIGINT,
///  SIGTERM),
///  each with `raw()` number and `name()` text.
/// Why:
///  `watch_counts_line` iterates `InterruptSignal::watched()`,
///  so the record names exactly the signals the watch installs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const watchedSignals = ['SIGHUP', 'SIGINT', 'SIGTERM'];
/// ```
use git_policy_cli_container_tests::guest_execution_live_steps::InterruptSignal;

// The C `signal` call, used to read and restore one signal action in this probe process.
//
// In TS you'd write (pseudocode):
// ```ts
// process.listenerCount(signal);
// ```
unsafe extern "C" {
    /// Set one signal action and answer the previous action.
    #[link_name = "signal"]
    fn c_signal(
        signum: c_int,
        handler: usize,
    ) -> usize;
}

/// Whether the watch installed a handler for one signal right now.
///
/// What:
///  sets the action to ignore and restores the action the kernel answered,
///  so this reads the current disposition.
/// Why:
///  the kernel's answer is what a signal arriving while a step starts would run into.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.listenerCount(signal) === 1;
/// ```
fn handler_installed(raw: c_int) -> bool {
    // What: `SIG_DFL` is the kernel's default action and `SIG_IGN` is its ignore action.
    // Why:  the previous action is neither of those when a handler is installed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const SIG_DFL = 0; const SIG_IGN = 1;
    // const previous = os.signalActions[signal];
    // return previous !== SIG_DFL && previous !== SIG_IGN;
    // ```
    let default_action: usize = 0;
    let ignore_action: usize = 1;
    // SAFETY: `c_signal` takes one signal number and one action value; restoring the returned action changes nothing else.
    let previous: usize = unsafe { c_signal(raw, ignore_action) };
    let _restored: usize = unsafe { c_signal(raw, previous) };
    return previous != default_action && previous != ignore_action;
}

/// The three watched signals' handler counts as one text line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// ['SIGHUP', 'SIGINT', 'SIGTERM'].map((signal) => `${signal}=${process.listenerCount(signal)}`).join(',');
/// ```
fn watch_counts_line() -> String {
    // What: `InterruptSignal::watched()` lists the three signals the watch installs.
    // Why:  the record names every watched signal's count in the TypeScript's order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return watchedSignals.map((signal) => signal + '=' + counts[signal]).join(',');
    // ```
    let mut parts: Vec<String> = Vec::new();
    for signal in InterruptSignal::watched() {
        let count: i32 = if handler_installed(signal.raw()) {
            1
        } else {
            0
        };
        parts.push(format!("{}={count}", signal.name()));
    }
    return parts.join(",");
}

/// Keep the watch,
/// start one child,
/// and write the handler counts before and after the start.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// using watching = keepTheWatchWhileAStepStarts();
/// const before = counts();
/// const child = spawn('true', [], { detached: true });
/// const after = counts();
/// using held = holdTheLiveStep({ child, step: 'true' });
/// writeFileSync(record, before + '\n' + after);
/// ```
fn watch_kept(command: &ProbeCommand) {
    // Install the production watch before reading any count.
    // Why: the first count shows the watch the driver keeps while a step starts.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const watching = keepTheWatchWhileAStepStarts();
    // ```
    let watching = keep_the_watch_while_a_step_starts();
    let before: String = watch_counts_line();
    let mut child_command: Command = Command::new("true");
    child_command
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    // SAFETY: `setpgid` and error conversion are async-signal-safe; the child touches no parent memory.
    unsafe {
        child_command.pre_exec(|| {
            rustix::process::setpgid(None, None).map_err(std::io::Error::from)?;
            return Ok(());
        });
    }
    let mut child = match child_command.spawn() {
        Ok(started) => started,
        Err(refused) => {
            eprintln!("guest execution live-step probe: could not start true: {refused}");
            std::process::exit(3);
        }
    };
    let after: String = watch_counts_line();
    let held = hold_the_live_step(child.id(), String::from("true"));
    if let Some(record_path) = command.record.as_ref() {
        let _written = write(record_path.as_str(), format!("{before}\n{after}"));
    }
    let _waited = child.wait();
    drop(held);
    drop(watching);
}

/// The probe's command line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ProbeCommand = { mode: string; logDir?: string; log?: string; program?: string; argument: string[]; timeoutMs?: number; record?: string };
/// ```
#[derive(Parser)]
struct ProbeCommand {
    /// One-step,
    /// two-steps or after-step-ended.
    #[arg(long = "mode")]
    mode: String,
    /// The log folder for the one-step and ended modes.
    #[arg(long = "log-dir")]
    log_dir: Option<String>,
    /// The log file name for the one-step and ended modes.
    #[arg(long = "log")]
    log: Option<String>,
    /// The program word for the one-step,
    /// ended and two-step modes.
    #[arg(long = "program")]
    program: Option<String>,
    /// One argument word;
    /// repeat for each word.
    #[arg(long = "argument")]
    arguments: Vec<String>,
    /// The command bound in milliseconds.
    #[arg(long = "timeout-ms")]
    timeout_ms: Option<i64>,
    /// The file the probe writes its held process numbers or ended marker to.
    #[arg(long = "record")]
    record: Option<String>,
}

/// Run one step command and wait for its answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await runStepCommand({ logDirectory, program, argumentWords, log, timeoutMilliseconds });
/// ```
fn run_one_step(command: &ProbeCommand) {
    // Build the request from the probe's options and call the production helper.
    // Why: The one-step test observes the real log and signal stop path.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await runStepCommand({ logDirectory: logDir, program, argumentWords, log, timeoutMilliseconds });
    // ```
    let log_dir: String = command.log_dir.clone().unwrap_or_default();
    let log: String = command.log.clone().unwrap_or_default();
    let program: String = command.program.clone().unwrap_or_default();
    let timeout_milliseconds: i64 = command.timeout_ms.unwrap_or(0);
    let request: GuestStepCommandRequest = GuestStepCommandRequest {
        log_directory: log_dir,
        program,
        argument_words: command.arguments.clone(),
        log,
        timeout_milliseconds,
    };
    let mut runner: SupervisorProgramRunner = SupervisorProgramRunner::new();
    let _outcome = run_step_command(&mut runner, &request);
}

/// Start one step and record it only after a pause.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const watching = keepTheWatchWhileAStepStarts(); const child = spawn(program); writeRecord(child.pid);
/// await sleep(pause); const held = holdTheLiveStep(child); release(watching); await ended(child);
/// ```
fn record_a_started_step_late(command: &ProbeCommand) {
    // Hold open the moment between a step's start and its record.
    // Why: A signal that arrives there must still stop the step.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const pause = timeoutMs ?? 0;
    // ```
    let pause: Duration =
        Duration::from_millis(u64::try_from(command.timeout_ms.unwrap_or(0)).unwrap_or(0));
    let mut child_command: Command = Command::new(command.program.clone().unwrap_or_default());
    child_command
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    // SAFETY: `setpgid` and error conversion are async-signal-safe; the child touches no parent memory.
    unsafe {
        child_command.pre_exec(|| {
            rustix::process::setpgid(None, None).map_err(std::io::Error::from)?;
            return Ok(());
        });
    }
    let watching = keep_the_watch_while_a_step_starts();
    let mut child = match child_command.spawn() {
        Ok(started) => started,
        Err(refused) => {
            eprintln!("guest execution live-step probe: could not start the step: {refused}");
            std::process::exit(3);
        }
    };
    if let Some(record_path) = command.record.as_ref() {
        let _written = write(record_path.as_str(), child.id().to_string());
    }
    std::thread::sleep(pause);
    let held = hold_the_live_step(child.id(), String::from("late step"));
    drop(watching);
    let _waited = child.wait();
    drop(held);
}

/// Start two inert child groups,
/// hold them and write their process numbers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const first = spawn(program, ['one'], { detached: true });
/// const second = spawn(program, ['two'], { detached: true });
/// holdTheLiveStep({ child: first, step: 'step one' });
/// holdTheLiveStep({ child: second, step: 'step two' });
/// writeFileSync(record, JSON.stringify([first.pid, second.pid]));
/// ```
fn hold_two_steps(command: &ProbeCommand) {
    // Spawn two children in their own groups and keep both holds alive.
    // Why: One signal must stop both groups and name both in insertion order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // spawnTwice(); holdBoth(); writePids(); waitForever();
    // ```
    let program: String = command
        .program
        .clone()
        .unwrap_or_else(|| return String::from("stand-in-sleeper"));
    let spawning = || {
        // Start one inert child in its own group.
        // Why: The group stop reaches the child and any helper it started.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // spawn(program, args, { detached: true, stdio: 'ignore' });
        // ```
        let mut child_command: Command = Command::new(program.as_str());
        child_command
            .arg("one")
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null());
        // SAFETY: `setpgid` and error conversion are async-signal-safe; the child touches no parent memory.
        unsafe {
            child_command.pre_exec(|| {
                rustix::process::setpgid(None, None).map_err(std::io::Error::from)?;
                return Ok(());
            });
        }
        return child_command.spawn();
    };
    let first = match spawning() {
        Ok(child) => child,
        Err(_refused) => return,
    };
    let first_pid: u32 = first.id();
    let first_hold = hold_the_live_step(first_pid, String::from("step one"));
    let second = match spawning() {
        Ok(child) => child,
        Err(_refused) => {
            drop(first_hold);
            return;
        }
    };
    let second_pid: u32 = second.id();
    let second_hold = hold_the_live_step(second_pid, String::from("step two"));
    if let Some(record_path) = command.record.as_ref() {
        let _written = write(record_path.as_str(), format!("[{first_pid},{second_pid}]"));
    }
    loop {
        // Keep both holds and both children alive until a signal ends the process.
        // Why: A hold dropped here would let the signal skip its stopped group.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // setInterval(() => {}, 600000);
        // ```
        let _kept = (&first_hold, &second_hold, &first, &second);
        std::thread::sleep(Duration::from_secs(600));
    }
}

/// Run one quick step,
/// write the ended marker and wait with nothing live.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await runStepCommand(...); writeFileSync(record, 'ended'); setInterval(() => {}, 600000);
/// ```
fn end_then_wait(command: &ProbeCommand) {
    // Run the quick step through production, then hold no step while waiting.
    // Why: The signal after its step ended must end the driver silently.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await runStepCommand({ ... }); writeFileSync(record, 'ended'); waitForever();
    // ```
    run_one_step(command);
    if let Some(record_path) = command.record.as_ref() {
        let _written = write(record_path.as_str(), "ended");
    }
    loop {
        std::thread::sleep(Duration::from_secs(600));
    }
}

/// Dispatch one probe mode.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const step = steps[mode]; if (step === undefined) throw new Error('unknown mode'); await step();
/// ```
fn main() {
    // Parse the long options and dispatch on the mode.
    // Why: Each signal scenario owns one explicit mode.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const command = parse(); dispatch(command.mode, command);
    // ```
    let command: ProbeCommand = ProbeCommand::parse();
    match command.mode.as_str() {
        "one-step" => run_one_step(&command),
        "two-steps" => hold_two_steps(&command),
        "after-step-ended" => end_then_wait(&command),
        "watch-kept" => watch_kept(&command),
        "slow-start" => record_a_started_step_late(&command),
        other => {
            eprintln!("guest execution live-step probe: unknown mode '{other}'");
            std::process::exit(2);
        }
    }
}
