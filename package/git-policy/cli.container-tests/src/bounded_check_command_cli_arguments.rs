//! What:
//!  The verification-checks command line and the settings it reads with clap.
//! Why:
//!  The command takes the checkout,
//!  deadline,
//!  scope caps,
//!  answer folder and task names with the same refusals as the TypeScript CLI.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { gateOptions, ... } from './native-gate-arguments.ts';
//! // import { namedChecks, recordedCheckTasks } from './native-check-answers.ts';
//! ```

/// Import clap's parser derive.
///
/// What:
///     `Parser` derives the long-option and positional grammar from the fields below.
/// Why:
///     the command keeps one description of its options and refuses mistyped ones.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { parseArgs } from 'node:util';
/// ```
use clap::Parser;
/// Import the ordered map for option values.
///
/// What:
///     `BTreeMap` holds parsed option values by flag;
///     its sibling `HashMap` has no stable order.
/// Why:
///     the existing option readers accept one `GateOptions` record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// new Map<string, string>();
/// ```
use std::collections::BTreeMap;
/// Import the shared parsed option shape.
///
/// What:
///     `GateOptions` holds values and positionals;
///     `parse_gate_options` reproduces the Node parseArgs refusals.
/// Why:
///     clap parses the line while the fallback keeps the captured wording.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type GateOptions = { values: Map<string, string>; positionals: string[] };
/// ```
use crate::gate_verdict_arguments::{
    GateOptions,
    number_option,
    parse_gate_options,
    text_option,
};
/// Import the shared clap refusal helpers.
///
/// What:
///     `clap_refusal` and `repeated_option_refusal` format unknown,
///     missing and repeated option refusals as the TypeScript does.
/// Why:
///     the command line contract stays identical under clap.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// gateOptions({ argv, knownOptions });
/// ```
use crate::gate_scope_cli_options::{
    clap_refusal,
    repeated_option_refusal,
};
/// Import the cap option names and readers.
///
/// What:
///     `CPU_QUOTA_OPTION`,
///     `MEMORY_MAX_OPTION`,
///     `TASKS_MAX_OPTION`,
///     `IO_WEIGHT_OPTION`,
///     `deadline_milliseconds_option` and `deadline_milliseconds_option` read the shared options.
/// Why:
///     the check scope's caps and deadline use the same readers and refusal sentences as the gate commands.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { cpuQuotaOption, deadlineMillisecondsOption, ioWeightOption, memoryMaxOption, tasksMaxOption } from './native-gate-arguments.ts';
/// ```
use crate::gate_scope_arguments::{
    CPU_QUOTA_OPTION,
    IO_WEIGHT_OPTION,
    MEMORY_MAX_OPTION,
    TASKS_MAX_OPTION,
    deadline_milliseconds_option,
};
/// Import the scope cap record and validator.
///
/// What:
///     `ScopeCaps`,
///     `checked_scope_caps` and `default_check_scope_caps` build the checked caps.
/// Why:
///     option overrides become one validated scope cap record before any check starts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { checkedScopeCaps, defaultCheckScopeCaps } from './native-capped-scope-command.ts';
/// ```
use crate::bounded_check_command_scope_caps::{
    ScopeCaps,
    checked_scope_caps,
    default_check_scope_caps,
};
/// Import the task label builder.
///
/// What:
///     `named_checks` pairs every task with its unique label.
/// Why:
///     two tasks with colliding labels must never share a scope or answer file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { namedChecks, recordedCheckTasks } from './native-check-answers.ts';
/// ```
use crate::check_results_answers::{
    RECORDED_CHECK_TASKS,
    named_checks,
};
/// Import the check answer types.
///
/// What:
///     `NamedCheck` names one task and label;
///     `CheckAnswer`,
///     `write_check_answer_file` and `write_answers_ended` are used by the runner.
/// Why:
///     the runner records each check answer through the existing writers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { writeAnswersEnded, writeCheckAnswerFile } from './native-check-answers.ts';
/// ```
use crate::gate_verdict_check_answer_types::{
    CheckAnswer,
    NamedCheck,
};
/// Import the answer writers.
///
/// What:
///     `write_answers_ended` and `write_check_answer_file` write atomic JSON records.
/// Why:
///     the gate verdict reader reads the same record shapes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { writeAnswersEnded, writeCheckAnswerFile } from './native-check-answers.ts';
/// ```
use crate::gate_verdict_check_answer_write::{
    write_answers_ended,
    write_check_answer_file,
};
/// Import the shared refusal type.
///
/// What:
///     `NativeGateError` is returned for bad caps,
///     deadlines and task labels.
/// Why:
///     the command boundary prints one sentence and exits one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { NativeGateError } from './native-gate-error.ts';
/// ```
use crate::gate_verdict_error::NativeGateError;

