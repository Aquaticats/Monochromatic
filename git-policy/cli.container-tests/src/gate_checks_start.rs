//! What:
//!  Starting the Rust checks beside a gate as their own capped systemd unit.
//! Why:
//!  The launcher writes the start record before asking the manager for a unit,
//!  so an answer never lies in a folder no record ties to a gate,
//!  and an invalid cap set or refused start is reported before anything else is printed.
//!  Captured from `package/git-policy/cli/bin/native-gate-checks-start.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { checksTask, checksUnitArguments, defaultChecksUnitCaps, startChecksBesideGate } from './native-gate-checks-start.ts';
//! ```

/// Import `fmt` so a start failure renders as its sentence.
use std::fmt;
/// Import path types for the lexical path resolution the start helpers use.
use std::path::{
    Path,
    PathBuf,
};

/// Import the systemd-run program word from the shared mutation constants.
use monochromatic_mutation_test_cli_cargo_mutants::container_options_constants::SYSTEMD_RUN_PROGRAM;

/// Import the caps type and its validation.
use crate::gate_checks_caps::{
    ScopeCaps,
    checked_scope_caps,
    default_checks_unit_caps,
};
/// Import the command layer and its or-throw helper.
use crate::gate_checks_command::{
    GateCommandLayer,
    GateCommandRequest,
    run_gate_command_or_throw_with,
};
/// Import the unexpected failure record reused by the start error.
use crate::gate_checks_main::UnexpectedFailure;
/// Import the answer naming and record writer helpers already ported for gate verdicts.
use crate::gate_verdict_check_answer_names::{
    answers_directory_of,
    checks_log_path_of,
    checks_unit_name_of,
    named_checks,
};
/// Import the writer that records the started run before the unit starts.
use crate::gate_verdict_check_answer_write::write_answers_started;
/// Import the default check tasks recorded in every start record.
use crate::gate_verdict_constants::RECORDED_CHECK_TASKS;
/// Import the gate command refusal type.
use crate::gate_verdict_error::NativeGateError;
/// Import the shared lexical path resolver matching Node's `path.resolve`.
use crate::release_smoke_paths::resolve_path;
/// Import JavaScript trimming for deciding whether a printed line is blank.
use monochromatic_javascript_text::trim_javascript as javascript_trimmed;

/// The task whose run is a gate's checks.
///
/// What:
///  `&str` borrows the Pants target word;
///  `String` would allocate one constant each start.
/// Why:
///  the unit command line names the same task the checks runner uses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const checksTask = '//package/git-policy/cli:native.ts-checks';
/// ```
pub const CHECKS_TASK: &str = "//package/git-policy/cli:native.ts-checks";

/// Milliseconds a start of the checks may take before it is stopped.
///
/// What:
///  `u64` holds the two-minute start bound;
///  `u32` would still fit but the command request uses `u64` deadlines.
/// Why:
///  a `systemd-run` that never answers ends as a refusal instead of holding a launcher.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const checksStartDeadlineMilliseconds = 120_000;
/// ```
pub const CHECKS_START_DEADLINE_MILLISECONDS: u64 = 120_000;

/// What starting one gate's checks answers with.
///
/// What:
///  `StartedChecks` owns the unit name,
///  log path and answers folder;
///  its sibling a tuple would hide which path is which.
/// Why:
///  a coordinator reads the unit and both paths beside a gate log.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type StartedChecks = { unit: string; log: string; answersDirectory: string };
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StartedChecks {
    /// The unit the checks run as,
    /// without its `.service` suffix.
    pub unit: String,
    /// Path of the checks' log file.
    pub log: String,
    /// Path of the folder the checks leave their answers in.
    pub answers_directory: String,
}

/// What starting one gate's checks needs.
///
/// What:
///  `StartChecksInput` borrows the gate unit,
///  gate log path,
///  commit,
///  worktree path and optional caps;
///  its sibling owned strings would make every caller copy them.
/// Why:
///  one record states every input with the caps optional.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type StartChecksInput = {
///   gateUnit: string; gateLog: string; commit: string; worktreePath: string; caps?: ScopeCaps;
/// };
/// ```
#[derive(Debug)]
pub struct StartChecksInput<'a> {
    /// The gate unit's name,
    /// without its `.service` suffix.
    pub gate_unit: &'a str,
    /// The gate's own log path.
    pub gate_log: &'a str,
    /// The commit the gate worktree was moved to.
    pub commit: &'a str,
    /// The worktree the gate runs in.
    pub worktree_path: &'a str,
    /// The caps of the checks' unit,
    /// or the recorded defaults when absent.
    pub caps: Option<&'a ScopeCaps>,
}

