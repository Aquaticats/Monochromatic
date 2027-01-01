//! What:
//!  A typed bridge from the shared injectable `ProgramRunner` to the shared
//!  `RemoteMachineProgramRunner` that the machine-listing question uses.
//! Why:
//!  The shutdown-unmount driver asks the shared machine-listing module whether its guest name stands,
//!  while every step of the driver runs through one `ProgramRunner`.
//!  This adapter lets the listing module keep owning the three listing answers
//!  and their refusal text without copying that logic.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const answer = await answerOfHostCommand({ command: 'mvm', args: [...backend.mvmArgumentWords, 'list'], timeoutMilliseconds: HOST_COMMAND_TIMEOUT_MS });
//! const listing = answer.status !== 0 ? { kind: 'unreadable', command, said } : holdsGuestName(answer.stdout, chosen.name) ? { kind: 'listed' } : { kind: 'not-listed' };
//! ```

/// Import the shared injectable program runner and its host outcome record.
/// What:
///     `ProgramRunner` runs one host query and captures both streams,
///     and `GuestHostCommandOutcome` stores its status,
///     output,
///     timeout flag and start problem.
/// Why:
///     The bridge asks the same runner every driver step uses and copies its
///     host answer into the listing module's outcome record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ProgramRunner } from './mvm-guest-step-command.ts';
/// ```
use git_policy_cli_container_tests::guest_execution_program_runner::{
    GuestHostCommandOutcome,
    ProgramRunner,
};

/// Import the shared host command request record.
/// What:
///     `GuestHostCommandRequest` carries the program,
///     its complete argument array and its bound.
/// Why:
///     The listing module names the program and argument words,
///     and the bridge wraps them as the request the runner accepts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// {
///   program: 'mvm',
///   args: [...backend.mvmArgumentWords, 'list'],
///   timeoutMilliseconds: HOST_COMMAND_TIMEOUT_MS,
/// }
/// ```
use git_policy_cli_container_tests::guest_script_step_ending::GuestHostCommandRequest;

/// Import the shared command outcome record.
/// What:
///     `CommandOutcome` holds the status,
///     both streams,
///     the timeout flag and any start problem of one command,
///     the type the machine-listing module reads.
/// Why:
///     The bridge's `run_command` answers one of these so the listing module judges the host query's answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// interface CommandOutcome { status: number; stdout: string; stderr: string; timedOut: boolean; startProblem?: string }
/// ```
use git_policy_cli_container_tests::release_smoke_running_a_command::CommandOutcome;
/// Import the shared remote-machine runner trait and its outcome record.
/// What:
///     `RemoteMachineProgramRunner` is the injected command boundary the listing module accepts,
///     and `CommandOutcome` is the status,
///     streams,
///     timeout flag and start problem it answers with.
/// Why:
///     Implementing that trait over `ProgramRunner` lets the shared listing
///     module run unchanged through the driver's one runner.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// interface RemoteMachineProgramRunner { runCommand(program, args, timeoutMilliseconds): CommandOutcome }
/// ```
use git_policy_cli_container_tests::remote_machine_program_runner::RemoteMachineProgramRunner;

/// Import the guest refusal type carried by a runner failure.
/// What:
///     `GuestScriptRefusal` is the failure channel of `ProgramRunner::run_host`,
///     holding a plain sentence when a query could not be run.
/// Why:
///     The bridge reports that sentence as the outcome's start problem rather
///     than panicking or hiding it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// throw refusal;
/// ```
use git_policy_cli_container_tests::guest_script_refusal::GuestScriptRefusal;

/// What:
///  One borrowed `ProgramRunner` presented as a `RemoteMachineProgramRunner`.
/// Why:
///  The shared listing module asks one host command and judges its status and output,
///  while the driver owns its runner and its environment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class ProgramRunnerRemoteMachine { constructor(private runner: ProgramRunner) {} runCommand(program, args, timeout) { ... } }
/// ```
pub struct ProgramRunnerRemoteMachine<'runner, Runner: ProgramRunner> {
    /// What:
    ///  The borrowed runner every host query is sent through.
    /// Why:
    ///  The driver keeps ownership of the runner and its state between commands.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readonly runner: ProgramRunner;
    /// ```
    pub runner: &'runner mut Runner,
}

/// What:
///     `impl<Runner: ProgramRunner> RemoteMachineProgramRunner for ProgramRunnerRemoteMachine<'_, Runner>` gives the bridge
///     its one method:
///     `run_command` asks the borrowed runner one host query and copies the outcome into the listing
///     module's `CommandOutcome`.
/// Why:
///     The shared machine-listing module can then run unchanged over the driver's one runner,
///     and a failed start or timeout stays an answer rather than an unhandled refusal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class ProgramRunnerRemoteMachine { runCommand(program, args, timeout) { ... } }
/// ```
impl<Runner: ProgramRunner> RemoteMachineProgramRunner for ProgramRunnerRemoteMachine<'_, Runner> {
    /// What:
    ///  Run one host query through the borrowed runner and answer the listing module's outcome record.
    /// Why:
    ///  A failed start or a timed-out query must stay an answer with a status
    ///  and problem rather than an unhandled refusal,
    ///  because a listing that could not be read is one of the three answers.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// async runCommand(program, args, timeoutMilliseconds) {
    ///   try { const answer = await runGateCommand({ program, args, deadlineMilliseconds: timeoutMilliseconds }); return answer; }
    ///   catch (caught) { return { status: -1, stdout: '', stderr: '', timedOut: false, problem: String(caught) }; }
    /// }
    /// ```
    fn run_command(
        &mut self,
        program: &str,
        args: &[String],
        timeout_milliseconds: i64,
    ) -> CommandOutcome {
        // Build the host query request from the listing module's arguments.
        let request: GuestHostCommandRequest = GuestHostCommandRequest {
            program: program.to_owned(),
            args: args.to_vec(),
            timeout_milliseconds,
        };
        return match self.runner.run_host(&request) {
            // Copy every answer field into the listing module's outcome record.
            Ok(outcome) => {
                let answer: GuestHostCommandOutcome = outcome;
                CommandOutcome {
                    status: answer.status,
                    stdout: answer.stdout,
                    stderr: answer.stderr,
                    timed_out: answer.timed_out,
                    problem: answer.problem,
                }
            }
            // Present a runner refusal as a command that never ran.
            Err(refusal) => {
                let failure: GuestScriptRefusal = refusal;
                CommandOutcome {
                    status: -1,
                    stdout: String::new(),
                    stderr: String::new(),
                    timed_out: false,
                    problem: Some(failure.message().to_owned()),
                }
            }
        };
    }
}