/// Option that names the checkout the checks run in.
///
/// What:
///     `WORKTREE_OPTION` is `--worktree`.
/// Why:
///     it overrides the process working directory as the run folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const worktreeOption = '--worktree';
/// ```
pub const WORKTREE_OPTION: &str = "--worktree";

/// Option that names how long one check may run.
///
/// What:
///     `DEADLINE_OPTION` is `--deadline-seconds`.
/// Why:
///     seconds are converted to milliseconds for the scope runner.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const deadlineOption = '--deadline-seconds';
/// ```
pub const DEADLINE_OPTION: &str = "--deadline-seconds";

/// Option that names the folder a run leaves its answers in.
///
/// What:
///     `RESULTS_DIRECTORY_OPTION` is `--results-directory`.
/// Why:
///     a gate launcher names it while a hand run leaves it absent.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const resultsDirectoryOption = '--results-directory';
/// ```
pub const RESULTS_DIRECTORY_OPTION: &str = "--results-directory";

/// Seconds one check is given when the caller names none.
///
/// What:
///     `DEFAULT_CHECK_DEADLINE_SECONDS` is nine hundred.
/// Why:
///     the recorded command gave each check fifteen minutes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const defaultCheckDeadlineSeconds = 900;
/// ```
pub const DEFAULT_CHECK_DEADLINE_SECONDS: u64 = 900;

/// How the command is called.
///
/// What:
///     `VERIFICATION_CHECKS_USAGE` is the captured usage sentence.
/// Why:
///     a refusal names the accepted options and positionals.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const usage = 'usage: native:ts-checks ...';
/// ```
pub const VERIFICATION_CHECKS_USAGE: &str = "usage: native:ts-checks [--worktree <path>] [--deadline-seconds <count>] [--results-directory <path>] [--unit-cpu-quota <value>] [--unit-memory-max <value>] [--unit-tasks-max <count>] [--unit-io-weight <weight>] [<task>...]";

/// The known options of the verification-checks command in refusal order.
///
/// What:
///     `KNOWN_OPTIONS` lists the three command options then the four scope cap options.
/// Why:
///     repeated and unknown option refusals and clap mapping use one ordered list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const knownOptions = [worktreeOption, deadlineOption, resultsDirectoryOption, cpuQuotaOption, memoryMaxOption, tasksMaxOption, ioWeightOption];
/// ```
const KNOWN_OPTIONS: [&str; 7] = [
    WORKTREE_OPTION,
    DEADLINE_OPTION,
    RESULTS_DIRECTORY_OPTION,
    CPU_QUOTA_OPTION,
    MEMORY_MAX_OPTION,
    TASKS_MAX_OPTION,
    IO_WEIGHT_OPTION,
];