/// What one checks start may fail with.
///
/// What:
///  `StartChecksError` keeps a gate refusal apart from an operating-system failure;
///  its sibling one `NativeGateError` would turn a raw I/O defect into a refusal.
/// Why:
///  only refusals are printed as gate command sentences.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // throws NativeGateError for refusals and raw Error for filesystem defects.
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StartChecksError {
    /// A person-actionable gate refusal.
    Refusal(
        /// The refusal with its recorded class name and sentence.
        NativeGateError,
    ),
    /// A filesystem or path defect that is not a gate refusal.
    Unexpected(
        /// The defect's message text and where it came from.
        UnexpectedFailure,
    ),
}

/// Read the refusal sentence or unexpected message.
impl StartChecksError {
    /// Answer the error class name for fixtures and logs.
    pub fn name(&self) -> &str {
        return match self {
            Self::Refusal(_) => "NativeGateError",
            Self::Unexpected(failure) => failure.name.as_str(),
        };
    }

    /// Answer the message text.
    pub fn message(&self) -> String {
        return match self {
            Self::Refusal(error) => String::from(error.message()),
            Self::Unexpected(failure) => failure.message.clone(),
        };
    }
}

/// Render the start error as its sentence.
impl fmt::Display for StartChecksError {
    /// Write the error's sentence into the formatter.
    fn fmt(
        &self,
        formatter: &mut fmt::Formatter<'_>,
    ) -> fmt::Result {
        return match self {
            Self::Refusal(error) => write!(formatter, "{}", error.message()),
            Self::Unexpected(failure) => write!(formatter, "{}", failure.message),
        };
    }
}

/// Mark the start error as a standard error value.
impl std::error::Error for StartChecksError {}

/// Convert a gate refusal into the start error.
impl From<NativeGateError> for StartChecksError {
    /// Wrap a refusal without changing its sentence.
    fn from(error: NativeGateError) -> Self {
        return Self::Refusal(error);
    }
}

/// Build the unexpected start error for one operating-system message.
fn unexpected_error(message: String) -> StartChecksError {
    return StartChecksError::Unexpected(UnexpectedFailure {
        name: String::from("Error"),
        message,
    });
}

/// The arguments after the `systemd-run` program name for one gate's checks.
///
/// What:
///  renders the complete array in the captured order,
///  with `--expand-environment=no` and a truncating standard-output log.
/// Why:
///  the manager must not expand dollar text in the worktree,
///  answer folder or body,
///  and a reused unit name must not append to an older log.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function checksUnitArguments({ unit, worktree, log, answersDirectory, caps }): readonly string[]
/// ```
pub fn checks_unit_arguments(input: &StartChecksArgumentsInput<'_>) -> Vec<String> {
    return vec![
        String::from("--user"),
        format!("--unit={}", input.unit),
        String::from("--collect"),
        String::from("--expand-environment=no"),
        format!("--working-directory={}", input.worktree),
        // What: `--setenv=PATH` tells `systemd-run` to copy its own search path.
        // Why:  the user manager's does not hold `pants`,
        //  so every check beside the first real gate failed to start.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // '--setenv=PATH',
        // ```
        String::from("--setenv=PATH"),
        format!("--property=CPUQuota={}", input.caps.unit_cpu_quota),
        format!("--property=MemoryMax={}", input.caps.unit_memory_max),
        format!("--property=TasksMax={}", input.caps.unit_tasks_max),
        format!("--property=IOWeight={}", input.caps.unit_io_weight),
        format!("--property=StandardOutput=truncate:{}", input.log),
        String::from("--property=StandardError=inherit"),
        String::from("--"),
        String::from("pants"),
        String::from("--no-pantsd"),
        String::from("run"),
        String::from(CHECKS_TASK),
        String::from("--"),
        String::from("--worktree"),
        input.worktree.to_string(),
        String::from("--results-directory"),
        input.answers_directory.to_string(),
    ];
}

/// Inputs for one checks unit argument array.
///
/// What:
///  `StartChecksArgumentsInput` borrows the unit,
///  worktree,
///  log,
///  answers folder and caps;
///  its sibling owned strings would copy four values per call.
/// Why:
///  pure argument renditions and the launcher share one input record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type StartChecksArgumentsInput = {
///   unit: string; worktree: string; log: string; answersDirectory: string; caps: ScopeCaps;
/// };
/// ```
#[derive(Debug)]
pub struct StartChecksArgumentsInput<'a> {
    /// The checks unit name.
    pub unit: &'a str,
    /// The absolute worktree the checks run in.
    pub worktree: &'a str,
    /// The absolute checks log path.
    pub log: &'a str,
    /// The absolute answers folder path.
    pub answers_directory: &'a str,
    /// The caps the unit carries.
    pub caps: &'a ScopeCaps,
}

