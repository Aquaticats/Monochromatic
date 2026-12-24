//! The `native:gate` launch command.
//!
//! What:
//!  Parses the launch command line with clap,
//!  resolves the checkout,
//!  log folder and caps,
//!  and starts one gate unit.
//! Why:
//!  This is how a wrapper release gate is started,
//!  and every refusal keeps the captured command-line wording.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // process.exitCode = await runGateMain({ main });
//! ```

/// Import the cap option names and reader.
///
/// What:
///     `GATE_CAPS_OPTION_NAMES`,
///     `CONTAINER_MEMORY_OPTION`,
///     `CONTAINER_PIDS_LIMIT_OPTION`,
///     `CPU_QUOTA_OPTION`,
///     `IO_WEIGHT_OPTION`,
///     `MEMORY_MAX_OPTION`,
///     `TASKS_MAX_OPTION` and `gate_caps_from_options` name and validate every cap override.
/// Why:
///     launch accepts every cap flag with its recorded default.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { gateCapsFromOptions, gateCapsOptionNames } from './native-gate-arguments.ts';
/// ```
use crate::gate_scope_arguments::{
    CONTAINER_MEMORY_OPTION,
    CONTAINER_PIDS_LIMIT_OPTION,
    CPU_QUOTA_OPTION,
    IO_WEIGHT_OPTION,
    MEMORY_MAX_OPTION,
    TASKS_MAX_OPTION,
    gate_caps_from_options,
};
/// Import the clap refusal helpers.
///
/// What:
///     `clap_refusal` and `repeated_option_refusal` keep the captured parse failure wording.
/// Why:
///     launch refuses unknown,
///     missing and repeated options as the TypeScript command did.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { gateOptions } from './native-gate-arguments.ts';
/// ```
use crate::gate_scope_cli_options::{
    clap_refusal,
    repeated_option_refusal,
};
/// Import path environment answers.
///
/// What:
///     `GatePathEnvironment`,
///     `gate_log_directory_of` and `gate_repository_of` resolve the checkout and log folder.
/// Why:
///     option wins over environment and environment wins over the folder tree.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { gateLogDirectoryOf, gateRepositoryOf } from './native-gate-paths.ts';
/// ```
use crate::gate_scope_paths::{
    GatePathEnvironment,
    gate_log_directory_of,
    gate_repository_of,
};
/// Import the start-unit operation and its input record.
///
/// What:
///     `StartGateUnitInput` and `start_gate_unit_with_launcher` validate and queue one gate.
/// Why:
///     the launch command is one call to the injected start operation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { startGateUnit } from './native-gate-start.ts';
/// ```
use crate::gate_scope_start::{
    StartGateUnitInput,
    start_gate_unit_with_launcher,
};
/// Import the injected unit launcher.
///
/// What:
///     `UnitLauncher` queues the unit through production or a stand-in.
/// Why:
///     the launch core takes the operation as a dependency.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runGateCommandOrThrow } from './native-gate-run.ts';
/// ```
use crate::gate_scope_unit_launcher::UnitLauncher;
/// Import the local moment type.
///
/// What:
///     `LocalMoment` carries the launch moment for the unit stamp.
/// Why:
///     the launch stamps the unit with its start moment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// new Date()
/// ```
use crate::gate_scope_unit_name::LocalMoment;
/// Import the shared parsed option record.
///
/// What:
///     `GateOptions` holds option values and positionals for the cap and path readers.
/// Why:
///     the clap struct converts into the existing option record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type GateOptions = { values: Map<string, string>; positionals: string[] };
/// ```
use crate::gate_verdict_arguments::{
    GateOptions,
    parse_gate_options,
};
/// Import the gate refusal type.
///
/// What:
///     `NativeGateError` is the gate commands' person-actionable refusal.
/// Why:
///     every bad command line or missing path returns this type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { NativeGateError } from './native-gate-error.ts';
/// ```
use crate::gate_verdict_error::NativeGateError;
/// Import clap's parser derive.
///
/// What:
///     `Parser` derives the option grammar from the fields below.
/// Why:
///     the command flags are parsed by clap instead of a hand-written scanner.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { parseArgs } from 'node:util';
/// ```
use clap::Parser;
/// Import the ordered map used to build the shared gate options record.
///
/// What:
///     `BTreeMap` is Rust's ordered map;
///     its `HashMap` sibling has no stable order.
/// Why:
///     the existing option readers take a `BTreeMap` of option values.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// new Map<string, string>();
/// ```
use std::collections::BTreeMap;