/// The options and positionals as clap reads them.
///
/// What:
///     `VerificationChecksCli` owns each long option and the positional task list.
/// Why:
///     clap rejects unknown options and missing values before any check starts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// gateOptions({ argv, knownOptions });
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Parser)]
#[command(name = "native:ts-checks", disable_help_flag = true, disable_version_flag = true)]
pub struct VerificationChecksCli {
    /// Checkout the checks run in.
    #[arg(long = "worktree", value_name = "path")]
    pub worktree: Option<String>,
    /// Seconds one check may run.
    #[arg(long = "deadline-seconds", value_name = "count")]
    pub deadline_seconds: Option<String>,
    /// Folder the run leaves its answers in.
    #[arg(long = "results-directory", value_name = "path")]
    pub results_directory: Option<String>,
    /// Scope CPU quota.
    #[arg(long = "unit-cpu-quota", value_name = "value")]
    pub unit_cpu_quota: Option<String>,
    /// Scope memory cap.
    #[arg(long = "unit-memory-max", value_name = "value")]
    pub unit_memory_max: Option<String>,
    /// Scope task cap.
    #[arg(long = "unit-tasks-max", value_name = "count")]
    pub unit_tasks_max: Option<String>,
    /// Scope disk weight.
    #[arg(long = "unit-io-weight", value_name = "weight")]
    pub unit_io_weight: Option<String>,
    /// Task names to run instead of the package's own.
    #[arg(value_name = "task")]
    pub tasks: Vec<String>,
}

/// Convert parsed clap options into the shared gate option record.
///
/// What:
///     inserts every option that was given under its flag and copies the task positionals.
/// Why:
///     the shared option readers and refusal code recognize the same flag names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// new Map(Object.entries(parsed.values));
/// ```
fn gate_options_of(cli: &VerificationChecksCli) -> GateOptions {
    // What: `BTreeMap::new()` starts the ordered option values.
    // Why:  the shared readers look flags up by name.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const values = new Map();
    // ```
    let mut values: BTreeMap<String, String> = BTreeMap::new();
    // What: `if let Some(value)` stores each non-absent option.
    // Why:  absent flags must fall back to their defaults.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (cli.worktree !== undefined) values.set('--worktree', cli.worktree);
    // ```
    if let Some(value) = &cli.worktree {
        // What: `.insert` records the worktree under its flag.
        // Why:  `text_option` reads it by this name.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // values.set('--worktree', value);
        // ```
        values.insert(WORKTREE_OPTION.to_string(), value.clone());
    }
    // What: `if let Some(value)` stores the deadline text.
    // Why:  the deadline reader parses whole seconds from it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (cli.deadlineSeconds !== undefined) values.set('--deadline-seconds', cli.deadlineSeconds);
    // ```
    if let Some(value) = &cli.deadline_seconds {
        // What: `.insert` records the deadline under its flag.
        // Why:  `deadline_milliseconds_option` reads it by this name.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // values.set('--deadline-seconds', value);
        // ```
        values.insert(DEADLINE_OPTION.to_string(), value.clone());
    }
    // What: `if let Some(value)` stores the answer folder.
    // Why:  the runner reads this option to decide whether to write records.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (cli.resultsDirectory !== undefined) values.set('--results-directory', cli.resultsDirectory);
    // ```
    if let Some(value) = &cli.results_directory {
        // What: `.insert` records the folder under its flag.
        // Why:  the command reads the option under this name.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // values.set('--results-directory', value);
        // ```
        values.insert(RESULTS_DIRECTORY_OPTION.to_string(), value.clone());
    }
    // What: `if let Some(value)` stores the CPU quota override.
    // Why:  the cap reader falls back to the default when absent.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (cli.unitCpuQuota !== undefined) values.set('--unit-cpu-quota', cli.unitCpuQuota);
    // ```
    if let Some(value) = &cli.unit_cpu_quota {
        // What: `.insert` records the quota under its flag.
        // Why:  `text_option` reads it by this name.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // values.set('--unit-cpu-quota', value);
        // ```
        values.insert(CPU_QUOTA_OPTION.to_string(), value.clone());
    }
    // What: `if let Some(value)` stores the memory maximum override.
    // Why:  the cap reader falls back to the default when absent.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (cli.unitMemoryMax !== undefined) values.set('--unit-memory-max', cli.unitMemoryMax);
    // ```
    if let Some(value) = &cli.unit_memory_max {
        // What: `.insert` records the memory cap under its flag.
        // Why:  `text_option` reads it by this name.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // values.set('--unit-memory-max', value);
        // ```
        values.insert(MEMORY_MAX_OPTION.to_string(), value.clone());
    }
    // What: `if let Some(value)` stores the task limit override.
    // Why:  the cap reader parses a whole number from it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (cli.unitTasksMax !== undefined) values.set('--unit-tasks-max', cli.unitTasksMax);
    // ```
    if let Some(value) = &cli.unit_tasks_max {
        // What: `.insert` records the task limit under its flag.
        // Why:  `number_option` reads it by this name.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // values.set('--unit-tasks-max', value);
        // ```
        values.insert(TASKS_MAX_OPTION.to_string(), value.clone());
    }
    // What: `if let Some(value)` stores the disk weight override.
    // Why:  the cap reader parses a whole number from it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (cli.unitIoWeight !== undefined) values.set('--unit-io-weight', cli.unitIoWeight);
    // ```
    if let Some(value) = &cli.unit_io_weight {
        // What: `.insert` records the disk weight under its flag.
        // Why:  `number_option` reads it by this name.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // values.set('--unit-io-weight', value);
        // ```
        values.insert(IO_WEIGHT_OPTION.to_string(), value.clone());
    }
    // What: `return GateOptions { ... }` hands the record to the shared readers.
    // Why:  the runner never reads clap fields directly.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { values, positionals: cli.tasks };
    // ```
    return GateOptions {
        values,
        positionals: cli.tasks.clone(),
    };
}

