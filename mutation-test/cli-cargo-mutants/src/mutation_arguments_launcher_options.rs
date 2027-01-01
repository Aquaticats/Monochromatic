//! What:
//!  The validated launcher options record and the failure type of its parser.
//! Why:
//!  Callers receive one typed value with every default and environment fallback applied,
//!  and fixture tests compare its JSON shape with the captured TypeScript object.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import type { Environment, LauncherOptions } from './options.ts';
//! ```

/// Import the shared tooling error used for rejected options.
use crate::mutation_arguments_error::CargoMutantsToolingError;
/// Import the typed pass count stored in the options record.
use crate::mutation_arguments_passes::Passes;
/// Import `BTreeMap` for the injected environment,
/// a sorted map from variable names to values.
/// Its sibling `HashMap` has no stable iteration order,
/// which the fixture comparison does not need.
/// Why:
///  The parser takes the environment as an input and never reads the process environment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Environment = NodeJS.ProcessEnv;
/// ```
use serde::Serialize;
/// Import ordered maps for the injected process environment.
use std::collections::BTreeMap;
/// Import formatting for the parser error.
use std::fmt;

/// What:
///  Process environment variables as the launcher sees them.
///  A map is used rather than reading the process environment because tests inject exact values.
/// Why:
///  Option fallbacks read `MUT_ROOT`,
///  `GATE_SLOT_COUNT`,
///  `GATE_SLOT_DIRECTORY` and `PATH` from this map only.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Environment = NodeJS.ProcessEnv;
/// ```
pub type Environment = BTreeMap<String, String>;

/// What:
///  Everything one launch needs,
///  with every default and environment fallback already applied.
///  Optional fields are `Option` because their absence means the task's default applies;
///  counts are `u64` because they are positive whole numbers.
/// Why:
///  The result feeds the unit planner and image checks without rereading arguments.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type LauncherOptions = {
///   readonly label: string; readonly files: readonly string[];
///   readonly task: string; readonly tagEnvironmentVariable: string;
///   readonly imageRepository: string; readonly fromTag?: string;
///   readonly tagTemplate: string; readonly extraEnvironment: readonly string[];
///   readonly scopePrefix: string; readonly scopeFlag: string;
///   readonly root: string; readonly logDirectory: string;
///   readonly temporaryDirectory: string; readonly unitPrefix: string;
///   readonly logPrefix: string; readonly gateSlotPath: string;
///   readonly gateSlotArguments: readonly string[];
///   readonly unitMemoryMax: string; readonly unitCpuQuota: string;
///   readonly unitTasksMax: number; readonly timeoutSeconds: number;
///   readonly buildTimeoutSeconds?: number; readonly examine: readonly string[];
///   readonly attempts: number; readonly retryMarker: string;
///   readonly memory?: string; readonly cpus?: string; readonly passes?: 1 | 2;
///   readonly home: string; readonly path?: string;
/// };
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LauncherOptions {
    /// Campaign label naming unit and log files.
    pub label: String,
    /// Files whose campaigns start,
    /// in argument order.
    pub files: Vec<String>,
    /// Pants target that runs one file's campaign.
    pub task: String,
    /// Environment variable the task reads its image tag from.
    pub tag_environment_variable: String,
    /// Repository part of `<repository>:<tag>`.
    pub image_repository: String,
    /// Gate tag every unit tag is made from,
    /// or absent when unit tags must already exist.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub from_tag: Option<String>,
    /// Template building each unit's tag from label and index.
    pub tag_template: String,
    /// Extra `NAME=value` entries given to every unit.
    pub extra_environment: Vec<String>,
    /// Prefix prepended to each file to form its scope.
    pub scope_prefix: String,
    /// Flag that takes one file scope.
    pub scope_flag: String,
    /// Working tree the units start in.
    pub root: String,
    /// Directory receiving attempt logs.
    pub log_directory: String,
    /// `TMPDIR` of each unit.
    pub temporary_directory: String,
    /// Prefix of every systemd unit name.
    pub unit_prefix: String,
    /// Prefix of every log file name.
    pub log_prefix: String,
    /// Path of the gate-slot limiter script.
    pub gate_slot_path: String,
    /// Extra arguments forwarded to the limiter.
    pub gate_slot_arguments: Vec<String>,
    /// Systemd `MemoryMax` of each unit.
    pub unit_memory_max: String,
    /// Systemd `CPUQuota` of each unit.
    pub unit_cpu_quota: String,
    /// Systemd `TasksMax` of each unit.
    pub unit_tasks_max: u64,
    /// Per-mutant test timeout in seconds.
    pub timeout_seconds: u64,
    /// Per-mutant build timeout,
    /// or absent for the task default.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub build_timeout_seconds: Option<u64>,
    /// Mutant-name patterns forwarded to every unit.
    pub examine: Vec<String>,
    /// Runs per file while the baseline fails.
    pub attempts: u64,
    /// Log text that requests a rerun.
    pub retry_marker: String,
    /// Container memory limit,
    /// or absent for the task default.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub memory: Option<String>,
    /// Container CPU count,
    /// or absent for the task default.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cpus: Option<String>,
    /// One or two passes,
    /// or absent for the task default.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub passes: Option<Passes>,
    /// Current user's home directory,
    /// base of default locations.
    pub home: String,
    /// Launcher `PATH` forwarded to every unit,
    /// or absent when the launcher has none.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub path: Option<String>,
}

