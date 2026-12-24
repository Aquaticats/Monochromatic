//! What:
//!  Running one command in its own capped scope and reporting its outcome and accounting.
//! Why:
//!  The check runner needs the command's exit and streams,
//!  whether its deadline ended it,
//!  what its scope counted while it ran,
//!  and which processes it left for the scope to end.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { runInCappedScope } from './native-capped-scope-command.ts';
//! ```

/// Import the scope cap record.
///
/// What:
///     `ScopeCaps` holds the four bounds written into the scope's start arguments.
/// Why:
///     the runner writes them into every start and the caller chooses them once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ScopeCaps } from './native-capped-scope-command.ts';
/// ```
use crate::bounded_check_command_scope_caps::ScopeCaps;
/// Import the scope stop operation and deadline.
///
/// What:
///     `EndCappedScopeInput`,
///     `end_capped_scope` and `END_CAPPED_SCOPE_DEADLINE_MILLISECONDS` end a scope by name.
/// Why:
///     a timed-out or leaving scope is ended through the manager,
///     never by signalling an outside process.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { endCappedScope } from './native-capped-scope-command.ts';
/// ```
use crate::bounded_check_command_scope_end::{
    END_CAPPED_SCOPE_DEADLINE_MILLISECONDS,
    EndCappedScopeInput,
    end_capped_scope,
};
/// Import the scope name and argument helpers.
///
/// What:
///     `scope_arguments` builds the `systemd-run` words and `SYSTEMCTL_PROGRAM` names the default stop program.
/// Why:
///     the runner starts and ends the scope by the same conventions as the TypeScript.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { scopeArguments, systemctlProgram } from './native-capped-scope-command.ts';
/// ```
use crate::bounded_check_command_scope_names::{
    SYSTEMCTL_PROGRAM,
    ScopeArgumentsInput,
    scope_arguments,
};
/// Import the shared systemd-run program word.
///
/// What:
///     `SYSTEMD_RUN_PROGRAM` is `systemd-run`.
/// Why:
///     the default scope client is the same program the engine names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { systemdRunProgram } from '@monochromatic-dev/mutation-test-cli-cargo-mutants/ts/constants.ts';
/// ```
use crate::gate_scope_unit::SYSTEMD_RUN_PROGRAM;
/// Import the gate refusal type.
///
/// What:
///     `NativeGateError` is the refusal a failed scope stop or leftover wait produces.
/// Why:
///     the command boundary prints these refusals as one sentence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { NativeGateError } from './native-gate-error.ts';
/// ```
use crate::gate_verdict_error::NativeGateError;
/// Import the control-group path helper.
///
/// What:
///     `CheckScopeCgroupPathInput` and `check_scope_cgroup_path` derive the scope's accounting path.
/// Why:
///     the watch and leftover reader read this scope's control group while it runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { checkScopeCgroupPath } from './native-check-scope-accounting.ts';
/// ```
use crate::scope_accounting_cgroup_path::{
    CheckScopeCgroupPathInput,
    check_scope_cgroup_path,
};
/// Import the scope accounting read and reader.
///
/// What:
///     `ScopeAccountingRead` and `read_scope_accounting` take the last whole reading after the command ends.
/// Why:
///     the returned outcome carries the last figures the scope gave.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readScopeAccounting } from './native-check-scope-accounting.ts';
/// ```
use crate::scope_accounting_cgroup_reader::{
    ScopeAccountingRead,
    read_scope_accounting,
};
/// Import the leftover process reader and wait.
///
/// What:
///     `ScopeLeftoverProcess`,
///     `leftover_processes_of` and `wait_for_leftovers_gone` list and wait out the scope's processes.
/// Why:
///     a child left in the scope is named and then ended with the scope.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { leftoverProcessesOf, waitForLeftoversGone } from './native-check-scope-leftover-processes.ts';
/// ```
use crate::scope_accounting_leftover_processes::{
    DEFAULT_LEFTOVER_POLL_MILLISECONDS,
    ScopeLeftoverProcess,
    leftover_processes_of,
    wait_for_leftovers_gone,
};
/// Import the bounded client start and its input.
///
/// What:
///     `StartScopeClientInput` and `start_scope_client` start the scope client without a shell and wait to its deadline.
/// Why:
///     the client's own exit is told apart from streams a leftover child could hold open.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { startScopeClient } from './native-check-scope-program-exit.ts';
/// ```
use crate::scope_accounting_program_exit::{
    StartScopeClientInput,
    start_scope_client,
};
/// Import the accounting watch.
///
/// What:
///     `watch_scope_accounting` reads the scope on an interval and keeps the last whole sample.
/// Why:
///     a scope takes its control group with it when it ends.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { watchScopeAccounting } from './native-check-scope-watch-accounting.ts';
/// ```
use crate::scope_accounting_watch::{
    CHECK_SCOPE_POLL_MILLISECONDS,
    watch_scope_accounting,
};
/// Import environment and path types for the runner input.
///
/// What:
///     `BTreeMap` orders the child environment and `Path` borrows optional directories.
/// Why:
///     the child receives a complete environment and working directory without process-wide changes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// NodeJS.ProcessEnv; string;
/// ```
use std::collections::BTreeMap;
/// Import the borrowed path type.
///
/// What:
///     `Path` is a borrowed filesystem path,
///     here the optional working and output folders;
///     its sibling `PathBuf` owns a path.
/// Why:
///     the scope runner lends the optional directories to the child start without taking ownership.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const cwd: string | undefined;
/// ```
use std::path::Path;
/// Import the watch duration.
///
/// What:
///     `Duration` is the poll interval the watch waits between reads.
/// Why:
///     the watch takes a duration while callers speak in milliseconds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// intervalMilliseconds
/// ```
use std::time::Duration;
/// Import the monotonic clock.
///
/// What:
///     `Instant` measures the wall time the scope held the command.
/// Why:
///     the outcome reports elapsed milliseconds without reading the wall clock.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// performance.now()
/// ```
use std::time::Instant;