/// Parse the verification-checks command line with clap and the shared refusals.
///
/// What:
///     refuses repeated flags,
///     parses with clap and maps parse errors through the Node-shaped refusal parser first.
/// Why:
///     unknown,
///     missing and ambiguous option refusals keep the captured TypeScript wording.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// gateOptions({ argv, knownOptions });
/// ```
pub fn parse_verification_checks_options(
    argv: &[String]
) -> Result<GateOptions, NativeGateError> {
    // What: `if let Some(refusal)` returns the repeated-option refusal first.
    // Why:  which of two values names an option must never depend on clap's choice.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (repeated.length > 0) throw new NativeGateError(...);
    // ```
    if let Some(refusal) = repeated_option_refusal(argv, &KNOWN_OPTIONS) {
        // What: `return Err(refusal)` refuses the repeated flag.
        // Why:  the captured wording names every repeated flag in order.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // throw refusal;
        // ```
        return Err(refusal);
    }
    // What: `with_program` adds the program name clap expects first.
    // Why:  `try_parse_from` reads the program word before options.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const argvWithProgram = ['native:ts-checks', ...argv];
    // ```
    let mut with_program: Vec<String> = vec![String::from("native:ts-checks")];
    // What: `.extend(...)` appends the caller's words after the program name.
    // Why:  clap parses the same arguments the TypeScript received.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // argvWithProgram.push(...argv);
    // ```
    with_program.extend(argv.iter().cloned());
    // What: `VerificationChecksCli::try_parse_from(...)` parses through clap.
    // Why:     command args are parsed with clap as the port requires.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const parsed = gateOptions({ argv, knownOptions });
    // ```
    match VerificationChecksCli::try_parse_from(with_program) {
        Ok(cli) => {
            // What: `return Ok(gate_options_of(&cli))` converts the parsed options to the shared shape.
            // Why:  every reader takes the one option record.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return parsed;
            // ```
            return Ok(gate_options_of(&cli));
        }
        Err(error) => {
            // What: `parse_gate_options(argv, ...)` reproduces the Node parse refusal when it has one.
            // Why:  unknown,
            // missing and ambiguous values keep the exact captured sentences before clap's text.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // try { return parseArgs(...); } catch (caught) { throw new NativeGateError(...); }
            // ```
            match parse_gate_options(argv, &KNOWN_OPTIONS) {
                Err(refusal) => {
                    // What: `return Err(refusal)` answers the captured Node-shaped refusal.
                    // Why:  the TypeScript command printed this sentence through runGateMain.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // throw refusal;
                    // ```
                    return Err(refusal);
                }
                Ok(_parsed) => {
                    // What: `return Err(clap_refusal(&error, &KNOWN_OPTIONS))` maps the remaining clap error.
                    // Why:  a parse failure with no Node-shaped refusal still becomes a gate refusal.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // throw new NativeGateError(String(error));
                    // ```
                    return Err(clap_refusal(&error, &KNOWN_OPTIONS));
                }
            }
        }
    }
}

