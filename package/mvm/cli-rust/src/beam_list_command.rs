//! What:
//!     Runs one Beam listing command with today's words,
//!     environment and deadline,
//!     and decides when provider records make the call hand over before Beam starts.
//! Why:
//!     One listing is one `beam vm list` call with the same limit,
//!     stream capture and hand-over conditions today's program uses.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/mvm/cli/src/backend/beam-command-runner.ts, beam-configuration.ts, machine-presence.ts and provider-records.ts
//! ```

/// Import the JSON value type that parses the Beam command variable.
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

/// Import the environment reader for the beam command and home folder.
/// What:
///     `std::env::var` reads one variable's text value.
///     Its sibling `var_os` reads a value that need not be UTF-8 text.
/// Why:
///     The command,
///     its leading words and the provider-record folder come from the same variables today's program reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: process.env.
/// ```
use std::env;

/// Import the filesystem calls that find the provider-record folder and read its metadata.
/// What:
///     `std::fs::metadata` reads one path's metadata without following a final symlink's content.
///     Its sibling `read_dir` lists entries.
/// Why:
///     An existing or unreadable provider-record folder makes the call hand over before Beam starts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { stat } from 'node:fs/promises';
/// ```
use std::fs;

/// Import the failure kind that names an absent folder.
/// What:
///     `ErrorKind` is the standard library's name for a failure class.
///     Its sibling is `io::Error` (the failure value itself).
/// Why:
///     An absent provider-record folder is no hand-over,
/// every other failure to read it is one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: error.code === 'ENOENT'.
/// ```
use std::io::ErrorKind;

/// Import the borrowed and owned filesystem path types.
/// What:
///     `Path` borrows a path and `PathBuf` owns one.
///     Their sibling `String` cannot join path segments.
/// Why:
///     The provider-record folder path is built from the home folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// ```
use std::path::PathBuf;

/// Import the standard-input kind.
/// What:
///     `Stdio::null` gives a child an empty standard input.
///     Its sibling `Stdio::piped` opens a pipe,
/// which `output` sets for both output streams itself.
/// Why:
///     Beam is asked with no standard input.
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

/// Environment variable naming the command that runs Beam,
/// as a JSON array of non-empty strings.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const BEAM_COMMAND_ENV = 'MVM_BEAM_COMMAND';
/// ```
const BEAM_COMMAND_ENV: &str = "MVM_BEAM_COMMAND";

/// Environment variable overriding the provider-record folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PROVIDER_RECORDS_DIR_ENV = 'MVM_PROVIDER_RECORDS_DIR';
/// ```
const PROVIDER_RECORDS_DIR_ENV: &str = "MVM_PROVIDER_RECORDS_DIR";

/// Longest one Beam listing may take before mvm kills it,
/// copied from `LIST_TIMEOUT_MS` in `package/mvm/cli/src/backend/beam/machine-presence.ts:46`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LIST_TIMEOUT_MS = 60_000;
/// ```
const LIST_TIMEOUT_MS: u64 = 60_000;

/// What one run of the `beam` command answered.
/// What:
///     `BeamAnswer` holds the exit status when Beam ended by itself,
///     both streams and whether the deadline ended it.
///     Its sibling is the TypeScript `BeamAnswer` type.
/// Why:
///     The parser words a failure from these fields.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type BeamAnswer = { status?: number; stdout: string; stderr: string; timedOut: boolean };
/// ```
pub(crate) struct BeamAnswer {
    /// Exit status,
    /// or nothing when a signal or the deadline ended Beam.
    pub(crate) status: Option<i32>,
    /// Everything Beam wrote on standard output.
    pub(crate) stdout: String,
    /// Everything Beam wrote on standard error.
    pub(crate) stderr: String,
    /// Whether this call's deadline ended Beam.
    pub(crate) timed_out: bool,
}