/// Option that names the checkout the gate worktree belongs to.
///
/// What:
///     `REPOSITORY_OPTION` is `--repository`.
/// Why:
///     it wins over the repository environment variable.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const repositoryOption = '--repository';
/// ```
pub const REPOSITORY_OPTION: &str = "--repository";

/// Option that names the folder the gate log is written to.
///
/// What:
///     `LOG_DIRECTORY_OPTION` is `--log-directory`.
/// Why:
///     it wins over the log directory environment variable.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const logDirectoryOption = '--log-directory';
/// ```
pub const LOG_DIRECTORY_OPTION: &str = "--log-directory";

/// How the launch command is called.
///
/// What:
///     `USAGE` is the captured usage sentence.
/// Why:
///     missing or extra positionals print it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const usage = 'usage: native:gate ...';
/// ```
pub const USAGE: &str = "usage: native:gate [--repository <path>] [--log-directory <path>] [--unit-cpu-quota <value>] [--unit-memory-max <value>] [--unit-tasks-max <count>] [--unit-io-weight <weight>] [--container-pids-limit <count>] [--container-memory <size>] <worktree name under the worktrees folder, or its full path> <label>";

/// The known options of the launch command in refusal order.
///
/// What:
///     `KNOWN_OPTIONS` holds the repository and log options followed by the six cap options.
/// Why:
///     repeated and unknown option refusals list the same flags in the same order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const knownOptions = [repositoryOption, logDirectoryOption, ...gateCapsOptionNames];
/// ```
const KNOWN_OPTIONS: [&str; 8] = [
    REPOSITORY_OPTION,
    LOG_DIRECTORY_OPTION,
    CPU_QUOTA_OPTION,
    MEMORY_MAX_OPTION,
    TASKS_MAX_OPTION,
    IO_WEIGHT_OPTION,
    CONTAINER_PIDS_LIMIT_OPTION,
    CONTAINER_MEMORY_OPTION,
];

/// The options and positionals of the launch command as clap reads them.
///
/// What:
///     `LaunchCli` owns each long option and the positional list.
/// Why:
///     clap rejects unknown options and missing values before the command runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// gateOptions({ argv, knownOptions });
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Parser)]
#[command(
    name = "native:gate",
    disable_help_flag = true,
    disable_version_flag = true
)]
pub struct LaunchCli {
    /// Checkout the worktree belongs to.
    #[arg(long = "repository", value_name = "path")]
    pub repository: Option<String>,
    /// Folder the gate log is written to.
    #[arg(long = "log-directory", value_name = "path")]
    pub log_directory: Option<String>,
    /// Unit CPU quota.
    #[arg(long = "unit-cpu-quota", value_name = "value")]
    pub unit_cpu_quota: Option<String>,
    /// Unit memory cap.
    #[arg(long = "unit-memory-max", value_name = "value")]
    pub unit_memory_max: Option<String>,
    /// Unit task cap.
    #[arg(long = "unit-tasks-max", value_name = "count")]
    pub unit_tasks_max: Option<String>,
    /// Unit disk weight.
    #[arg(long = "unit-io-weight", value_name = "weight")]
    pub unit_io_weight: Option<String>,
    /// Container process cap.
    #[arg(long = "container-pids-limit", value_name = "count")]
    pub container_pids_limit: Option<String>,
    /// Container memory cap.
    #[arg(long = "container-memory", value_name = "size")]
    pub container_memory: Option<String>,
    /// Worktree and label positionals.
    #[arg(value_name = "positional")]
    pub positionals: Vec<String>,
}

