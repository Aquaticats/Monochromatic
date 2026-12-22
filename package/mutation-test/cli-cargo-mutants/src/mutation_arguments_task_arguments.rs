//! What:
//!  Builds the command-line arguments that follow `--` on a campaign task.
//! Why:
//!  The launcher forwards parsed options to the scoped task,
//!  and the order of those arguments is part of the captured behavior.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { buildTaskArguments } from './task-arguments.ts';
//! ```

/// Import the option flags in their forwarded order.
use crate::mutation_arguments_constants::{
    BUILD_TIMEOUT_FLAG,
    CPUS_FLAG,
    EXAMINE_FLAG,
    MEMORY_FLAG,
    PASSES_FLAG,
    TIMEOUT_FLAG,
};
/// Import the typed one-or-two pass value.
use crate::mutation_arguments_passes::Passes;

/// What:
///  Everything the task argument builder reads from one parsed file plan.
///  Optional values are `Option` because the task's own defaults apply when absent;
///  `examine` is an owned `Vec<String>` (siblings `&[String]` and `&[&str]`).
/// Why:
///  Passing one typed request keeps flags and values from drifting apart.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TaskArgumentRequest = {
///   scopeFlag: string;
///   scope: string;
///   timeoutSeconds: number;
///   buildTimeoutSeconds?: number;
///   examine: readonly string[];
///   memory?: string;
///   cpus?: string;
///   passes?: 1 | 2;
/// };
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TaskArgumentRequest {
    /// Flag the task takes once per source-file scope.
    pub scope_flag: String,
    /// File scope with the scope prefix already applied.
    pub scope: String,
    /// Per-mutant test timeout in seconds.
    pub timeout_seconds: u64,
    /// Per-mutant build timeout,
    /// or absent for the task's default.
    pub build_timeout_seconds: Option<u64>,
    /// Mutant-name patterns,
    /// one flag and value per entry.
    pub examine: Vec<String>,
    /// Container memory limit,
    /// or absent for the task's default.
    pub memory: Option<String>,
    /// Container CPU count,
    /// or absent for the task's default.
    pub cpus: Option<String>,
    /// Number of passes,
    /// or absent for the task's default.
    pub passes: Option<Passes>,
}

/// What:
///  Build the arguments following `--` on the campaign task command line.
/// Why:
///  The timeout comes first,
///  then the optional build timeout and patterns,
///  then the scope and container limits,
///  with passes last.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// buildTaskArguments({ scopeFlag: '--file', scope: 'src/a.rs', timeoutSeconds: 900 });
/// ```
pub fn build_task_arguments(request: &TaskArgumentRequest) -> Vec<String> {
    let mut arguments: Vec<String> = Vec::new();
    arguments.push(String::from(TIMEOUT_FLAG));
    arguments.push(request.timeout_seconds.to_string());
    // What: Append the build timeout only when the caller named one.
    // Why: Absence lets the task's own build timeout default apply.
    if let Some(build_timeout) = request.build_timeout_seconds {
        arguments.push(String::from(BUILD_TIMEOUT_FLAG));
        arguments.push(build_timeout.to_string());
    }
    for pattern in &request.examine {
        arguments.push(String::from(EXAMINE_FLAG));
        // What: `.clone()` copies the pattern text into the output list.
        // Why: The request stays usable after the arguments are built.
        arguments.push(pattern.clone());
    }
    arguments.push(request.scope_flag.clone());
    arguments.push(request.scope.clone());
    // What: Match the optional memory limit to forward it after the scope.
    // Why: The scoped task reads the file first and container limits afterwards.
    if let Some(memory) = &request.memory {
        arguments.push(String::from(MEMORY_FLAG));
        arguments.push(memory.clone());
    }
    // What: Match the optional CPU count to forward it after memory.
    // Why: Both limits appear in the order memory then CPUs.
    if let Some(cpus) = &request.cpus {
        arguments.push(String::from(CPUS_FLAG));
        arguments.push(cpus.clone());
    }
    // What: Match the optional pass count to append it last.
    // Why: The fixture and task parser expect passes after the container limits.
    if let Some(passes) = request.passes {
        arguments.push(String::from(PASSES_FLAG));
        arguments.push(String::from(passes.as_text()));
    }
    return arguments;
}