/// Find the provider-record folder today's program reads.
/// What:
///     `fn provider_records_dir() -> Option<PathBuf>` answers the trimmed `MVM_PROVIDER_RECORDS_DIR` override,
///     else `~/.local/share/mvm/provider-records`,
///     and nothing when HOME is unset or empty.
///     Its sibling is today's `providerRecordsDir`.
/// Why:
///     The Rust program hands over before starting Beam whenever that folder exists or cannot be checked.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function providerRecordsDir(): string { const override = (process.env.MVM_PROVIDER_RECORDS_DIR ?? '').trim(); return override !== '' ? override : join(DATA_DIR, 'provider-records'); }
/// ```
fn provider_records_dir() -> Option<PathBuf> {
    // What: the override variable's trimmed value.
    // Why:  a non-empty override replaces the folder under HOME.
    let override_text: String = env::var(PROVIDER_RECORDS_DIR_ENV).unwrap_or_default();
    let trimmed: &str = override_text.trim();
    if !trimmed.is_empty() {
        return Some(PathBuf::from(trimmed));
    }
    // What: the home folder's text value.
    // Why:  today's data folder stands under it.
    let home: String = env::var("HOME").ok()?;
    if home.is_empty() {
        return None;
    }
    return Some(
        PathBuf::from(home)
            .join(".local")
            .join("share")
            .join("mvm")
            .join("provider-records"),
    );
}

/// Whether today's program would read provider records or sweep them for this call.
/// What:
///     `fn reads_provider_records() -> bool` answers true when the folder cannot be located,
///     exists,
///     or fails metadata for any reason other than absence.
///     Its sibling is today's `sweepEndedRunMachines` and `printListing` store reads.
/// Why:
///     Any read of those records may sweep machines or print lines,
/// so the call hands over before Beam starts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const readsProviderRecords = () => { const dir = providerRecordsDir(); return statSync(dir, { throwIfNoEntry: false }) !== undefined; };
/// ```
pub(crate) fn reads_provider_records() -> bool {
    // What: the provider-record folder, absent when HOME cannot name one.
    // Why:  an unknown folder is handed over so today's program decides what it holds.
    let Some(directory) = provider_records_dir() else {
        return true;
    };
    return match fs::metadata(directory.as_path()) {
        Ok(_) => true,
        Err(error) => error.kind() != ErrorKind::NotFound,
    };
}

/// Tell whether a word is the `--` boundary.
/// What:
///     `fn is_double_dash_word` checks the word's spelling.
///     Its sibling is the `--verbose` check that reads words before it.
/// Why:
///     The boundary ends global-flag stripping in today's splitter.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isDoubleDash = (word: string) => word === '--';
/// ```
fn is_double_dash_word(word: &String) -> bool {
    return word == "--";
}

/// Whether the call named `--verbose` before its `--` boundary.
/// What:
///     `fn names_verbose(words: &[String]) -> bool` checks the words before the first `--`.
///     Its sibling is today's `reportCliFailure` verbose check.
/// Why:
///     A verbose failure prints Node's inspected error,
/// which this program hands over.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const namesVerbose = (rawArgs) => rawArgs.slice(0, boundary).includes('--verbose');
/// ```
pub(crate) fn names_verbose(words: &[String]) -> bool {
    // What: the index of `--`, or the list's end when absent.
    // Why:  only words before the boundary are infrastructure flags.
    let boundary: usize = match words.iter().position(is_double_dash_word) {
        Some(index) => index,
        None => words.len(),
    };
    for word in words[..boundary].iter() {
        if word == "--verbose" {
            return true;
        }
    }
    return false;
}

/// Whether the call named `--host` before its `--` boundary.
/// What:
///     `fn names_host(words: &[String]) -> bool` checks the words before the first `--`.
///     Its sibling is today's `hostAliasForKind` refusal.
/// Why:
///     Beam refuses a host alias,
/// so the call hands over before starting Beam.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const namesHost = (rawArgs) => rawArgs.slice(0, boundary).some((w) => w === '--host' || w.startsWith('--host='));
/// ```
pub(crate) fn names_host(words: &[String]) -> bool {
    let boundary: usize = match words.iter().position(is_double_dash_word) {
        Some(index) => index,
        None => words.len(),
    };
    for word in words[..boundary].iter() {
        if word == "--host" || word.starts_with("--host=") {
            return true;
        }
    }
    return false;
}