/// What:
///  Inputs of the launcher option parser.
///  `argv` is a borrowed slice (`&[String]`,
///  sibling of owned `Vec<String>`);
///  the environment and path strings are borrowed `&str` values.
/// Why:
///  Passing every environment value in keeps parsing pure and lets tests vary the working directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type LauncherParseInput = {
///   argv: readonly string[];
///   environment: Environment;
///   home: string;
///   packageDirectory: string;
/// };
/// ```
#[derive(Debug, Clone, Copy)]
pub struct LauncherParseInput<'a> {
    /// Command-line arguments after the script path.
    pub argv: &'a [String],
    /// Process environment visible to the launcher.
    pub environment: &'a Environment,
    /// Current user's home directory.
    pub home: &'a str,
    /// This package's directory,
    /// used for default root and limiter paths.
    pub package_directory: &'a str,
    /// Directory relative paths resolve against.
    pub working_directory: &'a str,
}

/// What:
///  A rejected launcher command line:
///  either a tooling error with the captured message or a clap parser rejection.
/// Why:
///  `clap` rejects unknown options and missing values itself,
///  while valid options that fail validation carry `CargoMutantsToolingError`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type LauncherOptionsError =
///   | { kind: 'tooling_error'; error: CargoMutantsToolingError }
///   | { kind: 'parser_error'; name: 'TypeError'; message: string };
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LauncherOptionsError {
    /// A known option had a missing or malformed value.
    Tooling(/** The tooling refusal with its captured sentence. */ CargoMutantsToolingError),
    /// The command-line parser refused an unknown or incomplete option.
    Parser {
        /// Rendered parser explanation.
        message: String,
    },
}

/// What:
///  Helpers reading the error classification and message.
/// Why:
///  Fixture rows distinguish tooling errors from parser errors without matching a concrete library type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// error.name; error.message;
/// ```
impl LauncherOptionsError {
    /// The fixture kind string of this rejection.
    pub fn kind(&self) -> &'static str {
        return match self {
            LauncherOptionsError::Tooling(_) => "tooling_error",
            LauncherOptionsError::Parser {
                ..
            } => "parser_error",
        };
    }

    /// The error class name recorded in the fixture.
    pub fn name(&self) -> &'static str {
        return match self {
            LauncherOptionsError::Tooling(_) => "CargoMutantsToolingError",
            LauncherOptionsError::Parser {
                ..
            } => "TypeError",
        };
    }

    /// The explanatory message of this rejection.
    pub fn message(&self) -> &str {
        return match self {
            LauncherOptionsError::Tooling(error) => error.message(),
            LauncherOptionsError::Parser {
                message,
            } => message.as_str(),
        };
    }
}

/// Convert a tooling error into the parser's error enum for `?` propagation.
impl From<CargoMutantsToolingError> for LauncherOptionsError {
    /// Wrap the tooling error in the tooling variant.
    fn from(error: CargoMutantsToolingError) -> Self {
        return LauncherOptionsError::Tooling(error);
    }
}

/// Render the rejection message through the standard display trait.
impl fmt::Display for LauncherOptionsError {
    /// Write the same explanation as the captured error.
    fn fmt(
        &self,
        formatter: &mut fmt::Formatter<'_>,
    ) -> fmt::Result {
        return formatter.write_str(self.message());
    }
}

/// The standard error trait lets callers use `?` and print the rejection.
impl std::error::Error for LauncherOptionsError {}