/// How one command in its own scope ended and what that scope counted.
///
/// What:
///     `ScopeOutcome` owns the status,
///     both streams,
///     timeout flag,
///     elapsed milliseconds,
///     last accounting reading and leftover processes;
///     its sibling a result type would lose the refusal thrown only when a scope cannot be ended.
/// Why:
///     the result lines read every field to print the status and bound sentences.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ScopeOutcome = { status: number; stdout: string; stderr: string; timedOut: boolean; elapsedMilliseconds: number; accounting: ScopeAccountingRead; leftoverProcesses: readonly ScopeLeftoverProcess[] };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ScopeOutcome {
    /// Status the command exited with,
    /// or minus one when it never ran to an exit.
    pub status: i32,
    /// What it printed on standard output.
    pub stdout: String,
    /// What it printed on standard error.
    pub stderr: String,
    /// Whether its deadline ended it instead of it ending by itself.
    pub timed_out: bool,
    /// How long the scope held the command,
    /// in milliseconds.
    pub elapsed_milliseconds: u64,
    /// The last figures read from the scope while it ran,
    /// or the not-read variant.
    pub accounting: ScopeAccountingRead,
    /// What the check left in its scope once its command ended.
    pub leftover_processes: Vec<ScopeLeftoverProcess>,
}