/// Read the `beam` command and its leading arguments from the environment.
/// What:
///     `fn beam_command() -> Option<(String, Vec<String>)>` answers `beam` alone
///     when the variable is unset or empty,
///     or the parsed JSON array's first word and the rest.
///     Its sibling is today's `beamCommand` and `parseToolCommand`.
/// Why:
///     A malformed variable is handed over to today's precise refusal before Beam starts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function beamCommand(): readonly [string, ...string[]] { ... }
/// ```
fn beam_command() -> Option<(String, Vec<String>)> {
    // What: the variable's text value, empty when unset.
    // Why:  empty means the bare `beam` name on PATH.
    let value: String = env::var(BEAM_COMMAND_ENV).unwrap_or_default();
    if value.is_empty() {
        return Some((String::from("beam"), Vec::new()));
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

/// Start Beam with today's words,
/// environment and deadline and keep its answer.
/// What:
///     `fn run_beam(...) -> Option<BeamAnswer>` runs the executable with leading
///     arguments followed by `--no-input --json vm list`,
///     kills it at the deadline and answers its streams and status.
///     Its sibling is today's `runBeam` with `listBeamMachines`.
/// Why:
///     One listing is one Beam call with these exact words and limit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function runBeamList(executable, leading) { ... }
/// ```
fn run_beam(listing: &BeamListing) -> Option<BeamAnswer> {
    // What: the complete command builder with the executable and leading words.
    // Why:  the rest adds today's flags and null input; `output` keeps both output streams.
    let mut command: Command = Command::new(listing.executable.as_str());
    command.args(listing.leading.as_slice());
    command.args(["--no-input", "--json", "vm", "list"]);
    command.stdin(Stdio::null());
    // A Beam that is given up at the deadline is killed instead of running on.
    command.kill_on_drop(true);
    // What: the loop that waits for the program and for the clock on this thread; `.ok()?` hands over without one.
    // Why:  one call needs no second thread.
    let runtime: tokio::runtime::Runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .ok()?;
    // What: Beam's status and streams, a failed start, or the deadline.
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
        // Beam ended by itself or by a signal; its streams are text, as Node's stream collector decodes them.
        Ok(Ok(output)) => Some(BeamAnswer {
            status: output.status.code(),
            stdout: String::from_utf8_lossy(output.stdout.as_slice()).into_owned(),
            stderr: String::from_utf8_lossy(output.stderr.as_slice()).into_owned(),
            timed_out: false,
        }),
        // Beam could not start, so today's program prints its precise missing-program refusal.
        Ok(Err(_cannot_start)) => None,
        // The deadline ended Beam, so the parser prints today's deadline sentence.
        Err(_deadline) => Some(BeamAnswer {
            status: None,
            stdout: String::new(),
            stderr: String::new(),
            timed_out: true,
        }),
    };
}

/// The command words one Beam listing starts with.
/// What:
///     `BeamListing` holds the executable and its leading arguments.
///     Its sibling is the parsed words from the stand-in command variable.
/// Why:
///     The runner needs both parts separately to build a `Command`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type BeamListing = { executable: string; leading: string[] };
/// ```
struct BeamListing {
    /// Executable name or path of Beam.
    executable: String,
    /// Arguments placed before today's own words.
    leading: Vec<String>,
}

/// Run one Beam listing call,
/// or ask for a hand-over.
/// What:
///     `pub(crate) fn run_listing() -> Option<BeamAnswer>` reads the configured Beam command,
///     starts it with today's words and deadline and answers its result.
///     Its sibling is today's `listBeamMachines`.
/// Why:
///     The dispatcher needs either one complete answer or a hand-over before Beam starts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function listBeamMachines() { const command = beamCommand(); return runBeam(command, ['vm', 'list'], 60_000); }
/// ```
pub(crate) fn run_listing() -> Option<BeamAnswer> {
    // What: `beam_command()?` unwraps the present pair of executable and leading
    // words, or returns `None` from this function when the variable is malformed.
    // Why:  a malformed command variable is handed over to today's precise refusal.
    // Gotcha: `?` here is the Option operator, not a try/catch: `None` leaves the
    // whole function at once.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const words = beamCommand(); if (words === undefined) return undefined;
    // ```
    let (executable, leading) = beam_command()?;
    // What: the command words one listing starts with.
    // Why:  the runner takes both parts together.
    let listing: BeamListing = BeamListing {
        executable,
        leading,
    };
    return run_beam(&listing);
}