/// The resolved settings one verification-checks run uses.
///
/// What:
///     `VerificationChecksSettings` owns the checkout,
///     deadline,
///     caps,
///     task list and optional answer folder;
///     its sibling an option map would leave defaults unresolved.
/// Why:
///     the runner needs every resolved value before starting any check.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Settings = { worktree: string; deadlineMilliseconds: number; caps: ScopeCaps; tasks: string[]; resultsDirectory?: string };
/// ```
#[derive(Clone, Debug, PartialEq)]
pub struct VerificationChecksSettings {
    /// The checkout the checks run in.
    pub worktree: String,
    /// How long one check may run,
    /// in milliseconds.
    pub deadline_milliseconds: u64,
    /// The caps every check scope carries.
    pub caps: ScopeCaps,
    /// The tasks to run,
    /// in input order.
    pub tasks: Vec<String>,
    /// The folder answers are written to,
    /// or nothing for a hand run.
    pub results_directory: Option<String>,
}

/// Read the runner settings from parsed options and the process working directory.
///
/// What:
///     resolves the worktree,
///     deadline and caps with their defaults,
///     and picks the caller's tasks or the package's own recorded list.
/// Why:
///     every default and refusal is decided before any check scope starts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function settingsFromOptions({ options, workingDirectory }): Settings
/// ```
pub fn verification_checks_settings(
    options: &GateOptions,
    working_directory: &str,
) -> Result<VerificationChecksSettings, NativeGateError> {
    // What: `worktree` reads the option or falls back to the process directory.
    // Why:  a hand run from the checkout needs no explicit option.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const worktree = textOption({ options, name: worktreeOption, fallback: process.cwd() });
    // ```
    let worktree: String =
        text_option(options, WORKTREE_OPTION, working_directory);
    // What: `deadline_milliseconds` reads whole seconds and refuses zero or oversized values.
    // Why:  a check with no deadline could hold the runner forever.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const deadlineMilliseconds = deadlineMillisecondsOption({ options, name: deadlineOption, fallbackSeconds: defaultCheckDeadlineSeconds });
    // ```
    let deadline_milliseconds: u64 = deadline_milliseconds_option(
        options,
        DEADLINE_OPTION,
        DEFAULT_CHECK_DEADLINE_SECONDS,
    )?;
    // What: `defaults` holds the recorded cap defaults.
    // Why:  an absent cap option keeps the measured bound.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const defaults = defaultCheckScopeCaps;
    // ```
    let defaults: ScopeCaps = default_check_scope_caps();
    // What: `caps` combines option overrides with the defaults and validates them.
    // Why:  no unusable cap may reach systemd.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const caps = checkedScopeCaps({ caps: checkCapsFromOptions({ options }) });
    // ```
    let caps: ScopeCaps = checked_scope_caps(ScopeCaps {
        unit_cpu_quota: text_option(
            options,
            CPU_QUOTA_OPTION,
            defaults.unit_cpu_quota.as_str(),
        ),
        unit_memory_max: text_option(
            options,
            MEMORY_MAX_OPTION,
            defaults.unit_memory_max.as_str(),
        ),
        unit_tasks_max: number_option(
            options,
            TASKS_MAX_OPTION,
            defaults.unit_tasks_max as u64,
        )? as f64,
        unit_io_weight: number_option(
            options,
            IO_WEIGHT_OPTION,
            defaults.unit_io_weight as u64,
        )? as f64,
    })?;
    // What: `tasks` is the caller's positionals or the package's recorded check list.
    // Why:  a run that names no task checks the package's own unit tests, types and lint.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const tasks = options.positionals.length === 0 ? recordedCheckTasks : options.positionals;
    // ```
    let tasks: Vec<String> = if options.positionals.is_empty() {
        // What: `RECORDED_CHECK_TASKS.iter().map(...)` copies the default task names.
        // Why:  the returned settings own their task list.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // [...recordedCheckTasks]
        // ```
        RECORDED_CHECK_TASKS
            .iter()
            .map(|task| return (*task).to_string())
            .collect()
    } else {
        options.positionals.clone()
    };
    // What: `results_directory` clones the option when present.
    // Why:  an absent option means no answer files on disk.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const resultsDirectory = options.values.get(resultsDirectoryOption);
    // ```
    let results_directory: Option<String> = options
        .values
        .get(RESULTS_DIRECTORY_OPTION)
        .cloned();
    // What: `return Ok(VerificationChecksSettings { ... })` hands the resolved settings back.
    // Why:  the runner starts checks from this one record.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { worktree, deadlineMilliseconds, caps, tasks, resultsDirectory };
    // ```
    return Ok(VerificationChecksSettings {
        worktree,
        deadline_milliseconds,
        caps,
        tasks,
        results_directory,
    });
}

