//! What:
//!  Build the arguments that follow the campaign task's scope and container limits.
//! Why:
//!  A caller forwards only the limits and passes it named,
//!  keeps the scope last for the scope parser and repeats every examine pattern in order.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { buildTaskArguments } from './task-arguments.ts';
//! ```

/// Import the flag names the campaign task reads.
use crate::container_options_constants::{
    BUILD_TIMEOUT_FLAG,
    CPUS_FLAG,
    EXAMINE_FLAG,
    MEMORY_FLAG,
    PASSES_FLAG,
    TIMEOUT_FLAG,
};

/// What:
///  The number of campaign passes a caller may request.
/// Why:
///  The task accepts only one or two passes,
///  so an enum keeps any other number out of the arguments.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Passes = 1 | 2;
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CampaignPasses {
    /// What:
    ///  One campaign pass.
    /// Why:
    ///  A one-pass campaign runs the mutants once.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// 1
    /// ```
    One,
    /// What:
    ///  Two campaign passes.
    /// Why:
    ///  A two-pass campaign repeats the test suite with a second set.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// 2
    /// ```
    Two,
}

/// What:
///  Helpers that render the pass count as its flag text.
/// Why:
///  The forwarded value is the single digit one or two.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// String(passes);
/// ```
impl CampaignPasses {
    /// What:
    ///  Returns the digit text of this pass count.
    /// Why:
    ///  The task option carries the number as text.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// return passes === 1 ? '1' : '2';
    /// ```
    pub fn as_str(self) -> &'static str {
        match self {
            CampaignPasses::One => return "1",
            CampaignPasses::Two => return "2",
        }
    }
}

/// What:
///  `TaskArgumentsInput` holds the options one file's campaign task receives.
/// Why:
///  Optional limits and passes stay absent until a caller names them,
///  and every examine pattern appears in order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Input = {
///   readonly scopeFlag: string;
///   readonly scope: string;
///   readonly timeoutSeconds: number;
///   readonly buildTimeoutSeconds?: number;
///   readonly examine?: readonly string[];
///   readonly memory?: string;
///   readonly cpus?: string;
///   readonly passes?: 1 | 2;
/// };
/// ```
#[derive(Debug, Clone, Copy)]
pub struct TaskArgumentsInput<'text> {
    /// What:
    ///  `scope_flag: &str` is the flag repeated once per source-file scope.
    ///  Its sibling `String` would own a caller-owned flag name.
    /// Why:
    ///  The caller chooses the scope flag its task accepts.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readonly scopeFlag: string;
    /// ```
    pub scope_flag: &'text str,
    /// What:
    ///  `scope: &str` is the file scope with its prefix already applied.
    ///  Its sibling `String` would own a path the caller keeps.
    /// Why:
    ///  The scope follows its flag in the task arguments.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readonly scope: string;
    /// ```
    pub scope: &'text str,
    /// What:
    ///  `timeout_seconds: u64` is the per-mutant test timeout in seconds.
    ///  Its siblings `u32` and `i32` are narrower or signed timeout counts.
    /// Why:
    ///  The value is forwarded unchanged as decimal seconds.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readonly timeoutSeconds: number;
    /// ```
    pub timeout_seconds: u64,
    /// What:
    ///  `build_timeout_seconds: Option<u64>` is the per-mutant build timeout,
    ///  when the caller names one.
    ///  Its sibling `u64` would force a default the task already owns.
    /// Why:
    ///  The task's own default applies when the option is absent.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readonly buildTimeoutSeconds?: number;
    /// ```
    pub build_timeout_seconds: Option<u64>,
    /// What:
    ///  `examine: &[String]` holds every mutant-name pattern in order.
    ///  Its sibling `Vec<String>` would take ownership from the caller.
    /// Why:
    ///  Each pattern becomes one repeated examine flag and value.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readonly examine: readonly string[];
    /// ```
    pub examine: &'text [String],
    /// What:
    ///  `memory: Option<&str>` is the container memory limit,
    ///  when the caller names one.
    ///  Its sibling `&str` would give the absent case no distinct value.
    /// Why:
    ///  The task applies its own default when memory is absent.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readonly memory?: string;
    /// ```
    pub memory: Option<&'text str>,
    /// What:
    ///  `cpus: Option<&str>` is the container CPU count,
    ///  when the caller names one.
    ///  Its sibling `&str` would give the absent case no distinct value.
    /// Why:
    ///  The task applies its own default when CPUs are absent.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readonly cpus?: string;
    /// ```
    pub cpus: Option<&'text str>,
    /// What:
    ///  `passes: Option<CampaignPasses>` is the pass count,
    ///  when the caller names one.
    /// Why:
    ///  The passes flag is forwarded last only when requested.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readonly passes?: 1 | 2;
    /// ```
    pub passes: Option<CampaignPasses>,
}

/// What:
///  `build_task_arguments` builds the arguments following the task's command line separator.
/// Why:
///  The timeout and limits forward unchanged,
///  patterns stay before limits and the scope stays for the scope parser.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function buildTaskArguments(input: Input): readonly string[];
/// ```
pub fn build_task_arguments(input: &TaskArgumentsInput<'_>) -> Vec<String> {
    let mut arguments: Vec<String> = Vec::<String>::new();
    arguments.push(TIMEOUT_FLAG.to_string());
    arguments.push(input.timeout_seconds.to_string());
    if let Some(seconds) = input.build_timeout_seconds {
        arguments.push(BUILD_TIMEOUT_FLAG.to_string());
        arguments.push(seconds.to_string());
    }
    for pattern in input.examine {
        arguments.push(EXAMINE_FLAG.to_string());
        arguments.push(pattern.clone());
    }
    arguments.push(input.scope_flag.to_string());
    arguments.push(input.scope.to_string());
    if let Some(memory) = input.memory {
        arguments.push(MEMORY_FLAG.to_string());
        arguments.push(memory.to_string());
    }
    if let Some(cpus) = input.cpus {
        arguments.push(CPUS_FLAG.to_string());
        arguments.push(cpus.to_string());
    }
    if let Some(passes) = input.passes {
        arguments.push(PASSES_FLAG.to_string());
        arguments.push(passes.as_str().to_string());
    }
    return arguments;
}

/// Sidecar unit controls for this module.
#[cfg(test)]
#[path = "container_options_task_arguments_tests.rs"]
mod tests;
