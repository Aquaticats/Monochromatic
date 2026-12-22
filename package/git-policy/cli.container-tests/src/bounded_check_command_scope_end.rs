//! What:
//!  Ending one check scope and everything in it by the name it was started with.
//! Why:
//!  A scope started with `--scope` runs the check under systemd,
//!  so killing the client leaves the check running;
//!  the manager ends it by its unit name.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { endCappedScope } from './native-capped-scope-command.ts';
//! ```

/// Import the shared bounded command runner.
///
/// What:
///     `run_commit_command` starts one program through the shared supervisor and reports its outcome.
/// Why:
///     the stop command is bounded and captured without a shell.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runGateCommand } from './native-gate-run.ts';
/// ```
use crate::check_results_commit_line::run_commit_command;
/// Import the command outcome record.
///
/// What:
///     `ScopeCommandOutcome` holds status,
///     both streams,
///     timeout flag and start problem.
/// Why:
///     the stop reads the status and the printed streams.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type GateCommandOutcome = { status: number; stdout: string; stderr: string; timedOut: boolean; problem?: string };
/// ```
use crate::scope_accounting_command_outcome::ScopeCommandOutcome;
/// Import the systemctl program word.
///
/// What:
///     `SYSTEMCTL_PROGRAM` is `systemctl`.
/// Why:
///     the default stop program is the one the TypeScript names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { systemctlProgram } from './native-capped-scope-command.ts';
/// ```
use crate::bounded_check_command_scope_names::SYSTEMCTL_PROGRAM;
/// Import ECMAScript trimming for the manager's printed answer.
///
/// What:
///     `trim_javascript_whitespace` trims with the same whitespace set as JavaScript.
/// Why:
///     the TypeScript builds `detail` with `.trim()`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// `${outcome.stderr}\n${outcome.stdout}`.trim()
/// ```
use crate::rented_options_javascript_text::trim_javascript_whitespace;
/// Import the ordered environment map.
///
/// What:
///     `BTreeMap<String, String>` is the complete child environment.
/// Why:
///     the stop command receives the caller's environment without touching process state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// NodeJS.ProcessEnv
/// ```
use std::collections::BTreeMap;
/// Import the process environment reader.
///
/// What:
///     `process_environment` copies this process's environment into an ordered map.
/// Why:
///     an omitted environment defaults to this process's,
///     as the TypeScript does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.env
/// ```
use crate::gate_scope_paths::process_environment;

/// Milliseconds one scope stop is given.
///
/// What:
///     `END_CAPPED_SCOPE_DEADLINE_MILLISECONDS` is sixty thousand.
/// Why:
///     the bound stops a busy manager holding the runner forever.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const scopeStopDeadlineMilliseconds = 60_000;
/// ```
pub const END_CAPPED_SCOPE_DEADLINE_MILLISECONDS: u64 = 60_000;

/// The exit status `systemctl` uses for a unit it does not know.
///
/// What:
///     `UNIT_NOT_LOADED_STATUS` is five.
/// Why:
///     a scope the manager no longer knows is already over and not a failure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const unitNotLoadedStatus = 5;
/// ```
const UNIT_NOT_LOADED_STATUS: i32 = 5;

/// What one attempt to end a scope found.
///
/// What:
///     `ScopeStop` records whether the scope is gone and what the manager answered;
///     its sibling a bare boolean would lose the refusal detail.
/// Why:
///     a stop that did nothing carries the manager's words into the runner's refusal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ScopeStop = { ended: boolean; detail: string };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ScopeStop {
    /// Whether nothing of the scope is left.
    pub ended: bool,
    /// What the manager answered,
    /// which a failed stop carries into the refusal.
    pub detail: String,
}

/// One scope stop request.
///
/// What:
///     `EndCappedScopeInput` borrows the scope name and optional program and environment;
///     its sibling a positional list would let a caller swap name and program.
/// Why:
///     the runner and fixture tests build one named input.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { name: string; program?: string; environment?: NodeJS.ProcessEnv }
/// ```
pub struct EndCappedScopeInput<'a> {
    /// The scope's name without its `.scope` suffix.
    pub name: &'a str,
    /// The `systemctl` to run,
    /// or the default when absent.
    pub program: Option<&'a str>,
    /// Its complete environment,
    /// or this process's when absent.
    pub environment: Option<&'a BTreeMap<String, String>>,
}

/// The runner seam one scope stop calls.
///
/// What:
///     a function taking program,
///     arguments,
///     deadline and environment and answering the command outcome.
/// Why:
///     production runs the shared supervisor while tests replay a timeout or refusal without waiting.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// (program, args, deadlineMilliseconds, environment) => Promise<GateCommandOutcome>
/// ```
pub type ScopeStopRunner<'a> = &'a mut dyn FnMut(
    &str,
    &[String],
    u64,
    &BTreeMap<String, String>,
) -> ScopeCommandOutcome;

/// Build the systemctl argument array that ends one scope.
///
/// What:
///     returns `--user`,
///     `kill`,
///     `--signal=SIGKILL`,
///     `--kill-whom=all` and `<name>.scope`.
/// Why:
///     the manager ends every process in the scope and nothing outside it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// ['--user', 'kill', '--signal=SIGKILL', '--kill-whom=all', `${name}.scope`]
/// ```
pub fn scope_stop_arguments(name: &str) -> Vec<String> {
    // What: `vec!` builds the exact captured argument order.
    // Why:  systemctl reads the options before the unit name.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return ['--user', 'kill', '--signal=SIGKILL', '--kill-whom=all', `${name}.scope`];
    // ```
    return vec![
        String::from("--user"),
        String::from("kill"),
        String::from("--signal=SIGKILL"),
        String::from("--kill-whom=all"),
        format!("{name}.scope"),
    ];
}

