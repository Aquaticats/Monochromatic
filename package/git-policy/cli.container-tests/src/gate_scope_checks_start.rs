//! The package checks started beside one gate.
//!
//! What:
//!  Holds the scope caps and their refusals,
//!  the checks unit arguments,
//!  and the start that writes the start record before queuing the unit.
//! Why:
//!  Main tip starts the three package checks beside the gate and the verdict reads their answers.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { checksUnitArguments, startChecksBesideGate, defaultChecksUnitCaps } from './native-gate-checks-start.ts';
//! ```

/// Import the cap problem helpers.
///
/// What:
///     `text_cap_problem` and `whole_cap_problem` return the captured refusal sentences.
/// Why:
///     scope caps share the gate caps' text and number grammar.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { textCapProblem, wholeCapProblem, maximumUnitIoWeight } from './native-gate-caps.ts';
/// ```
use crate::gate_scope_caps::{
    MAXIMUM_UNIT_IO_WEIGHT,
    text_cap_problem,
    whole_cap_problem,
};
/// Import the command outcome type carried by a launcher answer.
///
/// What:
///     `GateCommandOutcome` holds the queued start's status and output streams.
/// Why:
///     the checks start prints non-blank lines from that outcome.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type GateCommandOutcome = { status: number; stdout: string; stderr: string; timedOut: boolean };
/// ```
use crate::gate_scope_run::GateCommandOutcome;
/// Import the injected unit-launch operation.
///
/// What:
///     `SharedUnitLauncher` and `UnitLauncher` queue a transient unit through the shared runner or a stand-in.
/// Why:
///     starting the checks unit depends on the operation rather than a direct process call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runGateCommandOrThrow } from './native-gate-run.ts';
/// ```
use crate::gate_scope_unit_launcher::{
    SharedUnitLauncher,
    UnitLauncher,
};
/// Import the existing answer naming and record writers.
///
/// What:
///     `answers_directory_of`,
///     `checks_log_path_of`,
///     `checks_unit_name_of` and `named_checks` name every answer path and check label.
/// Why:
///     the Rust checks start shares the verdict reader's exact paths and labels.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { answersDirectoryOf, checksLogPathOf, checksUnitNameOf, namedChecks } from './native-check-answers.ts';
/// ```
use crate::gate_verdict_check_answer_names::{
    answers_directory_of,
    checks_log_path_of,
    checks_unit_name_of,
    named_checks,
};
/// Import the start-record writer and the shared recorded check tasks.
///
/// What:
///     `write_answers_started` writes `started.json`,
///     and `RECORDED_CHECK_TASKS` names the package's checks.
/// Why:
///     the start record is written before the unit is queued.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { recordedCheckTasks, writeAnswersStarted } from './native-check-answers.ts';
/// ```
use crate::gate_verdict_check_answer_write::write_answers_started;
/// Import the recorded check tasks constant.
///
/// What:
///     `RECORDED_CHECK_TASKS` holds the three package task names.
/// Why:
///     the same list is written into every start record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const recordedCheckTasks = [...]
/// ```
use crate::gate_verdict_constants::RECORDED_CHECK_TASKS;
/// Import the gate refusal type.
///
/// What:
///     `NativeGateError` is the gate commands' person-actionable refusal.
/// Why:
///     bad scope caps and failed starts are reported through it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { NativeGateError } from './native-gate-error.ts';
/// ```
use crate::gate_verdict_error::NativeGateError;
/// Import the lexical path resolver.
///
/// What:
///     `resolve_path` normalizes an absolute path against the current directory.
/// Why:
///     systemd receives resolved worktree,
///     log and answer folder paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// resolve(path)
/// ```
use crate::release_smoke_paths::resolve_path;
/// Import the JavaScript number text renderer.
///
/// What:
///     `javascript_number_to_string` prints scope numbers as JavaScript `String(value)`.
/// Why:
///     systemd properties carry the captured decimal spelling.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// String(value);
/// ```
use git_policy_rented_try::rented_options_javascript_text::javascript_number_to_string;
/// Import the trim of both ends as JavaScript does it.
use monochromatic_javascript_text::trim_javascript as trim_javascript_whitespace;
/// Import path types for the log folder.
///
/// What:
///     `Path` is Rust's borrowed filesystem path.
/// Why:
///     the checks log folder is created before the unit starts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { dirname, resolve } from 'node:path';
/// ```
use std::path::Path;

/// The task whose run is a gate's checks.
///
/// What:
///     `CHECKS_TASK` is `//package/git-policy/cli:native.ts-checks`.
/// Why:
///     the checks unit runs this task through Pants.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const checksTask = '//package/git-policy/cli:native.ts-checks';
/// ```
pub const CHECKS_TASK: &str = "//package/git-policy/cli:native.ts-checks";

/// Milliseconds a start of the checks may take before it is stopped.
///
/// What:
///     `CHECKS_START_DEADLINE_MILLISECONDS` is 120000.
/// Why:
///     this is the same start bound the gate unit uses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const checksStartDeadlineMilliseconds = 120_000;
/// ```
pub const CHECKS_START_DEADLINE_MILLISECONDS: u64 = 120_000;

