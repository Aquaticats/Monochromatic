//! What:
//!  Build the systemd-run arguments that start one capped transient user unit.
//! Why:
//!  The arguments go to systemd-run as an array,
//!  and expansion stays off so dollar forms in the body reach the unit unchanged.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { buildSystemdRunArguments } from './systemd-run-arguments.ts';
//! ```

/// Import the shell name and unit disk weight.
use crate::container_options_constants::{
    SHELL_PROGRAM,
    UNIT_IO_WEIGHT,
};

/// What:
///  `SystemdRunArgumentsInput` holds the unit name,
///  bounds,
///  directory,
///  environment and body of one transient unit.
/// Why:
///  The builder takes typed values instead of a positional list,
///  so a caller cannot swap a bound with the working directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Input = {
///   readonly unit: string;
///   readonly memoryMax: string;
///   readonly cpuQuota: string;
///   readonly tasksMax: number;
///   readonly workingDirectory: string;
///   readonly environment: readonly string[];
///   readonly body: string;
/// };
/// ```
#[derive(Debug, Clone, Copy)]
pub struct SystemdRunArgumentsInput<'text> {
    /// What:
    ///  `unit: &str` is the unit name without the `.service` suffix.
    ///  Its sibling `String` would take ownership of a caller-owned name.
    /// Why:
    ///  The transient unit name appears in the unit option.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readonly unit: string;
    /// ```
    pub unit: &'text str,
    /// What:
    ///  `memory_max: &str` is the systemd MemoryMax property value.
    ///  Its sibling `String` would take ownership of a formatted bound.
    /// Why:
    ///  The unit holds the whole campaign process tree under this memory cap.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readonly memoryMax: string;
    /// ```
    pub memory_max: &'text str,
    /// What:
    ///  `cpu_quota: &str` is the systemd CPUQuota property value.
    ///  Its sibling `String` would take ownership of a formatted percentage.
    /// Why:
    ///  The unit holds the whole campaign process tree under this CPU cap.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readonly cpuQuota: string;
    /// ```
    pub cpu_quota: &'text str,
    /// What:
    ///  `tasks_max: u64` is the systemd TasksMax value.
    ///  Its siblings `u32` and `usize` are narrower or index-sized task counts.
    /// Why:
    ///  The limit counts threads and processes of the unit.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readonly tasksMax: number;
    /// ```
    pub tasks_max: u64,
    /// What:
    ///  `working_directory: &str` is the directory the unit starts in.
    ///  Its sibling `String` would take ownership of a caller-owned path.
    /// Why:
    ///  The unit option sets the working directory explicitly.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readonly workingDirectory: string;
    /// ```
    pub working_directory: &'text str,
    /// What:
    ///  `environment: &[String]` holds `NAME=value` entries in the order given.
    ///  Its sibling `Vec<String>` would take ownership from the caller.
    /// Why:
    ///  Every entry becomes one setenv option.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readonly environment: readonly string[];
    /// ```
    pub environment: &'text [String],
    /// What:
    ///  `body: &str` is the shell program the unit runs.
    ///  Its sibling `String` would take ownership of a caller-built script.
    /// Why:
    ///  The body becomes the final argument after the shell and negative c.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readonly body: string;
    /// ```
    pub body: &'text str,
}

/// What:
///  `build_systemd_run_arguments` builds the arguments after the systemd-run program name.
/// Why:
///  The unit runs a capped,
///  collected user unit with expansion off and the body as one untouched argument.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function buildSystemdRunArguments(input: Input): readonly string[];
/// ```
pub fn build_systemd_run_arguments(input: &SystemdRunArgumentsInput<'_>) -> Vec<String> {
    let mut arguments: Vec<String> = Vec::<String>::new();
    arguments.push("--user".to_string());
    arguments.push(format!("--unit={}", input.unit));
    arguments.push("--collect".to_string());
    arguments.push("--expand-environment=no".to_string());
    arguments.push(format!("--property=MemoryMax={}", input.memory_max));
    arguments.push(format!("--property=CPUQuota={}", input.cpu_quota));
    arguments.push(format!("--property=TasksMax={}", input.tasks_max));
    arguments.push(format!("--property=IOWeight={UNIT_IO_WEIGHT}"));
    arguments.push(format!("--working-directory={}", input.working_directory));
    for entry in input.environment {
        arguments.push(format!("--setenv={entry}"));
    }
    arguments.push(SHELL_PROGRAM.to_string());
    arguments.push("-c".to_string());
    arguments.push(input.body.to_string());
    return arguments;
}

/// Sidecar unit controls for this module.
#[cfg(test)]
#[path = "container_options_systemd_run_tests.rs"]
mod tests;
