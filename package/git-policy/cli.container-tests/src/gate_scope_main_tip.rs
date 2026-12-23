//! The `native:gate:main-tip` command.
//!
//! What:
//!  Moves the gate worktree to main's tip,
//!  starts a gate there,
//!  and starts the package checks beside it.
//! Why:
//!  A release gate runs on main's tip and the checks answer beside the same commit.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // process.exitCode = await runGateMain({ main });
//! ```

/// Import the ordered map used for gate options and Git environment.
///
/// What:
///     `BTreeMap` is Rust's ordered map;
///     its `HashMap` sibling has no stable order.
/// Why:
///     option values and child environments are collected by name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// new Map<string, string>();
/// ```
use std::collections::BTreeMap;
/// Import path types for child working directory.
///
/// What:
///     `Path` is Rust's borrowed filesystem path.
/// Why:
///     Git children run in the command's own working directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.cwd()
/// ```
use std::path::Path;
/// Import the gate refusal type.
///
/// What:
///     `NativeGateError` is the gate commands' person-actionable refusal.
/// Why:
///     every failure is returned through it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { NativeGateError } from './native-gate-error.ts';
/// ```
use crate::gate_verdict_error::NativeGateError;
/// Import the shared parsed option record.
///
/// What:
///     `GateOptions` holds option values and positionals.
/// Why:
///     the clap options convert into the existing cap reader record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type GateOptions = { values: Map<string, string>; positionals: string[] };
/// ```
use crate::gate_verdict_arguments::GateOptions;
/// Import the cap option names and reader.
///
/// What:
///     the six cap options and `gate_caps_from_options` parse and check caps.
/// Why:
///     main tip accepts the same cap overrides as launch.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { gateCapsFromOptions, gateCapsOptionNames } from './native-gate-arguments.ts';
/// ```
use crate::gate_scope_arguments::gate_caps_from_options;
/// Import the checks start and its default caps.
///
/// What:
///     `default_checks_unit_caps` and `start_checks_beside_gate_with_launcher` start the checks.
/// Why:
///     main tip starts them only after the gate was queued.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { startChecksBesideGate } from './native-gate-checks-start.ts';
/// ```
use crate::gate_scope_checks_start::{
    ScopeCaps,
    default_checks_unit_caps,
    start_checks_beside_gate_with_launcher,
};
/// Import the clap option table and parser.
///
/// What:
///     `MainTipCli`,
///     `gate_options_of` and `parse_main_tip_options` parse the flags and convert to gate options.
/// Why:
///     main tip keeps its captured refusals while clap reads its flags.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { gateOptions } from './native-gate-arguments.ts';
/// ```
use crate::gate_scope_main_tip_options::{
    MainTipCli,
    gate_options_of,
    parse_main_tip_options,
};
/// Import path environment and gate path answers.
///
/// What:
///     `GatePathEnvironment`,
///     `promptless_git_settings`,
///     `gate_log_directory_of`,
///     `gate_repository_of`,
///     `gate_worktree_name_of` and `gate_worktree_path` derive every path.
/// Why:
///     the option wins over the environment and the environment over defaults.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { gateLogDirectoryOf, gateWorktreeNameOf, gateRepositoryOf, gateWorktreePath } from './native-gate-paths.ts';
/// ```
use crate::gate_scope_paths::{
    GatePathEnvironment,
    GIT_DEADLINE_MILLISECONDS,
    GIT_PROGRAM,
    gate_log_directory_of,
    gate_repository_of,
    gate_worktree_name_of,
    gate_worktree_path,
    promptless_git_settings,
};
/// Import the bounded command runner and refusal.
///
/// What:
///     `GateCommandInput` and `run_gate_command_or_throw` run each Git step.
/// Why:
///     no Git step may wait forever and every step reports one refusal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runGateCommandOrThrow } from './native-gate-run.ts';
/// ```
use crate::gate_scope_run::{
    GateCommandInput,
    run_gate_command_or_throw,
};
/// Import the start unit operation.
///
/// What:
///     `StartGateUnitInput` and `start_gate_unit_with_launcher` queue the gate.
/// Why:
///     main tip starts the gate over the injected launcher.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { startGateUnit } from './native-gate-start.ts';
/// ```
use crate::gate_scope_start::{
    StartedGate,
    StartGateUnitInput,
    start_gate_unit_with_launcher,
};
/// Import the unit label builder and local moment.
///
/// What:
///     `gate_label_on_main_tip` and `LocalMoment` build the main tip unit label.
/// Why:
///     the label names the worktree and commit the gate tested.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { gateLabelOnMainTip } from './native-gate-unit-name.ts';
/// ```
use crate::gate_scope_unit_name::{
    LocalMoment,
    gate_label_on_main_tip,
};
/// Import the injected unit launcher.
///
/// What:
///     `UnitLauncher` queues a gate or checks unit through production or a stand-in.
/// Why:
///     main tip starts both units through one injected operation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runGateCommandOrThrow } from './native-gate-run.ts';
/// ```
use crate::gate_scope_unit_launcher::UnitLauncher;
/// Import the JavaScript whitespace trimmer.
///
/// What:
///     `trim_javascript_whitespace` trims Git's commit and status text as JavaScript's `trim` does.
/// Why:
///     the TypeScript command trims these outputs before comparing or printing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// stdout.trim()
/// ```
use crate::rented_options_javascript_text::trim_javascript_whitespace;
/// Import the UTF-16 slice helper.
///
/// What:
///     `slice_units` slices text by JavaScript UTF-16 code units.
/// Why:
///     the dirty-worktree refusal prints the first 800 JavaScript code units of status.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// status.slice(0, printedStatusCharacters)
/// ```
use crate::module_index_text_units::slice_units;