/// One scope run request.
///
/// What:
///     `ScopeRunInput` borrows every caller choice and carries optional program,
///     environment,
///     root and poll overrides;
///     its sibling a long positional list would let a caller swap values.
/// Why:
///     the check runner and tests construct one named input.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { name, caps, program, args, deadlineMilliseconds, workingDirectory?, environment?, scopeProgram?, stopProgram?, scopeRoot?, pollMilliseconds? }
/// ```
pub struct ScopeRunInput<'a> {
    /// The scope name without its `.scope` suffix.
    pub name: &'a str,
    /// The four caps of the scope.
    pub caps: &'a ScopeCaps,
    /// The command to run inside the scope.
    pub program: &'a str,
    /// Its complete argument array after its program.
    pub args: &'a [String],
    /// How long the command may run before its scope is ended.
    pub deadline_milliseconds: u64,
    /// Where it runs,
    /// or this process's directory when absent.
    pub working_directory: Option<&'a Path>,
    /// Its complete environment,
    /// or this process's when absent.
    pub environment: Option<&'a BTreeMap<String, String>>,
    /// The `systemd-run` program,
    /// or the default when absent.
    pub scope_program: Option<&'a str>,
    /// The `systemctl` program,
    /// or the default when absent.
    pub stop_program: Option<&'a str>,
    /// The cgroup hierarchy root,
    /// or this host's root when absent.
    pub scope_root: Option<&'a Path>,
    /// Milliseconds between accounting reads,
    /// or the default when absent.
    pub poll_milliseconds: Option<u64>,
}

/// Copy this process's environment into an ordered map.
///
/// What:
///     reads every variable pair and owns it as text.
/// Why:
///     the scope client receives a complete environment without process-wide mutation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { ...process.env }
/// ```
fn inherited_environment() -> BTreeMap<String, String> {
    // What: `BTreeMap::new()` starts the ordered environment record.
    // Why:  the map owns each variable past the call.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const environment = {};
    // ```
    let mut environment: BTreeMap<String, String> = BTreeMap::new();
    // What: `for` copies every process variable pair into the map.
    // Why:  an omitted environment defaults to this process's.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const [name, value] of Object.entries(process.env)) environment[name] = value;
    // ```
    for (name, value) in std::env::vars_os() {
        // What: `.insert` stores one owned text pair.
        // Why:  lossy conversion avoids a panic on non-Unicode environment text.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // environment[name] = value;
        // ```
        environment.insert(
            name.to_string_lossy().into_owned(),
            value.to_string_lossy().into_owned(),
        );
    }
    // What: `return environment` hands the owned map to the runner.
    // Why:  the child environment outlives the map construction.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return environment;
    // ```
    return environment;
}

/// Wrap one input/output failure as a gate refusal.
///
/// What:
///     formats the error with the step that failed.
/// Why:
///     a cgroup read or directory listing that fails is reported rather than ignored.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// throw new Error(String(error));
/// ```
fn refusal_from_io(
    step: &str,
    error: std::io::Error,
) -> NativeGateError {
    // What: `NativeGateError::new(format!(...))` keeps the step and error text.
    // Why:  a person sees which cgroup operation failed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // throw new NativeGateError(`${step}: ${error.message}`);
    // ```
    return NativeGateError::new(format!("{step}: {error}"));
}

