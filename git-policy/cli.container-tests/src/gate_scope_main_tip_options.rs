//! Clap option table and refusal mapping for the main tip command.
//!
//! What:
//!  Declares the main tip long options and converts clap's parse into the shared gate options record.
//! Why:
//!  Main tip keeps the captured option wording while clap parses its flags.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // gateOptions({ argv, knownOptions });
//! ```

/// Import the cap option names.
///
/// What:
///     the six cap flags name every cap override.
/// Why:
///     main tip's known option list includes every one of them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { gateCapsOptionNames } from './native-gate-arguments.ts';
/// ```
use crate::gate_scope_arguments::{
    CONTAINER_MEMORY_OPTION,
    CONTAINER_PIDS_LIMIT_OPTION,
    CPU_QUOTA_OPTION,
    IO_WEIGHT_OPTION,
    MEMORY_MAX_OPTION,
    TASKS_MAX_OPTION,
};
/// Import the clap refusal helpers.
///
/// What:
///     `clap_refusal` and `repeated_option_refusal` keep the captured refusal wording.
/// Why:
///     main tip refuses repeated,
///     unknown and missing options as the TypeScript command did.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { gateOptions } from './native-gate-arguments.ts';
/// ```
use crate::gate_scope_cli_options::{
    clap_refusal,
    repeated_option_refusal,
};
/// Import the shared parsed option record.
///
/// What:
///     `GateOptions` holds option values and positionals.
/// Why:
///     the clap options convert into the existing option record.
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
///     a bad command line returns this type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { NativeGateError } from './native-gate-error.ts';
/// ```
use crate::gate_verdict_error::NativeGateError;
/// Import clap's parser derive.
///
/// What:
///     `Parser` derives the main tip option grammar from the struct fields.
/// Why:
///     the command flags are parsed by clap.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { parseArgs } from 'node:util';
/// ```
use clap::Parser;
/// Import the ordered map used to build gate options.
///
/// What:
///     `BTreeMap` is Rust's ordered map;
///     its `HashMap` sibling has no stable order.
/// Why:
///     the existing cap reader takes a `BTreeMap` of option values.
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

/// Option that names the worktree the gate runs in.
///
/// What:
///     `WORKTREE_OPTION` is `--worktree`.
/// Why:
///     it wins over the worktree environment variable and default.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const worktreeOption = '--worktree';
/// ```
pub const WORKTREE_OPTION: &str = "--worktree";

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

/// Main tip's known options in refusal order.
///
/// What:
///     `KNOWN_OPTIONS` holds repository,
///     worktree and log options followed by the cap options.
/// Why:
///     refusals list the same flags in the same order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const knownOptions = [repositoryOption, worktreeOption, logDirectoryOption, ...gateCapsOptionNames];
/// ```
const KNOWN_OPTIONS: [&str; 9] = [
    REPOSITORY_OPTION,
    WORKTREE_OPTION,
    LOG_DIRECTORY_OPTION,
    CPU_QUOTA_OPTION,
    MEMORY_MAX_OPTION,
    TASKS_MAX_OPTION,
    IO_WEIGHT_OPTION,
    CONTAINER_PIDS_LIMIT_OPTION,
    CONTAINER_MEMORY_OPTION,
];

/// The options and positionals of main tip as clap reads them.
///
/// What:
///     `MainTipCli` owns each long option and the positional list.
/// Why:
///     clap parses the flags and the command refuses any positional itself.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// gateOptions({ argv, knownOptions });
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Parser)]
#[command(
    name = "native:gate:main-tip",
    disable_help_flag = true,
    disable_version_flag = true
)]
pub struct MainTipCli {
    /// Checkout the worktree belongs to.
    #[arg(long = "repository", value_name = "path")]
    pub repository: Option<String>,
    /// Worktree the gate runs in.
    #[arg(long = "worktree", value_name = "name")]
    pub worktree: Option<String>,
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
    /// Any positional words,
    /// which the command refuses.
    #[arg(value_name = "positional")]
    pub positionals: Vec<String>,
}

/// Convert parsed main tip options into the shared gate option record.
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
pub fn gate_options_of(cli: &MainTipCli) -> GateOptions {
    let mut values: BTreeMap<String, String> = BTreeMap::new();
    if let Some(value) = &cli.repository {
        values.insert(REPOSITORY_OPTION.to_string(), value.clone());
    }
    if let Some(value) = &cli.worktree {
        values.insert(WORKTREE_OPTION.to_string(), value.clone());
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

/// Parse the main tip command line with clap and the shared refusals.
///
/// What:
///     refuses repeated flags,
///     parses with clap and maps parse errors to the captured refusal.
/// Why:
///     the command keeps the existing option contract.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// gateOptions({ argv, knownOptions });
/// ```
pub fn parse_main_tip_options(argv: &[String]) -> Result<MainTipCli, NativeGateError> {
    if let Some(refusal) = repeated_option_refusal(argv, &KNOWN_OPTIONS) {
        return Err(refusal);
    }
    let mut with_program: Vec<String> = vec![String::from("native:gate:main-tip")];
    with_program.extend(argv.iter().cloned());
    return match MainTipCli::try_parse_from(with_program) {
        Ok(parsed) => Ok(parsed),
        Err(error) => match parse_gate_options(argv, &KNOWN_OPTIONS) {
            Err(refusal) => Err(refusal),
            Ok(_parsed) => Err(clap_refusal(&error, &KNOWN_OPTIONS)),
        },
    };
}
