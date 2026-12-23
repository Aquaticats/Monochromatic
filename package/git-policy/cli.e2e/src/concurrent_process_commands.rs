//! What:
//!  Runs a command to settlement,
//!  requires success and collects exact output bytes.
//! Why:
//!  Scenario setup and observation use these three helpers above the process-group runner.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! import { runBytes, runChecked, runProcess } from './process-fixture.ts';
//! ```

/// Import the command record and the captured command error type.
/// What:
///     `CommandSpec` describes the child and `FixtureCommandError` formats rejected exits.
/// Why:
///     The helpers keep the captured error messages byte for byte.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { CommandSpec } from './process-fixture.ts';
/// import { FixtureCommandError } from './process-fixture.ts';
/// ```
use crate::concurrent_process_command::{
    CommandSpec,
    FixtureCommandError,
};

/// Import the shared outcome record returned by a completed command.
/// What:
///     `ProcessOutcome` carries the exit code,
///     signal,
///     text streams and rounded duration.
/// Why:
///     `runProcess` and `RunningProcess::outcome` return one shared type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ProcessOutcome } from './process-fixture.ts';
/// ```
use crate::concurrent_report_ledger_model::ProcessOutcome;

/// Import the starting handle and the direct raw capture helper.
/// What:
///     `start_process` returns a running group and `run_to_settlement` captures exact bytes.
/// Why:
///     `runProcess` and `runChecked` use the group handle while `runBytes` keeps binary output.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// startProcess(spec).outcome;
/// spawn(spec.command, spec.args, ...);
/// ```
use crate::concurrent_process_settlement::CapturedProcess;
/// What:
///  `RunningProcess` is one started process group the caller can still observe,
///  `start_process` starts one under the shared supervisor,
///  and `run_to_settlement` runs one to its end and captures its exact bytes.
///  Its sibling `CapturedProcess` above is the settled result a run answers.
/// Why:
///  `run_bytes` below starts a process with `start_process` and keeps its `RunningProcess` handle,
///  while the plain runs finish through `run_to_settlement`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type RunningProcess, runToSettlement, startProcess } from './concurrent-process-start.ts';
/// ```
use crate::concurrent_process_start::{
    RunningProcess,
    run_to_settlement,
    start_process,
};

/// Import JavaScript-compatible number spelling for exit codes.
/// What:
///     `js_number_text` prints a number as TypeScript's `String(number)` does.
/// Why:
///     Captured failure text spells `-1` and ordinary exit codes exactly like the TypeScript error.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// String(outcome.exitCode)
/// ```
use git_policy_cli::reviewing_landed_commits_against_standards::text_rules_of_the_review_log::js_number_text;

/// What:
///  Run a command to settlement and return its captured outcome.
/// Why:
///  Observation records and setup checks need the exit code,
///  signal and streams of one finished child.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export async function runProcess(spec: CommandSpec): Promise<ProcessOutcome> {
///   return await startProcess(spec).outcome;
/// }
/// ```
pub async fn run_process(spec: CommandSpec) -> Result<ProcessOutcome, String> {
    let running: RunningProcess = start_process(spec)?;
    return Ok(running.outcome().await);
}

/// What:
///  Run a setup command that must exit zero and return its standard output text.
/// Why:
///  Repository setup and service checks stop at the first failing command with its streams.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export async function runChecked(spec: CommandSpec): Promise<string> {
///   const outcome = await runProcess(spec);
///   if (outcome.exitCode !== 0)
///     throw new FixtureCommandError(`${spec.command} ${spec.args.join(' ')} exited ${outcome.exitCode}\n${outcome.stderr}${outcome.stdout}`);
///   return outcome.stdout;
/// }
/// ```
pub async fn run_checked(spec: CommandSpec) -> Result<String, String> {
    let program_text: String = spec.command.display().to_string();
    let arguments_text: String = spec.args.join(" ");
    let outcome: ProcessOutcome = run_process(spec).await?;
    if outcome.exit_code != 0.0 {
        let exit_text: String = js_number_text(outcome.exit_code);
        return Err(FixtureCommandError::new(format!(
            "{program_text} {arguments_text} exited {exit_text}\n{}{}",
            outcome.stderr, outcome.stdout
        ))
        .to_string());
    }
    return Ok(outcome.stdout);
}

/// What:
///  Run a command that must exit zero and return its exact standard output bytes.
/// Why:
///  Blob and fixture content reads must preserve bytes that are not valid UTF-8.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export async function runBytes(spec: CommandSpec): Promise<Buffer> {
///   const child = spawn(spec.command, spec.args, { cwd: spec.cwd, env: spec.env, stdio: ['ignore', 'pipe', 'pipe'] });
///   ...
///   if (child.exitCode !== 0)
///     throw new FixtureCommandError(`${spec.command} ${spec.args.join(' ')} exited ${String(child.exitCode)}\n${stderr}`);
///   return stdout;
/// }
/// ```
pub async fn run_bytes(spec: CommandSpec) -> Result<Vec<u8>, String> {
    let CommandSpec {
        command,
        args,
        cwd,
        env,
        input: _ignored_input,
    } = spec;
    let program_text: String = command.display().to_string();
    let arguments_text: String = args.join(" ");
    let request: CommandSpec = CommandSpec {
        command,
        args,
        cwd,
        env,
        // TypeScript's `runBytes` attaches the null device to standard input and ignores any input text.
        input: None,
    };
    let captured: CapturedProcess = run_to_settlement(request, false).await?;
    if captured.exit_code != 0 || captured.signal.is_some() {
        let exit_text: String = match captured.signal {
            Some(_signal) => String::from("null"),
            None => js_number_text(f64::from(captured.exit_code)),
        };
        let stderr_text: String = String::from_utf8_lossy(captured.stderr.as_slice()).into_owned();
        return Err(FixtureCommandError::new(format!(
            "{program_text} {arguments_text} exited {exit_text}\n{stderr_text}"
        ))
        .to_string());
    }
    return Ok(captured.stdout.clone());
}
