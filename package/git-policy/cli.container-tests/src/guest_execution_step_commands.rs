//! What:
//!  The step and host command helpers a guest driver calls,
//!  over the injectable program runner.
//! Why:
//!  The TypeScript module `mvm-guest-step-command.ts` runs a command under its bound,
//!  keeps a failed call's output,
//!  reads a log and answers host queries;
//!  separating those decisions from the runner keeps both testable.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! await runStepCommand(request);
//! await runRequiredStepCommand(request);
//! ```

/// Import the runner seam and its host answer record.
/// Why:
/// Every command helper here delegates the actual process call to it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawn } from 'node:child_process';
/// ```
use crate::guest_execution_program_runner::{
    GuestHostCommandOutcome,
    ProgramRunner,
};

/// Import the existing request records and failure helpers.
/// Why:
/// The typed models and refusal text are shared with the pure guest helpers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { GuestStepCommandRequest } from './mvm-guest-step-command-the-step-ending.ts';
/// ```
use git_policy_rented_try::guest_script_step_ending::{
    GuestHostCommandAnswer,
    GuestHostCommandRequest,
    GuestQuietCommandRequest,
    GuestStepCommandRequest,
    run_required_step_command as run_required_with,
};

/// Import the guest driver refusal type.
/// Why:
/// A failed read or wait is reported with the guest driver class name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// throw new GuestDriverError(message);
/// ```
use git_policy_rented_try::guest_script_refusal::GuestScriptRefusal;

/// Run one step command and answer the status it exited with.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await runStepCommand(request);
/// ```
pub fn run_step_command<Runner: ProgramRunner>(
    runner: &mut Runner,
    request: &GuestStepCommandRequest,
) -> Result<i32, GuestScriptRefusal> {
    // Hand the request to the injected runner.
    // Why: The runner owns the log, bound and signal handling.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return await runStepCommand(request);
    // ```
    return runner.run_step(request);
}

/// Run one step command that must succeed,
/// keeping its failed output beside its log.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await runRequiredStepCommand(request);
/// ```
pub fn run_required_step_command<Runner: ProgramRunner>(
    runner: &mut Runner,
    request: &GuestStepCommandRequest,
) -> Result<(), GuestScriptRefusal> {
    // Reuse the shared required-step refusal over the injected runner.
    // Why: Its kept log and quoted tail are the captured model.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const status = await runStepCommand(request);
    // if (status !== 0) throw new GuestDriverError(failedStepRefusal(...));
    // ```
    return run_required_with(
        request.log_directory.as_str(),
        request.program.as_str(),
        request.argument_words.as_slice(),
        request.log.as_str(),
        request.timeout_milliseconds,
        |nested: &GuestStepCommandRequest| return runner.run_step(nested),
    );
}

/// Run one step whose output a run does not read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await runQuietStepCommand(request);
/// ```
pub fn run_quiet_step_command<Runner: ProgramRunner>(
    runner: &mut Runner,
    request: &GuestQuietCommandRequest,
) -> Result<i32, GuestScriptRefusal> {
    // Hand the quiet request to the injected runner.
    // Why: Its output is discarded and only its status answers the caller.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return await runQuietStepCommand(request);
    // ```
    return runner.run_quiet(request);
}

/// Run one step whose output belongs on the caller's terminal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await runVisibleStepCommand(request);
/// ```
pub fn run_visible_step_command<Runner: ProgramRunner>(
    runner: &mut Runner,
    request: &GuestQuietCommandRequest,
) -> Result<i32, GuestScriptRefusal> {
    // Hand the visible request to the injected runner.
    // Why: A recipe step prints progress while it works.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return await runVisibleStepCommand(request);
    // ```
    return runner.run_visible(request);
}

/// Read one log back,
/// by its own path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// return await readFile(path, 'utf8');
/// ```
pub fn read_log(path: &str) -> Result<String, GuestScriptRefusal> {
    // Read the whole log as UTF-8 text.
    // Why: A guest script's answer is the log its command wrote.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return await readFile(path, 'utf8');
    // ```
    match std::fs::read_to_string(path) {
        Ok(text) => return Ok(text),
        Err(error) => return Err(GuestScriptRefusal::plain(error.to_string())),
    }
}

/// Ask one host command for its status only.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// return (await runGateCommand(request)).status;
/// ```
pub fn status_of<Runner: ProgramRunner>(
    runner: &mut Runner,
    request: &GuestHostCommandRequest,
) -> Result<i32, GuestScriptRefusal> {
    // Run the query and copy only its status.
    // Why: A question whose failure is a valid answer needs no refusal.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return outcome.status;
    // ```
    let outcome: GuestHostCommandOutcome = runner.run_host(request)?;
    return Ok(outcome.status);
}

/// Run one host command and answer both streams,
/// its status and its timeout flag.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// return await runGateCommand(request);
/// ```
pub fn answer_of_host_command<Runner: ProgramRunner>(
    runner: &mut Runner,
    request: &GuestHostCommandRequest,
) -> Result<GuestHostCommandOutcome, GuestScriptRefusal> {
    // Return the full host outcome.
    // Why: A caller tells a failed provider read from an empty listing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return await runGateCommand({ program, args, deadlineMilliseconds });
    // ```
    return runner.run_host(request);
}

/// Run one host command and answer its standard output only.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// return (await answerOfHostCommand(request)).stdout;
/// ```
pub fn capture_host_command<Runner: ProgramRunner>(
    runner: &mut Runner,
    request: &GuestHostCommandRequest,
) -> Result<String, GuestScriptRefusal> {
    // Run the full query and keep its standard output.
    // Why: The older answer-only shape reads a failed command as empty stdout.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return (await answerOfHostCommand(request)).stdout;
    // ```
    let outcome: GuestHostCommandOutcome = runner.run_host(request)?;
    return Ok(outcome.stdout);
}

/// The older host answer record for a request run over the runner.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const answer = await runGateCommand(request);
/// return { status: answer.status, stdout: answer.stdout };
/// ```
pub fn host_answer_of<Runner: ProgramRunner>(
    runner: &mut Runner,
    request: &GuestHostCommandRequest,
) -> Result<GuestHostCommandAnswer, GuestScriptRefusal> {
    // Run the query and project it onto the smaller existing answer model.
    // Why: Existing detached log helpers take the smaller record.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { status: answer.status, stdout: answer.stdout };
    // ```
    let outcome: GuestHostCommandOutcome = runner.run_host(request)?;
    return Ok(outcome.as_host_answer());
}