/// Run one command in its own capped scope and report how it ended.
///
/// What:
///     starts the accounting watch and the scope client,
///     reads leftovers,
///     ends the scope when its deadline passed or a process was left,
///     waits for the scope to empty,
///     then keeps the last whole accounting reading.
/// Why:
///     a check's verdict stays its own status while a bound or leftover process is reported beside it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export async function runInCappedScope(input): Promise<ScopeOutcome>
/// ```
pub fn run_in_capped_scope(input: ScopeRunInput<'_>) -> Result<ScopeOutcome, NativeGateError> {
    // What: `cgroup_path` is the scope's control-group directory.
    // Why:  the watch, leftover reader and final read all consult the same path.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const cgroupPath = checkScopeCgroupPath({ name, root: scopeRoot });
    // ```
    let cgroup_path = check_scope_cgroup_path(CheckScopeCgroupPathInput {
        name: input.name,
        root: input.scope_root,
        user_id: None,
    });
    // What: `poll` is the caller's interval or the default fifty milliseconds.
    // Why:  the watch must read often enough to catch a short-lived scope.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const pollMilliseconds = input.pollMilliseconds ?? checkScopePollMilliseconds;
    // ```
    let poll: u64 = input
        .poll_milliseconds
        .unwrap_or(CHECK_SCOPE_POLL_MILLISECONDS);
    // What: `watch` starts the background reader immediately.
    // Why:  reading begins before the scope can appear and keep its last whole sample.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await using watch = watchScopeAccounting({ cgroupPath, intervalMilliseconds: pollMilliseconds });
    // ```
    let watch = watch_scope_accounting(cgroup_path.as_path(), Duration::from_millis(poll));
    // What: `started_at` marks the moment the scope was asked for.
    // Why:  the outcome reports how long the scope held the command.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const startedAt = performance.now();
    // ```
    let started_at: Instant = Instant::now();
    // What: `scope_words` builds the exact `systemd-run` argument array.
    // Why:  caps, unit name and command reach the manager whole.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const args = scopeArguments({ name, caps, program, args });
    // ```
    let scope_words: Vec<String> = scope_arguments(ScopeArgumentsInput {
        name: input.name,
        caps: input.caps,
        program: input.program,
        args: input.args,
    });
    // What: `scope_program` is the chosen scope client or `systemd-run`.
    // Why:  tests replace the program that would start a real unit.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const scopeProgram = input.scopeProgram ?? systemdRunProgram;
    // ```
    let scope_program: &str = input.scope_program.unwrap_or(SYSTEMD_RUN_PROGRAM);
    // What: `owned_environment` holds the environment when the caller gave none.
    // Why:  the client start needs a borrowed map that outlives the start call.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const environment = input.environment ?? process.env;
    // ```
    let owned_environment: BTreeMap<String, String> = match input.environment {
        Some(given) => given.clone(),
        None => inherited_environment(),
    };
    // What: `return run_in_capped_scope_with_environment(...)` runs the shared body with the owned map.
    // Why:  the borrowed input can name the same environment for start and stop.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return await runInCappedScopeWithEnvironment(...);
    // ```
    return run_in_capped_scope_with_environment(
        input,
        cgroup_path.as_path(),
        &watch,
        started_at,
        scope_words.as_slice(),
        scope_program,
        &owned_environment,
    );
}