/// Pair every task with its unique label before any scope starts.
///
/// What:
///     calls `named_checks` over the resolved task list.
/// Why:
///     the runner needs each task's label for its scope and answer file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const named = namedChecks({ tasks });
/// ```
pub fn named_checks_of_settings(
    settings: &VerificationChecksSettings
) -> Result<Vec<NamedCheck>, NativeGateError> {
    // What: `return named_checks(...)` refuses a task with no label characters.
    // Why:  an unnamed check could share a scope with another.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return namedChecks({ tasks: settings.tasks });
    // ```
    return named_checks(settings.tasks.as_slice());
}

/// Write one check's answer file into the results folder.
///
/// What:
///     builds the `CheckAnswer` record and calls the existing atomic writer.
/// Why:
///     the answer folder holds the same shape the gate verdict reader expects.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await writeCheckAnswerFile({ directory, label, answer });
/// ```
pub fn write_answer_for_check(
    directory: &str,
    label: &str,
    check: &crate::bounded_check_command_results::CheckRun,
    result: &crate::bounded_check_command_results::CheckResult,
) -> Result<(), NativeGateError> {
    // What: `answer` copies the task, scope, verdict and printed lines.
    // Why:  the writer serializes one owned record.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const answer = { task, scope, passed, lines };
    // ```
    let answer = CheckAnswer {
        task: check.task.clone(),
        scope: check.scope.clone(),
        passed: result.passed,
        lines: result.lines.clone(),
    };
    // What: `return write_check_answer_file(...)` writes the atomic record.
    // Why:  a reader sees the previous or the new answer, never a torn one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return await writeCheckAnswerFile({ directory, label, answer });
    // ```
    return write_check_answer_file(directory, label, &answer);
}

/// Write the ended record for a completed run.
///
/// What:
///     calls the existing atomic writer with the run's status.
/// Why:
///     a missing check answer with an ended record is told from one still working.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await writeAnswersEnded({ directory, status });
/// ```
pub fn write_ended_record(
    directory: &str,
    status: i32,
) -> Result<(), NativeGateError> {
    // What: `i64::from(status)` widens the status for the writer.
    // Why:  the record writer stores a signed JSON integer.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await writeAnswersEnded({ directory, status });
    // ```
    return write_answers_ended(directory, i64::from(status));
}
