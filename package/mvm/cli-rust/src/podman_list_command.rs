//! What:
//!     Runs one Podman container-listing command with today's words,
//!     environment and deadline.
//! Why:
//!     One listing is one `podman ps --all --filter label=mvm=true --format json` call with the same limit,
//!     stream capture and command variable today's program uses.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/mvm/cli/src/backend/podman/runner.ts, config.ts and lifecycle.ts
//! ```

/// Import the JSON value type that parses the Podman command variable.
/// What:
///     `Value` is one JSON value of any shape.
///     Its sibling is a typed `Vec<String>`,
/// which refuses every other shape with its own error message.
/// Why:
///     Today's parser accepts only a JSON array of non-empty strings and hands every other value to today's refusal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: JSON.parse(text).
/// ```
use serde_json::Value;

/// Import the environment reader for the podman command.
/// What:
///     `std::env::var` reads one variable's text value.
///     Its sibling `var_os` reads a value that need not be UTF-8 text.
/// Why:
///     The command comes from the same variable today's program reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: process.env.
/// ```
use std::env;

/// Import the standard-input kind.
/// What:
///     `Stdio::null` gives a child an empty standard input.
///     Its sibling `Stdio::piped` opens a pipe,
/// which `output` sets for both output streams itself.
/// Why:
///     Podman is asked with no standard input.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: spawn(..., { stdio: ['ignore', 'pipe', 'pipe'] }).
/// ```
use std::process::Stdio;

/// Import the span type that names the listing ceiling.
/// What:
///     `Duration` is a length of time.
///     Its sibling `Instant` is a moment on the clock.
/// Why:
///     One listing may run at most today's sixty seconds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: AbortSignal.timeout(60_000).
/// ```
use std::time::Duration;

/// Import the process builder that can be given up at a deadline.
/// What:
///     tokio's `Command` starts a program whose `output` is awaited.
///     Its sibling `std::process::Command` blocks until the program ends and knows no deadline.
/// Why:
///     Linux,
/// macOS and Windows give this one call the same meaning.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawn } from 'node:child_process';
/// ```
use tokio::process::Command;

/// Environment variable naming the command that runs Podman,
/// as a JSON array of non-empty strings.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PODMAN_COMMAND_ENV = 'MVM_PODMAN_COMMAND';
/// ```
const PODMAN_COMMAND_ENV: &str = "MVM_PODMAN_COMMAND";

/// Longest one Podman listing may take before mvm kills it,
/// copied from `LIST_TIMEOUT_MS` in `package/mvm/cli/src/backend/podman/lifecycle.ts:55`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LIST_TIMEOUT_MS = 60_000;
/// ```
const LIST_TIMEOUT_MS: u64 = 60_000;

/// What one run of the Podman command answered.
/// What:
///     `PodmanAnswer` holds the exit status when Podman ended by itself and both streams.
///     Its sibling is the TypeScript `PodmanAnswer` type,
/// which also carries a signal name and deadline flag the listing never reads.
/// Why:
///     The parser words a failure from these fields.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PodmanAnswer = { status?: number; stdout: string; stderr: string };
/// ```
pub(crate) struct PodmanAnswer {
    /// Exit status,
    /// or nothing when a signal or the deadline ended Podman.
    pub(crate) status: Option<i32>,
    /// Everything Podman wrote on standard output.
    pub(crate) stdout: String,
    /// Everything Podman wrote on standard error.
    pub(crate) stderr: String,
}

/// Read the `podman` command and its leading arguments from the environment.
/// What:
///     `fn podman_command() -> Option<(String, Vec<String>)>` answers `podman` alone
///     when the variable is unset or empty,
///     or the parsed JSON array's first word and the rest.
///     Its sibling is today's `podmanCommand` and `parseToolCommand`.
/// Why:
///     A malformed variable is handed over to today's precise refusal before Podman starts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function podmanCommand(): readonly [string, ...string[]] { ... }
/// ```
fn podman_command() -> Option<(String, Vec<String>)> {
    // What: the variable's text value, empty when unset.
    // Why:  empty means the bare `podman` name on PATH.
    let value: String = env::var(PODMAN_COMMAND_ENV).unwrap_or_default();
    if value.is_empty() {
        return Some((String::from("podman"), Vec::new()));
    }
    // What: the parsed JSON array value, or nothing when it is not JSON.
    // Why:  a malformed variable is today's refusal to print.
    let parsed: Value = serde_json::from_str(value.as_str()).ok()?;
    // What: the array elements.
    // Why:  every element must be a non-empty string.
    let elements = parsed.as_array()?;
    if elements.is_empty() {
        return None;
    }
    // What: the array's words collected in order.
    // Why:  the first is the executable and the rest lead its arguments.
    let mut words: Vec<String> = Vec::with_capacity(elements.len());
    for element in elements {
        // What: this element as text, or a hand-over for any other JSON shape.
        // Why:  today's parser accepts only non-empty strings.
        let word: &str = element.as_str()?;
        if word.is_empty() {
            return None;
        }
        words.push(word.to_owned());
    }
    // What: the words split into executable and leading arguments.
    // Why:  Command::new takes only the executable.
    let mut iterator = words.into_iter();
    let executable: String = iterator.next()?;
    let leading: Vec<String> = iterator.collect();
    return Some((executable, leading));
}