/// The caps of one check scope or checks unit.
///
/// What:
///     `ScopeCaps` owns the two text caps and two number caps;
///     its siblings `GateCaps` carry container bounds a check does not use.
/// Why:
///     a check starts no container and is bounded only by its own unit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ScopeCaps = { unitCpuQuota: string; unitMemoryMax: string; unitTasksMax: number; unitIoWeight: number };
/// ```
#[derive(Debug, Clone, PartialEq)]
pub struct ScopeCaps {
    /// `CPUQuota` of the scope or unit.
    pub unit_cpu_quota: String,
    /// `MemoryMax` of the scope or unit.
    pub unit_memory_max: String,
    /// `TasksMax` of the scope or unit.
    pub unit_tasks_max: f64,
    /// `IOWeight` of the scope or unit.
    pub unit_io_weight: f64,
}

/// The caps the checks unit carries when nothing names others.
///
/// What:
///     returns `200%`,
///     `1G`,
///     `256` and `1`.
/// Why:
///     these bound the clients and never the checks,
///     whose work runs in scopes of its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const defaultChecksUnitCaps: ScopeCaps = { unitCpuQuota: '200%', unitMemoryMax: '1G', unitTasksMax: 256, unitIoWeight: 1 };
/// ```
pub fn default_checks_unit_caps() -> ScopeCaps {
    return ScopeCaps {
        unit_cpu_quota: String::from("200%"),
        unit_memory_max: String::from("1G"),
        unit_tasks_max: 256.0,
        unit_io_weight: 1.0,
    };
}

/// Why one scope's caps cannot be used,
/// one line each.
///
/// What:
///     checks the two text caps and two number caps in captured order.
/// Why:
///     a bad cap is refused before the unit is written or started.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function scopeCapsProblems({ caps }): readonly string[]
/// ```
pub fn scope_caps_problems(caps: &ScopeCaps) -> Vec<String> {
    let mut problems: Vec<String> = Vec::new();
    problems.extend(text_cap_problem(
        caps.unit_cpu_quota.as_str(),
        "--unit-cpu-quota",
    ));
    problems.extend(text_cap_problem(
        caps.unit_memory_max.as_str(),
        "--unit-memory-max",
    ));
    problems.extend(whole_cap_problem(caps.unit_tasks_max, "--unit-tasks-max"));
    if caps.unit_io_weight > MAXIMUM_UNIT_IO_WEIGHT {
        problems.push(format!(
            "--unit-io-weight {} is above {}, the highest disk weight a per-command control group may carry (rule RXI).",
            javascript_number_to_string(caps.unit_io_weight),
            javascript_number_to_string(MAXIMUM_UNIT_IO_WEIGHT)
        ));
    } else {
        problems.extend(whole_cap_problem(caps.unit_io_weight, "--unit-io-weight"));
    }
    return problems;
}

/// Refuse scope caps systemd could not read,
/// before anything starts.
///
/// What:
///     returns the caps unchanged or one refusal naming every problem.
/// Why:
///     a scope start must not fail on a property after the work was prepared.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function checkedScopeCaps({ caps }): ScopeCaps
/// ```
pub fn checked_scope_caps(caps: ScopeCaps) -> Result<ScopeCaps, NativeGateError> {
    let problems: Vec<String> = scope_caps_problems(&caps);
    if !problems.is_empty() {
        return Err(NativeGateError::new(format!(
            "the check scope's caps cannot be used: {}",
            problems.join("\n")
        )));
    }
    return Ok(caps);
}

/// The arguments after `systemd-run` that start one gate's checks.
///
/// What:
///     sets the unit name,
///     caps,
///     worktree and log,
///     and passes the Pants task with its worktree and answer folder.
/// Why:
///     the unit is queued the same way as the gate's own and answers are recorded beside its log.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function checksUnitArguments({ unit, worktree, log, answersDirectory, caps }): readonly string[]
/// ```
pub fn checks_unit_arguments(
    unit: &str,
    worktree: &str,
    log: &str,
    answers_directory: &str,
    caps: &ScopeCaps,
) -> Vec<String> {
    let tasks: String = javascript_number_to_string(caps.unit_tasks_max);
    let io_weight: String = javascript_number_to_string(caps.unit_io_weight);
    return vec![
        String::from("--user"),
        format!("--unit={unit}"),
        String::from("--collect"),
        String::from("--expand-environment=no"),
        format!("--working-directory={worktree}"),
        // What: `--setenv=PATH` tells `systemd-run` to copy its own search path.
        // Why:  the user manager's does not hold `pants`,
        //  so every check beside the first real gate failed to start.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // '--setenv=PATH',
        // ```
        String::from("--setenv=PATH"),
        format!("--property=CPUQuota={}", caps.unit_cpu_quota),
        format!("--property=MemoryMax={}", caps.unit_memory_max),
        format!("--property=TasksMax={tasks}"),
        format!("--property=IOWeight={io_weight}"),
        format!("--property=StandardOutput=truncate:{log}"),
        String::from("--property=StandardError=inherit"),
        String::from("--"),
        String::from("pants"),
        String::from("--no-pantsd"),
        String::from("run"),
        String::from(CHECKS_TASK),
        String::from("--"),
        String::from("--worktree"),
        worktree.to_string(),
        String::from("--results-directory"),
        answers_directory.to_string(),
    ];
}