/// Characters of the short commit label.
///
/// What:
///     `SHORT_SHA_DIGITS` is 10.
/// Why:
///     the label and printed line name a commit a person can find.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const shortShaDigits = 10;
/// ```
pub const SHORT_SHA_DIGITS: usize = 10;

/// Exit status of a worktree that holds uncommitted work and was not moved.
///
/// What:
///     `WORKTREE_NOT_CLEAN_EXIT_CODE` is 2.
/// Why:
///     the caller tells an untouched dirty worktree from a refused start.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const worktreeNotCleanExitCode = 2;
/// ```
pub const WORKTREE_NOT_CLEAN_EXIT_CODE: i32 = 2;

/// Characters of dirty worktree status a refusal prints.
///
/// What:
///     `PRINTED_STATUS_CHARACTERS` is 800.
/// Why:
///     the printed status is bounded while still naming the changed files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const printedStatusCharacters = 800;
/// ```
pub const PRINTED_STATUS_CHARACTERS: usize = 800;

/// How the main tip command is called.
///
/// What:
///     `USAGE` is the captured main tip usage sentence.
/// Why:
///     a positional refusal prints it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const usage = 'usage: native:gate:main-tip ...';
/// ```
pub const USAGE: &str = "usage: native:gate:main-tip [--repository <path>] [--worktree <name>] [--log-directory <path>] [--unit-cpu-quota <value>] [--unit-memory-max <value>] [--unit-tasks-max <count>] [--unit-io-weight <weight>] [--container-pids-limit <count>]";

/// Build the Git child environment:
/// this environment plus promptless settings.
///
/// What:
///     copies `base` and inserts `GIT_ASKPASS` and `GIT_TERMINAL_PROMPT`.
/// Why:
///     a checkout that asked for a password would hold the command open.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { ...process.env, ...promptlessGitSettings }
/// ```
fn git_environment_of(base: &BTreeMap<String, String>) -> BTreeMap<String, String> {
    let mut environment: BTreeMap<String, String> = base.clone();
    for (name, value) in promptless_git_settings() {
        environment.insert(name, value);
    }
    return environment;
}

/// Run one main tip Git step with the shared environment and working directory.
///
/// What:
///     calls `run_gate_command_or_throw` with `git`,
///     the given arguments,
///     the Git deadline and the prepared environment.
/// Why:
///     every Git step of main tip has the same bound and environment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// runGateCommandOrThrow({ program: gitProgram, args, deadlineMilliseconds: gitDeadlineMilliseconds, environment: gitEnvironment });
/// ```
fn run_git(
    arguments: &[String],
    environment: &BTreeMap<String, String>,
    working_directory: &str,
) -> Result<String, NativeGateError> {
    let outcome = run_gate_command_or_throw(GateCommandInput {
        program: GIT_PROGRAM,
        args: arguments,
        deadline_milliseconds: GIT_DEADLINE_MILLISECONDS,
        environment: Some(environment),
        working_directory: Some(Path::new(working_directory)),
    })?;
    return Ok(outcome.stdout);
}

/// Whether main tip queued the gate.
///
/// What:
///     `GateStart` is `Started` with the gate or `Refused`;
///     its sibling an optional gate would let checks read a refused start.
/// Why:
///     checks start only when the gate was queued.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type GateStart = { kind: 'started'; gate: StartedGate } | { kind: 'refused' };
/// ```
enum GateStart {
    /// The start queued the gate.
    Started(
        /// The record of the queued gate naming its unit,
        /// log file and worktree.
        StartedGate,
    ),
    /// The start was refused and reported.
    Refused,
}

