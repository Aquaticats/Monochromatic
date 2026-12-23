//! What:
//!  The request and outcome records of one base-image command,
//!  and how an outcome spells its status and signal words.
//! Why:
//!  Keeping these records beside the command runner leaves each file inside the code-line budget,
//!  while callers still reach both records through `base_image_command_process`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // type CommandRequest = ...; type CommandOutcome = ...; function signalName(n) { ... }
//! ```

/// Import ordered maps for an injected environment.
use std::collections::BTreeMap;
/// Import the duration of an optional deadline.
use std::time::Duration;

/// What:
///  `CommandRequest` holds one complete command and its execution options.
///  Its siblings are a tuple (would hide which slice is arguments)
///  and owned strings (would force every caller to clone).
/// Why:
///  every base image query passes program,
///  arguments,
///  capture mode,
///  environment and optional deadline as one record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type CommandRequest = {
///   command: string;
///   args: readonly string[];
///   capture: boolean;
///   allowFailure: boolean;
///   env?: NodeJS.ProcessEnv;
///   deadlineMilliseconds?: number;
/// };
/// ```
#[derive(Debug, Clone, Copy)]
pub struct CommandRequest<'request> {
    /// Executable to start.
    pub program: &'request str,
    /// Complete argument array passed without a shell.
    pub args: &'request [String],
    /// Whether both output streams are captured for the caller.
    pub capture: bool,
    /// Whether a nonzero exit is evidence rather than a refusal.
    pub allow_failure: bool,
    /// Explicit child environment,
    /// or nothing to inherit this process's environment.
    pub environment: Option<&'request BTreeMap<String, String>>,
    /// How long the command may run before its tree is stopped,
    /// or nothing for no bound.
    pub deadline: Option<Duration>,
}

/// What:
///  `CommandOutcome` is how one command ended and what it printed.
///  Its siblings are `std::process::Output` (has no TypeScript signal name)
///  and a result-only record (would lose the status a caller inspects).
/// Why:
///  callers inspect zero and nonzero statuses and print the two captured streams.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type CommandOutcome = { status?: number; signal?: string; stdout: string; stderr: string };
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CommandOutcome {
    /// Exit code when the child exited by itself.
    pub status: Option<i32>,
    /// Signal name such as `SIGKILL` when a signal ended the child.
    pub signal: Option<String>,
    /// Captured standard output text,
    /// empty when output was inherited.
    pub stdout: String,
    /// Captured standard error text,
    /// empty when output was inherited.
    pub stderr: String,
}

/// What:
///  `CommandOutcome` renders its status and signal words.
/// Why:
///  refusal sentences spell absent values as `none` exactly as the TypeScript does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// String(outcome.status ?? 'none'); outcome.signal ?? 'none';
/// ```
impl CommandOutcome {
    /// What:
    ///  Returns the exit status text or `none`.
    /// Why:
    ///  a signalled or unstarted child has no status number.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// String(outcome.status ?? 'none')
    /// ```
    pub fn status_text(&self) -> String {
        // What: `match` extracts the optional code or uses the captured word.
        // Why:  Refusal messages quote the exact text.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return String(this.status ?? 'none');
        // ```
        return match self.status {
            Some(code) => code.to_string(),
            None => String::from("none"),
        };
    }

    /// What:
    ///  Returns the signal name or `none`.
    /// Why:
    ///  a child that exited by itself has no signal name.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// outcome.signal ?? 'none'
    /// ```
    pub fn signal_text(&self) -> String {
        // What: `match` borrows the optional signal name or uses the captured word.
        // Why:  Refusal messages quote the exact text.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return this.signal ?? 'none';
        // ```
        return match self.signal.as_deref() {
            Some(name) => name.to_owned(),
            None => String::from("none"),
        };
    }
}

/// What:
///  Maps a Unix signal number to the name Node reports.
/// Why:
///  the TypeScript's `signalCode` is a name such as `SIGTERM`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// child.signalCode // 'SIGTERM'
/// ```
pub(super) fn signal_name(number: i32) -> String {
    // What: `match` maps the common signals and falls back to the number.
    // Why:  the named signals are what a stopped child reports.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return SIGNAL_NAMES[number] ?? `SIG${number}`;
    // ```
    return match number {
        1 => String::from("SIGHUP"),
        2 => String::from("SIGINT"),
        3 => String::from("SIGQUIT"),
        6 => String::from("SIGABRT"),
        9 => String::from("SIGKILL"),
        13 => String::from("SIGPIPE"),
        15 => String::from("SIGTERM"),
        other => format!("SIG{other}"),
    };
}