/// What starting one gate's checks answers with.
///
/// What:
///     `StartedChecks` owns the unit,
///     log path and answer folder;
///     its sibling a tuple would lose which path is which.
/// Why:
///     main tip prints the answer line and returns the unit for diagnostics.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type StartedChecks = { unit: string; log: string; answersDirectory: string };
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StartedChecks {
    /// The unit the checks run as,
    /// without `.service`.
    pub unit: String,
    /// Absolute path of the checks log.
    pub log: String,
    /// The folder the checks leave their answers in.
    pub answers_directory: String,
}

/// Start one gate's checks beside it.
///
/// What:
///     checks the caps,
///     derives the unit and paths,
///     writes the start record,
///     creates the log folder,
///     starts the unit bounded,
///     and prints non-blank output lines then the answer line.
/// Why:
///     an answer folder is tied to its gate before a unit can be queued.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export async function startChecksBesideGate({ gateUnit, gateLog, commit, worktreePath, caps, print }): Promise<StartedChecks>
/// ```
pub fn start_checks_beside_gate(
    gate_unit: &str,
    gate_log: &str,
    commit: &str,
    worktree_path: &str,
    caps: &ScopeCaps,
    print: &mut dyn FnMut(&str),
) -> Result<StartedChecks, NativeGateError> {
    let mut shared: SharedUnitLauncher = SharedUnitLauncher;
    return start_checks_beside_gate_with_launcher(
        gate_unit,
        gate_log,
        commit,
        worktree_path,
        caps,
        print,
        &mut shared,
    );
}

/// Start one gate's checks beside it over an injected unit launcher.
///
/// What:
///     checks caps,
///     derives names,
///     writes the start record,
///     creates the log folder and asks `launcher` to queue the checks unit.
/// Why:
///     tests supply a native stand-in and production supplies the shared launcher.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await startChecksBesideGate({ gateUnit, gateLog, commit, worktreePath, caps, print });
/// ```
pub fn start_checks_beside_gate_with_launcher(
    gate_unit: &str,
    gate_log: &str,
    commit: &str,
    worktree_path: &str,
    caps: &ScopeCaps,
    print: &mut dyn FnMut(&str),
    launcher: &mut dyn UnitLauncher,
) -> Result<StartedChecks, NativeGateError> {
    let checked: ScopeCaps = checked_scope_caps(caps.clone())?;
    let unit: String = checks_unit_name_of(gate_unit);
    let log: String = checks_log_path_of(gate_log);
    let answers_directory: String = answers_directory_of(gate_log);
    let resolved_worktree: String = resolved_text(worktree_path)?;
    let mut tasks: Vec<String> = Vec::new();
    for task in RECORDED_CHECK_TASKS {
        tasks.push(task.to_string());
    }
    let checks = named_checks(tasks.as_slice())?;
    write_answers_started(
        answers_directory.as_str(),
        gate_unit,
        unit.as_str(),
        commit,
        resolved_worktree.as_str(),
        checks.as_slice(),
    )?;
    let resolved_log: String = resolved_text(log.as_str())?;
    if let Some(parent) = Path::new(resolved_log.as_str()).parent() {
        let parent_text: String = parent.to_string_lossy().into_owned();
        if let Err(error) = std::fs::create_dir_all(parent_text.as_str()) {
            return Err(NativeGateError::new(format!(
                "the checks log folder {parent_text} could not be made: {error}"
            )));
        }
    }
    let resolved_answers: String = resolved_text(answers_directory.as_str())?;
    let arguments: Vec<String> = checks_unit_arguments(
        unit.as_str(),
        resolved_worktree.as_str(),
        resolved_log.as_str(),
        resolved_answers.as_str(),
        &checked,
    );
    let started: GateCommandOutcome =
        launcher.launch(arguments.as_slice(), CHECKS_START_DEADLINE_MILLISECONDS)?;
    for line in started.stdout.split('\n') {
        if !trim_javascript_whitespace(line).is_empty() {
            print(line);
        }
    }
    for line in started.stderr.split('\n') {
        if !trim_javascript_whitespace(line).is_empty() {
            print(line);
        }
    }
    print(format!("{unit}.service={log}").as_str());
    return Ok(StartedChecks {
        unit,
        log,
        answers_directory,
    });
}

/// Resolve one path to owned text or a gate refusal.
///
/// What:
///     calls `resolve_path` and converts failure into `NativeGateError`.
/// Why:
///     the checks start needs resolved paths for systemd.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// resolve(path)
/// ```
fn resolved_text(text: &str) -> Result<String, NativeGateError> {
    match resolve_path(Path::new(text)) {
        Ok(path) => {
            return Ok(path.to_string_lossy().into_owned());
        }
        Err(error) => {
            return Err(NativeGateError::new(format!(
                "the path {text} could not be resolved: {error}"
            )));
        }
    }
}
