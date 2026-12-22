//! What:
//!  A small native driver that holds live step commands for the guest
//!  execution signal tests.
//!  It calls the production step executor or holds synthetic child groups,
//!  writes the process numbers it holds and waits for a signal.
//! Why:
//!  Signal dispositions belong to the whole process, so a test must signal a
//!  driver process of its own and never the test process.
//!  This binary lets an integration test send a signal to a process group that
//!  runs the production live-step watch and stops its step groups.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! await runStepCommand({ logDirectory, program, argumentWords, log, timeoutMilliseconds });
//! ```

// Import the clap parser for the probe's long options.
// Why: Complete argument arrays and clear refusals keep the probe total.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Command } from 'commander';
// ```
use clap::Parser;

// Import the production runner and step command helper.
// Why: The one-step mode runs the real production command path.
//
// In TS you'd write (pseudocode):
// ```ts
// import { runStepCommand } from './mvm-guest-step-command.ts';
// ```
use git_policy_cli_container_tests::guest_execution_program_runner::SupervisorProgramRunner;
use git_policy_cli_container_tests::guest_execution_step_commands::run_step_command;

// Import the existing step request model.
// Why: The probe builds the same typed request as every guest driver.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { GuestStepCommandRequest } from './mvm-guest-step-command-the-step-ending.ts';
// ```
use git_policy_cli_container_tests::guest_script_step_ending::GuestStepCommandRequest;

// Import the production live-step hold.
// Why: The two-step mode records two started groups for the signal watch.
//
// In TS you'd write (pseudocode):
// ```ts
// import { holdTheLiveStep } from './mvm-guest-live-steps.ts';
// ```
use git_policy_cli_container_tests::guest_execution_live_steps_process::hold_the_live_step;

// Import process spawning, standard streams and child setup.
// Why: The two-step mode starts two inert child programs in their own groups.
//
// In TS you'd write (pseudocode):
// ```ts
// import { spawn } from 'node:child_process';
// ```
use std::process::{
    Command,
    Stdio,
};

// Import `CommandExt` for the child-only process group.
// Why: The live watch stops each child by its process group.
//
// In TS you'd write (pseudocode):
// ```ts
// spawn(program, args, { detached: true });
// ```
use std::os::unix::process::CommandExt;

// Import filesystem writing for the record and the clock type for the wait.
// Why: The test waits for the probe's record before it sends its signal.
//
// In TS you'd write (pseudocode):
// ```ts
// writeFileSync(recordPath, JSON.stringify(pids));
// ```
use std::fs::write;
use std::time::Duration;

/// The probe's command line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ProbeCommand = { mode: string; logDir?: string; log?: string; program?: string; argument: string[]; timeoutMs?: number; record?: string };
/// ```
#[derive(Parser)]
struct ProbeCommand {
    /// One-step, two-steps or after-step-ended.
    #[arg(long = "mode")]
    mode: String,
    /// The log folder for the one-step and ended modes.
    #[arg(long = "log-dir")]
    log_dir: Option<String>,
    /// The log file name for the one-step and ended modes.
    #[arg(long = "log")]
    log: Option<String>,
    /// The program word for the one-step, ended and two-step modes.
    #[arg(long = "program")]
    program: Option<String>,
    /// One argument word; repeat for each word.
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

/// Start two inert child groups, hold them and write their process numbers.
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
                rustix::process::setpgid(None, None)
                    .map_err(std::io::Error::from)?;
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
        let _written = write(
            record_path.as_str(),
            format!("[{first_pid},{second_pid}]"),
        );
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

/// Run one quick step, write the ended marker and wait with nothing live.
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
        other => {
            eprintln!("guest execution live-step probe: unknown mode '{other}'");
            std::process::exit(2);
        }
    }
}