/// Convert parsed launch options into the shared gate option record.
///
/// What:
///     inserts each option that was given under its flag and copies the positionals.
/// Why:
///     the existing cap reader recognizes the same option names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// new Map(Object.entries(parsed.values))
/// ```
fn gate_options_of(cli: &LaunchCli) -> GateOptions {
    let mut values: BTreeMap<String, String> = BTreeMap::new();
    if let Some(value) = &cli.repository {
        values.insert(REPOSITORY_OPTION.to_string(), value.clone());
    }
    if let Some(value) = &cli.log_directory {
        values.insert(LOG_DIRECTORY_OPTION.to_string(), value.clone());
    }
    if let Some(value) = &cli.unit_cpu_quota {
        values.insert(CPU_QUOTA_OPTION.to_string(), value.clone());
    }
    if let Some(value) = &cli.unit_memory_max {
        values.insert(MEMORY_MAX_OPTION.to_string(), value.clone());
    }
    if let Some(value) = &cli.unit_tasks_max {
        values.insert(TASKS_MAX_OPTION.to_string(), value.clone());
    }
    if let Some(value) = &cli.unit_io_weight {
        values.insert(IO_WEIGHT_OPTION.to_string(), value.clone());
    }
    if let Some(value) = &cli.container_pids_limit {
        values.insert(CONTAINER_PIDS_LIMIT_OPTION.to_string(), value.clone());
    }
    if let Some(value) = &cli.container_memory {
        values.insert(CONTAINER_MEMORY_OPTION.to_string(), value.clone());
    }
    return GateOptions {
        values,
        positionals: cli.positionals.clone(),
    };
}

/// Parse the launch command line with clap and the shared refusals.
///
/// What:
///     refuses repeated flags,
///     parses with clap and maps parse errors to the captured gate refusal.
/// Why:
///     the command keeps the existing option and refusal contract.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// gateOptions({ argv, knownOptions });
/// ```
pub fn parse_launch_options(argv: &[String]) -> Result<LaunchCli, NativeGateError> {
    if let Some(refusal) = repeated_option_refusal(argv, &KNOWN_OPTIONS) {
        return Err(refusal);
    }
    let mut with_program: Vec<String> = vec![String::from("native:gate")];
    with_program.extend(argv.iter().cloned());
    return match LaunchCli::try_parse_from(with_program) {
        Ok(parsed) => Ok(parsed),
        Err(error) => match parse_gate_options(argv, &KNOWN_OPTIONS) {
            Err(refusal) => Err(refusal),
            Ok(_parsed) => Err(clap_refusal(&error, &KNOWN_OPTIONS)),
        },
    };
}

/// Run the launch command over an injected unit launcher.
///
/// What:
///     validates the two positionals,
///     resolves the checkout and log folder,
///     reads caps,
///     and starts one gate unit.
/// Why:
///     the CLI binary passes the shared launcher and the tests can pass a stand-in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const options = gateOptions(...);
/// await startGateUnit({ ... });
/// return 0;
/// ```
pub fn run_launch(
    argv: &[String],
    environment: &GatePathEnvironment,
    home: &str,
    working_directory: &str,
    moment: LocalMoment,
    launcher: &mut dyn UnitLauncher,
    print: &mut dyn FnMut(&str),
) -> Result<i32, NativeGateError> {
    let cli: LaunchCli = parse_launch_options(argv)?;
    let options: GateOptions = gate_options_of(&cli);
    let positionals: &[String] = options.positionals.as_slice();
    let worktree: Option<&String> = positionals.first();
    let label: Option<&String> = positionals.get(1);
    if worktree.is_none() || label.is_none() {
        return Err(NativeGateError::new(format!(
            "native:gate needs a worktree and a label. {USAGE}"
        )));
    }
    let rest: &[String] = if positionals.len() > 2 {
        &positionals[2..]
    } else {
        &[]
    };
    if !rest.is_empty() {
        return Err(NativeGateError::new(format!(
            "native:gate takes one worktree and one label, and \"{}\" is neither. {USAGE}",
            rest.join(" ")
        )));
    }
    let named_repository: Option<&str> = cli.repository.as_deref();
    let repository: String = gate_repository_of(environment, named_repository, working_directory)?;
    let named_log_directory: Option<&str> = cli.log_directory.as_deref();
    let log_directory: String = gate_log_directory_of(environment, home, named_log_directory)?;
    let caps = gate_caps_from_options(&options)?;
    let worktree_text: &str = match positionals.first() {
        Some(value) => value.as_str(),
        None => "",
    };
    let label_text: &str = match positionals.get(1) {
        Some(value) => value.as_str(),
        None => "",
    };
    let _ = start_gate_unit_with_launcher(
        StartGateUnitInput {
            repository: repository.as_str(),
            worktree: worktree_text,
            label: label_text,
            log_directory: log_directory.as_str(),
            caps: &caps,
            moment,
            print,
        },
        launcher,
    )?;
    return Ok(0);
}