/// The command words one Podman listing starts with.
/// What:
///     `PodmanListing` holds the executable and its leading arguments.
///     Its sibling is the parsed words from the stand-in command variable.
/// Why:
///     The runner needs both parts separately to build a `Command`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PodmanListing = { executable: string; leading: string[] };
/// ```
struct PodmanListing {
    /// Executable name or path of Podman.
    executable: String,
    /// Arguments placed before today's own words.
    leading: Vec<String>,
}

/// Start Podman with today's words,
/// environment and deadline and keep its answer.
/// What:
///     `fn run_podman(...) -> Option<PodmanAnswer>` runs the executable with leading
/// arguments followed by `ps --all --filter label=mvm=true --format json`,
/// kills it at the deadline and answers its streams and status.
///     Its sibling is today's `runPodman` with `podmanList`.
/// Why:
///     One listing is one Podman call with these exact words and limit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function runPodmanList(executable, leading) { ... }
/// ```
fn run_podman(listing: &PodmanListing) -> Option<PodmanAnswer> {
    // What: the complete command builder with the executable and leading words.
    // Why:  the rest adds today's flags and null input; `output` keeps both output streams.
    let mut command: Command = Command::new(listing.executable.as_str());
    command.args(listing.leading.as_slice());
    command.args([
        "ps",
        "--all",
        "--filter",
        "label=mvm=true",
        "--format",
        "json",
    ]);
    command.stdin(Stdio::null());
    // A Podman that is given up at the deadline is killed instead of running on.
    command.kill_on_drop(true);
    // What: the loop that waits for the program and for the clock on this thread; `.ok()?` hands over without one.
    // Why:  one call needs no second thread.
    let runtime: tokio::runtime::Runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .ok()?;
    // What: Podman's status and streams, a failed start, or the deadline.
    // Why:  today's program words the three apart.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const ended = await Promise.race([outputOf(command), deadline(60_000)]);
    // ```
    let ended = runtime.block_on(async {
        return tokio::time::timeout(Duration::from_millis(LIST_TIMEOUT_MS), command.output())
            .await;
    });
    return match ended {
        // Podman ended by itself or by a signal; its streams are text, as Node's stream collector decodes them.
        Ok(Ok(output)) => Some(PodmanAnswer {
            status: output.status.code(),
            stdout: String::from_utf8_lossy(output.stdout.as_slice()).into_owned(),
            stderr: String::from_utf8_lossy(output.stderr.as_slice()).into_owned(),
        }),
        // Podman could not start, so today's program prints its precise missing-program refusal.
        Ok(Err(_cannot_start)) => None,
        // The deadline ended Podman, so today's parser prints a failure with no status.
        Err(_deadline) => Some(PodmanAnswer {
            status: None,
            stdout: String::new(),
            stderr: String::new(),
        }),
    };
}

/// Run one Podman listing call,
/// or ask for a hand-over.
/// What:
///     `pub(crate) fn run_listing() -> Option<PodmanAnswer>` reads the configured Podman command,
///     starts it with today's words and deadline and answers its result.
///     Its sibling is today's `podmanList`.
/// Why:
///     The dispatcher needs either one complete answer or a hand-over before Podman starts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function podmanList() { const command = podmanCommand(); return runPodman(command, ['ps', '--all', '--filter', 'label=mvm=true', '--format', 'json'], 60_000); }
/// ```
pub(crate) fn run_listing() -> Option<PodmanAnswer> {
    // What: `podman_command()?` unwraps the present pair of executable and leading
    // words, or returns `None` from this function when the variable is malformed.
    // Why:  a malformed command variable is handed over to today's precise refusal.
    // Gotcha: `?` here is the Option operator, not a try/catch: `None` leaves the
    // whole function at once.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const words = podmanCommand(); if (words === undefined) return undefined;
    // ```
    let (executable, leading) = podman_command()?;
    // What: the command words one listing starts with.
    // Why:  the runner takes both parts together.
    let listing: PodmanListing = PodmanListing {
        executable,
        leading,
    };
    return run_podman(&listing);
}