/// Run the main tip command over an injected unit launcher.
///
/// What:
///     parses options,
///     moves the clean gate worktree to main's tip,
///     starts the gate and then the checks beside it,
///     and prints the two status lines.
/// Why:
///     the binary passes the shared launcher and tests can pass a stand-in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.exitCode = await runGateMain({ main });
/// ```
pub fn run_main_tip(
    argv: &[String],
    environment: &GatePathEnvironment,
    home: &str,
    working_directory: &str,
    moment: LocalMoment,
    launcher: &mut dyn UnitLauncher,
    git_base_environment: &BTreeMap<String, String>,
    print: &mut dyn FnMut(&str),
    report: &mut dyn FnMut(&str),
) -> Result<i32, NativeGateError> {
    let cli: MainTipCli = parse_main_tip_options(argv)?;
    let options: GateOptions = gate_options_of(&cli);
    if !options.positionals.is_empty() {
        return Err(NativeGateError::new(format!(
            "native:gate:main-tip takes no positional arguments, and \"{}\" is one. {USAGE}",
            options.positionals.join(" ")
        )));
    }
    let repository: String = gate_repository_of(
        environment,
        cli.repository.as_deref(),
        working_directory,
    )?;
    let worktree: String = match cli.worktree.as_deref() {
        Some(value) => value.to_string(),
        None => gate_worktree_name_of(environment),
    };
    let worktree_path: String = gate_worktree_path(repository.as_str(), worktree.as_str())?;
    let git_environment: BTreeMap<String, String> =
        git_environment_of(git_base_environment);
    let short_argument: String = format!("--short={SHORT_SHA_DIGITS}");
    let rev_arguments: Vec<String> = vec![
        String::from("-C"),
        repository.clone(),
        String::from("rev-parse"),
        short_argument.clone(),
        String::from("main"),
    ];
    let sha_output: String = run_git(
        rev_arguments.as_slice(),
        &git_environment,
        working_directory,
    )?;
    let sha: String = trim_javascript_whitespace(sha_output.as_str()).to_string();
    let status_arguments: Vec<String> = vec![
        String::from("-C"),
        worktree_path.clone(),
        String::from("status"),
        String::from("--short"),
    ];
    let status: String = run_git(
        status_arguments.as_slice(),
        &git_environment,
        working_directory,
    )?;
    if !trim_javascript_whitespace(status.as_str()).is_empty() {
        let printed_status: String =
            slice_units(status.as_str(), 0, PRINTED_STATUS_CHARACTERS);
        print(
            format!("the gate worktree is not clean, so it was not moved:\n{printed_status}")
                .as_str(),
        );
        return Ok(WORKTREE_NOT_CLEAN_EXIT_CODE);
    }
    let checkout_arguments: Vec<String> = vec![
        String::from("-C"),
        worktree_path.clone(),
        String::from("checkout"),
        String::from("--quiet"),
        String::from("--detach"),
        sha.clone(),
    ];
    let _checkout_output: String = run_git(
        checkout_arguments.as_slice(),
        &git_environment,
        working_directory,
    )?;
    print(format!("gate worktree at {sha}").as_str());
    let log_directory: String = gate_log_directory_of(
        environment,
        home,
        cli.log_directory.as_deref(),
    )?;
    let label: String = gate_label_on_main_tip(worktree.as_str(), sha.as_str());
    let gate_start: GateStart = match gate_caps_from_options(&options) {
        Ok(caps) => match start_gate_unit_with_launcher(
            StartGateUnitInput {
                repository: repository.as_str(),
                worktree: worktree.as_str(),
                label: label.as_str(),
                log_directory: log_directory.as_str(),
                caps: &caps,
                moment,
                print,
            },
            launcher,
        ) {
            Ok(gate) => GateStart::Started(gate),
            Err(error) => {
                report(error.message());
                GateStart::Refused
            }
        },
        Err(error) => {
            report(error.message());
            GateStart::Refused
        }
    };
    let mut checks_started: bool = false;
    if let GateStart::Started(gate) = &gate_start {
        let checks_caps: ScopeCaps = default_checks_unit_caps();
        match start_checks_beside_gate_with_launcher(
            gate.unit.as_str(),
            gate.log.as_str(),
            sha.as_str(),
            gate.worktree.as_str(),
            &checks_caps,
            print,
            launcher,
        ) {
            Ok(_started) => {
                checks_started = true;
            }
            Err(error) => {
                report(error.message());
                checks_started = false;
            }
        }
    }
    let launch_status: i32 = match gate_start {
        GateStart::Started(_) => 0,
        GateStart::Refused => crate::gate_scope_gate_main::GATE_REFUSAL_EXIT_CODE,
    };
    let checks_status: i32 = if checks_started {
        0
    } else {
        crate::gate_scope_gate_main::GATE_REFUSAL_EXIT_CODE
    };
    print(format!("launch status {launch_status}").as_str());
    print(format!("checks status {checks_status}").as_str());
    if launch_status == 0 && checks_started {
        return Ok(0);
    }
    return Ok(crate::gate_scope_gate_main::GATE_REFUSAL_EXIT_CODE);
}