/// Resolve one pathstring lexically,
/// as Node's `path.resolve` does.
///
/// What:
///  calls the shared lexical resolver and converts its error to a start error.
/// Why:
///  the launcher passes resolved paths to the unit and the start record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// resolve(value);
/// ```
fn resolve_text(value: &str) -> Result<String, StartChecksError> {
    let resolved: PathBuf = match resolve_path(Path::new(value)) {
        Ok(path) => path,
        Err(error) => {
            return Err(unexpected_error(error.to_string()));
        }
    };
    return Ok(resolved.to_string_lossy().into_owned());
}

/// Print each nonblank line of one captured stream.
///
/// What:
///  splits on `\n`,
///  keeps lines whose JavaScript-trimmed form is nonempty,
///  and prints the original line through `print`.
/// Why:
///  systemd-run prints blank separator lines a coordinator does not need.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const line of text.split('\n')) if (line.trim() !== '') print(line);
/// ```
fn print_nonblank_lines(
    text: &str,
    print: &mut dyn FnMut(&str),
) {
    for line in text.split('\n') {
        if !javascript_trimmed(line).is_empty() {
            print(line);
        }
    }
}

/// Start one gate's checks beside it and answer where the unit,
/// log and answers folder are.
///
/// What:
///  validates caps,
///  writes the start record,
///  creates the log folder,
///  runs `systemd-run` through the injected command layer and prints its lines.
/// Why:
///  the gate's verdict later reads the answer folder this start ties to the gate.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function startChecksBesideGate({ gateUnit, gateLog, commit, worktreePath, caps, print }): Promise<StartedChecks>
/// ```
pub fn start_checks_beside_gate<L: GateCommandLayer + ?Sized>(
    input: &StartChecksInput<'_>,
    layer: &L,
    print: &mut dyn FnMut(&str),
) -> Result<StartedChecks, StartChecksError> {
    // The caps checked against what systemd reads before anything is written.
    let requested_caps: ScopeCaps = match input.caps {
        Some(given_caps) => given_caps.clone(),
        None => default_checks_unit_caps(),
    };
    let checked_caps: ScopeCaps = checked_scope_caps(requested_caps)?;
    // The unit, log and answers folder names derived from the gate's own names.
    let unit: String = checks_unit_name_of(input.gate_unit);
    let log: String = checks_log_path_of(input.gate_log);
    let answers_directory: String = answers_directory_of(input.gate_log);
    // The paths the start record and unit use, resolved against this directory.
    let resolved_worktree: String = resolve_text(input.worktree_path)?;
    let resolved_log: String = resolve_text(log.as_str())?;
    let resolved_answers: String = resolve_text(answers_directory.as_str())?;
    // The recorded checks this run starts, with unique labels.
    let mut task_words: Vec<String> = Vec::new();
    for task in RECORDED_CHECK_TASKS {
        task_words.push(String::from(*task));
    }
    let checks = named_checks(task_words.as_slice())?;
    // The start record is written before the unit starts.
    write_answers_started(
        answers_directory.as_str(),
        input.gate_unit,
        unit.as_str(),
        input.commit,
        resolved_worktree.as_str(),
        checks.as_slice(),
    )?;
    // The log folder is made here because systemd makes only the log file.
    if let Some(parent) = Path::new(resolved_log.as_str()).parent()
        && let Err(error) = std::fs::create_dir_all(parent)
    {
        return Err(unexpected_error(error.to_string()));
    }
    // The complete systemd-run argument array and bounded request.
    let argument_words: Vec<String> = checks_unit_arguments(&StartChecksArgumentsInput {
        unit: unit.as_str(),
        worktree: resolved_worktree.as_str(),
        log: resolved_log.as_str(),
        answers_directory: resolved_answers.as_str(),
        caps: &checked_caps,
    });
    let request = GateCommandRequest {
        program: SYSTEMD_RUN_PROGRAM,
        args: argument_words.as_slice(),
        deadline_milliseconds: CHECKS_START_DEADLINE_MILLISECONDS,
        environment: None,
        working_directory: None,
    };
    let started = run_gate_command_or_throw_with(layer, &request)?;
    print_nonblank_lines(started.stdout.as_str(), print);
    print_nonblank_lines(started.stderr.as_str(), print);
    print(format!("{}.service={}", unit, log).as_str());
    return Ok(StartedChecks {
        unit,
        log,
        answers_directory,
    });
}

/// Scripted command layers for the start-checks controls.
#[cfg(test)]
#[path = "gate_checks_start_test_support.rs"]
mod start_test_support;

/// Sidecar controls for the captured start arguments and start cases.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // native-gate-checks-start cases in the gate checks corpus.
/// ```
#[cfg(test)]
#[path = "gate_checks_start_tests.rs"]
mod tests;