/// Ends one scope and everything in it by the name it was started with.
///
/// What:
///     runs the stop command under its deadline,
///     treats exit zero or five as ended,
///     and keeps the manager's trimmed output or the timeout sentence as detail.
/// Why:
///     a scope the manager no longer knows is already over and not a failure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export async function endCappedScope({ name, program = systemctlProgram, environment = process.env }): Promise<ScopeStop>
/// ```
pub fn end_capped_scope(input: EndCappedScopeInput<'_>) -> ScopeStop {
    // What: `inherited` holds this process's environment when the caller gave none.
    // Why:  the standard runner needs a borrowed map for the child environment.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const environment = options.environment ?? process.env;
    // ```
    let inherited: BTreeMap<String, String> = match input.environment {
        Some(given) => given.clone(),
        None => process_environment(),
    };
    // What: `runner` runs the shared bounded command with no working directory.
    // Why:  production stop reads only the manager's answer.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const ended = await runGateCommand({ program, args, deadlineMilliseconds, environment });
    // ```
    let mut runner = |program: &str,
                      arguments: &[String],
                      deadline_milliseconds: u64,
                      environment: &BTreeMap<String, String>|
     -> ScopeCommandOutcome {
        // What: `return run_commit_command(...)` starts the bounded stop and returns its outcome.
        // Why:  the shared supervisor owns the wait, kill and captured streams.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return await runGateCommand({ program, args: arguments, deadlineMilliseconds: deadline_milliseconds, environment });
        // ```
        return run_commit_command(
            program,
            arguments,
            deadline_milliseconds,
            environment,
            None,
        );
    };
    // What: `return end_capped_scope_with(...)` delegates to the seam with the fixed deadline.
    // Why:  tests exercise the timeout branch without waiting sixty seconds.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return await endCappedScopeWith({ ...input, deadlineMilliseconds: scopeStopDeadlineMilliseconds, runner });
    // ```
    return end_capped_scope_with(
        input,
        &inherited,
        END_CAPPED_SCOPE_DEADLINE_MILLISECONDS,
        &mut runner,
    );
}

/// End one scope with a supplied deadline and runner seam.
///
/// What:
///     runs the stop arguments through the supplied runner,
///     trims stderr then stdout,
///     and returns the ended flag and detail.
/// Why:
///     the same logic serves production and the fast timeout-branch control.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function endScopeWith(input, environment, deadlineMilliseconds, runner): Promise<ScopeStop>
/// ```
pub fn end_capped_scope_with(
    input: EndCappedScopeInput<'_>,
    environment: &BTreeMap<String, String>,
    deadline_milliseconds: u64,
    runner: ScopeStopRunner<'_>,
) -> ScopeStop {
    // What: `program` is the chosen stop program or the default word.
    // Why:  the timeout sentence names the program the caller chose.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const program = input.program ?? systemctlProgram;
    // ```
    let program: &str = input.program.unwrap_or(SYSTEMCTL_PROGRAM);
    // What: `arguments` holds the five systemctl stop words.
    // Why:  every stop of one scope asks for the same signal and unit form.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const args = ['--user', 'kill', '--signal=SIGKILL', '--kill-whom=all', `${name}.scope`];
    // ```
    let arguments: Vec<String> = scope_stop_arguments(input.name);
    // What: `ended` is what the runner answered.
    // Why:  its status, streams and timeout flag decide the ScopeStop fields.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const ended = await runner(program, args, deadlineMilliseconds, environment);
    // ```
    let ended: ScopeCommandOutcome =
        runner(program, arguments.as_slice(), deadline_milliseconds, environment);
    // What: `combined` joins stderr then stdout with the newline the TypeScript adds.
    // Why:  the manager's message can appear on either stream.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const combined = `${ended.stderr}\n${ended.stdout}`;
    // ```
    let combined: String = format!("{}\n{}", ended.stderr, ended.stdout);
    // What: `printed` trims the combined text with JavaScript rules.
    // Why:  detail never carries surrounding blank lines.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const printed = combined.trim();
    // ```
    let printed: String =
        trim_javascript_whitespace(combined.as_str()).to_string();
    // What: `detail` is the timeout sentence or the trimmed manager output.
    // Why:  a stop that timed out says which program missed the bound.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const detail = ended.timedOut ? `${program} --user kill did not answer within ${deadlineMilliseconds} ms` : printed;
    // ```
    let detail: String = if ended.timed_out {
        format!(
            "{program} --user kill did not answer within {deadline_milliseconds} ms"
        )
    } else {
        printed
    };
    // What: `return ScopeStop { ... }` answers whether the scope is gone and what was printed.
    // Why:  the runner decides from these two fields whether to throw.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { ended: ended.status === 0 || ended.status === unitNotLoadedStatus, detail };
    // ```
    return ScopeStop {
        ended: ended.status == 0
            || ended.status == UNIT_NOT_LOADED_STATUS,
        detail,
    };
}

/// Sidecar tests for the scope stop protocol.
#[cfg(test)]
#[path = "bounded_check_command_scope_end_tests.rs"]
mod tests;
