//! What:
//!  The request record,
//!  internal options record,
//!  failure type and refused-start sentence
//!  of one bounded program run.
//! Why:
//!  Keeping these declarations beside the runner leaves each file inside the code-line budget,
//!  while callers still reach every name through `gate_child_bounded_process`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // type Request = ...; interface Options { ... }; type Failure = ...;
//! ```

/// Import the ordered environment map.
use std::collections::BTreeMap;
/// Import input/output error and byte reading for the captured streams.
use std::io;
/// Import the path type of the working directory.
use std::path::PathBuf;

/// Everything one bounded program run needs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// interface Request { program: string; args: string[]; environment?: Record<string,string>; workingDirectory?: string; capture: boolean; captureLimitBytes: number; deadlineMilliseconds: number }
/// ```
pub struct GateChildBoundedRequest {
    /// The program found through the search path or given by path.
    pub program: String,
    /// Its complete argument array.
    pub args: Vec<String>,
    /// Its explicit environment,
    /// or the inherited environment when absent.
    pub environment: Option<BTreeMap<String, String>>,
    /// Where it runs,
    /// or the current directory when absent.
    pub working_directory: Option<PathBuf>,
    /// Whether to capture both output streams instead of inheriting them.
    pub capture: bool,
    /// Largest bytes one captured stream may hold.
    pub capture_limit_bytes: usize,
    /// How long the program may run before its process group is stopped.
    pub deadline_milliseconds: u64,
}

/// Everything one bounded run needs,
/// with an optional deadline for the shared base-image and profile runners.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// interface Options { program; args; environment?; workingDirectory?; capture; captureLimitBytes; deadlineMilliseconds? }
/// ```
pub(crate) struct BoundedProgramOptions {
    /// The program found through the search path or given by path.
    pub program: String,
    /// Its complete argument array.
    pub args: Vec<String>,
    /// Its explicit environment,
    /// or the inherited environment when absent.
    pub environment: Option<BTreeMap<String, String>>,
    /// Where it runs,
    /// or the current directory when absent.
    pub working_directory: Option<PathBuf>,
    /// Whether to capture both output streams instead of inheriting them.
    pub capture: bool,
    /// Largest bytes one captured stream may hold.
    pub capture_limit_bytes: usize,
    /// How long the program may run before its process group is stopped.
    pub deadline_milliseconds: Option<u64>,
}

/// Why a bounded program did not give a normal outcome.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Failure = { kind: 'stopped-at-deadline' } | { kind: 'overflow'; streamName: string; stdout: string; stderr: string } | { kind: 'refused'; message: string };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum GateChildBoundedError {
    /// The deadline stopped the program and its process group.
    TimedOut {
        /// The bound the caller gave.
        deadline_milliseconds: u64,
    },
    /// One captured stream passed its byte limit.
    Overflow {
        /// The byte limit of one stream.
        limit_bytes: usize,
        /// The name of the stream that passed the limit.
        stream_name: &'static str,
        /// The captured standard output before the overflow.
        stdout: String,
        /// The captured standard error before the overflow.
        stderr: String,
    },
    /// The program could not start or its output could not be read.
    Refused {
        /// The sentence naming the refused start or read.
        message: String,
    },
}

/// The sentence a refused start reports in the command runner's shape.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// `spawn ${program} ${error.code ?? error.message}`;
/// ```
pub fn spawn_problem_text(
    program: &str,
    error: &io::Error,
) -> String {
    let code: &str = match error.raw_os_error() {
        Some(2) => "ENOENT",
        Some(13) => "EACCES",
        Some(11) => "EAGAIN",
        _ => "",
    };
    if !code.is_empty() {
        return format!("spawn {program} {code}");
    }
    return format!("spawn {program}: {error}");
}