/// Run the scope body with one owned environment map.
///
/// What:
///     starts the client,
///     handles leftovers and deadline stops,
///     reads the output,
///     stops the watch and takes the last whole accounting reading.
/// Why:
///     separating the environment lifetime keeps the public function readable.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function runScoped(input, cgroupPath, watch, startedAt, scopeWords, scopeProgram, environment): Promise<ScopeOutcome>
/// ```
fn run_in_capped_scope_with_environment(
    input: ScopeRunInput<'_>,
    cgroup_path: &Path,
    watch: &crate::scope_accounting_watch::ScopeAccountingWatch,
    started_at: Instant,
    scope_words: &[String],
    scope_program: &str,
    environment: &BTreeMap<String, String>,
) -> Result<ScopeOutcome, NativeGateError> {
    // What: `exited` is the started client's exit record.
    // Why:  its status and timeout flag decide whether the scope must be ended.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const exited = await startScopeClient({ program: scopeProgram, args: scopeWords, deadlineMilliseconds, environment, workingDirectory });
    // ```
    let exited = start_scope_client(StartScopeClientInput {
        program: scope_program,
        args: scope_words,
        deadline: Duration::from_millis(input.deadline_milliseconds),
        environment: Some(environment),
        working_directory: input.working_directory,
    });
    // What: `elapsed_milliseconds` is the measured span as a whole number.
    // Why:  the outcome reports it beside the status.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const elapsedMilliseconds = performance.now() - startedAt;
    // ```
    let elapsed_milliseconds: u64 =
        u64::try_from(started_at.elapsed().as_millis()).unwrap_or(u64::MAX);
    // What: `leftovers` lists the processes the scope still holds.
    // Why:  the result names them and the runner ends the scope when any remain.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const leftoverProcesses = await leftoverProcessesOf({ cgroupPath });
    // ```
    let leftovers: Vec<ScopeLeftoverProcess> = match leftover_processes_of(cgroup_path) {
        Ok(found) => found,
        Err(error) => {
            return Err(refusal_from_io(
                "the scope's processes could not be listed",
                error,
            ));
        }
    };
    // What: `if` runs the stop sequence when the deadline passed or a process remains.
    // Why:  killing only the client leaves descendants running under systemd.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (exited.timedOut || leftovers.length > 0) { ... }
    // ```
    if exited.timed_out || !leftovers.is_empty() {
        // What: `stop_program` is the chosen `systemctl` or the default.
        // Why:  tests replace the manager program with a recording stand-in.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const stopProgram = input.stopProgram ?? systemctlProgram;
        // ```
        let stop_program: &str = input.stop_program.unwrap_or(SYSTEMCTL_PROGRAM);
        // What: `stop` ends the scope by its name.
        // Why:  nothing outside the scope is signalled.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const stop = await endCappedScope({ name, program: stopProgram, environment });
        // ```
        let stop = end_capped_scope(EndCappedScopeInput {
            name: input.name,
            program: Some(stop_program),
            environment: Some(environment),
        });
        // What: `if !stop.ended` builds the refusal naming why the scope could not be ended.
        // Why:  a scope that may still hold processes is a hard refusal, not a failed check.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (!stop.ended) throw new NativeGateError(...);
        // ```
        if !stop.ended {
            // What: `detail` substitutes the no-output sentence as the TypeScript does.
            // Why:  the refusal says the manager printed nothing rather than ending at a colon.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const detail = stop.detail === '' ? 'the manager printed nothing' : stop.detail;
            // ```
            let detail: String = if stop.detail.is_empty() {
                String::from("the manager printed nothing")
            } else {
                stop.detail
            };
            // What: `if exited.timed_out` selects the deadline sentence.
            // Why:  a person knows whether the deadline or a leftover process led to the stop.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // throw new NativeGateError(exited.timedOut ? `the check ${name} ran past its deadline and its scope could not be ended...` : `the check ${name} left a process...`);
            // ```
            if exited.timed_out {
                // What: `return Err(NativeGateError::new(...))` reports the deadline stop failure.
                // Why:  what the check started may still run.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // throw new NativeGateError(`the check ${name} ran past its deadline and its scope could not be ended, so what it started may still run: ${detail}`);
                // ```
                return Err(NativeGateError::new(format!(
                    "the check {} ran past its deadline and its scope could not be ended, so what it started may still run: {detail}",
                    input.name
                )));
            }
            // What: `return Err(NativeGateError::new(...))` reports the leftover stop failure.
            // Why:  what the check left may still run.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // throw new NativeGateError(`the check ${name} left a process in its scope and that scope could not be ended, so what it started may still run: ${detail}`);
            // ```
            return Err(NativeGateError::new(format!(
                "the check {} left a process in its scope and that scope could not be ended, so what it started may still run: {detail}",
                input.name
            )));
        }
        // What: `still_there` waits bounded for the scope to empty.
        // Why:  the manager's kill and the kernel's removal are not one instant.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const stillThere = await waitForLeftoversGone({ cgroupPath, deadlineMilliseconds: scopeStopDeadlineMilliseconds });
        // ```
        let still_there: Vec<ScopeLeftoverProcess> = match wait_for_leftovers_gone(
            cgroup_path,
            END_CAPPED_SCOPE_DEADLINE_MILLISECONDS,
            DEFAULT_LEFTOVER_POLL_MILLISECONDS,
        ) {
            Ok(found) => found,
            Err(error) => {
                return Err(refusal_from_io(
                    "the emptied scope could not be read",
                    error,
                ));
            }
        };
        // What: `if !still_there.is_empty()` refuses with the processes still present.
        // Why:  the runner may not report a scope it knows still holds processes.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (stillThere.length > 0) throw new NativeGateError(...);
        // ```
        if !still_there.is_empty() {
            // What: `programs` joins every remaining process's label with commas.
            // Why:  the refusal names what the scope still held.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const programs = stillThere.map((process) => process.program).join(', ');
            // ```
            let mut programs: Vec<String> = Vec::new();
            // What: `for` copies each remaining process's program label.
            // Why:  the join preserves duplicates as the TypeScript does.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // for (const process of stillThere) names.push(process.program);
            // ```
            for process in &still_there {
                // What: `.push` adds one owned program label.
                // Why:  the joined text outlives the process list borrow.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // programs.push(process.program);
                // ```
                programs.push(process.program.clone());
            }
            // What: `ending` chooses the singular or plural word.
            // Why:  the sentence reads correctly for one process.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const ending = stillThere.length === 1 ? '' : 'es';
            // ```
            let ending: &str = if still_there.len() == 1 { "" } else { "es" };
            // What: `return Err(NativeGateError::new(...))` refuses the still-present processes.
            // Why:  a scope that did not empty is a runner failure.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // throw new NativeGateError(`the check ${name} had ended and its scope was ended, but ${stillThere.length} process${ending} of the scope were still there ${scopeStopDeadlineMilliseconds} ms later: ${programs.join(', ')}`);
            // ```
            return Err(NativeGateError::new(format!(
                "the check {} had ended and its scope was ended, but {} process{ending} of the scope were still there {END_CAPPED_SCOPE_DEADLINE_MILLISECONDS} ms later: {}",
                input.name,
                still_there.len(),
                programs.join(", ")
            )));
        }
    }
    // What: `output` reads both captured streams once the client exited.
    // Why:  descendants that held pipes were ended before this snapshot.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const output = await exited.output();
    // ```
    let output = exited.output();
    // What: `watch.stop()` joins the reading thread and reports any read error.
    // Why:  the last whole sample is kept before the final look.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await watch.stop();
    // ```
    match watch.stop() {
        Ok(()) => {}
        Err(error) => {
            return Err(refusal_from_io(
                "the scope's accounting watch stopped with an error",
                error,
            ));
        }
    }
    // What: `last_read` is the last whole sample taken during the run.
    // Why:  the final look may find the group gone or partial.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const lastRead = watch.lastRead();
    // ```
    let last_read: ScopeAccountingRead = watch.last_read();
    // What: `last_look` is one final accounting read replacing `last_read` only when whole.
    // Why:  a scope still present just after its command ends keeps its final figures.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const lastLook = await readScopeAccounting({ cgroupPath, replaces: lastRead });
    // ```
    let last_look: ScopeAccountingRead = match read_scope_accounting(cgroup_path, &last_read) {
        Ok(found) => found,
        Err(error) => {
            return Err(refusal_from_io(
                "the scope's final accounting could not be read",
                error,
            ));
        }
    };
    // What: `accounting` keeps the final look unless it was not read.
    // Why:  a vanished or partial group leaves the last whole sample.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const accounting = lastLook === SCOPE_NOT_READ ? lastRead : lastLook;
    // ```
    let accounting: ScopeAccountingRead = match last_look {
        ScopeAccountingRead::NotRead => last_read,
        ScopeAccountingRead::Sample(sample) => ScopeAccountingRead::Sample(sample),
    };
    // What: `return Ok(ScopeOutcome { ... })` assembles the complete outcome.
    // Why:  the caller reads status,
    // streams,
    // timeout,
    // duration,
    // accounting and leftovers from one record.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { status: exited.status, stdout: output.stdout, stderr: output.stderr, timedOut: exited.timedOut, elapsedMilliseconds, accounting, leftoverProcesses: leftovers };
    // ```
    return Ok(ScopeOutcome {
        status: exited.status,
        stdout: output.stdout,
        stderr: output.stderr,
        timed_out: exited.timed_out,
        elapsed_milliseconds,
        accounting,
        leftover_processes: leftovers,
    });
}
