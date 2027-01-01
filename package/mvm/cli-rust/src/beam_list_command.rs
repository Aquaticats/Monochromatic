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

/// Import the I/O traits and failure kind the runner and terminal width read.
/// What:
///     `ErrorKind` names a failure class such as `NotFound`,
///     `Read` collects pipe bytes,
///     and `IsTerminal` tells whether standard output is a terminal.
///     Their siblings are `io::Error` (a failure value) and `BufRead` (line reads).
/// Why:
///     An absent provider-record folder is no hand-over,
///     both pipes are drained while Beam runs,
///     and a terminal width chooses today's name column.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Readable } from 'node:stream';
/// // Built in: process.stdout.isTTY and process.stdout.columns.
/// ```
use std::io::{
    ErrorKind,
    Read,
};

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

/// Import the process builder and stream kinds that start Beam.
/// What:
///     `Command` describes the program and its arguments,
///     `ExitStatus` is how it ended,
///     and `Stdio` wires its three streams.
///     Their sibling `Child` is the running process.
/// Why:
///     Beam starts with no standard input and captured output,
///     and is killed at its deadline.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawn } from 'node:child_process';
/// ```
use std::process::{
    Command,
    ExitStatus,
    Stdio,
};

/// Import the thread spawner that drains both output pipes.
/// What:
///     `std::thread::spawn` runs one closure on a new thread.
///     Its sibling `thread::scope` lends captured values instead of moving them.
/// Why:
///     Reading both pipes together keeps a large answer from blocking Beam.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Node reads the pipes asynchronously, so no thread call is needed.
/// ```
use std::thread;

/// Import the clock and the pause between checks of Beam.
/// What:
///     `Instant` measures elapsed time and `Duration` names a span.
///     Their siblings are `SystemTime` (wall-clock time) and `u64` (a bare count of units).
/// Why:
///     One listing may run at most today's sixty seconds before it is killed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: AbortSignal.timeout(60_000).
/// ```
use std::time::{
    Duration,
    Instant,
};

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

/// Pause between two checks of whether Beam has finished.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Node's child_process reports the close event itself.
/// ```
const POLL_MILLISECONDS: u64 = 10;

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

/// Read every byte one pipe writes.
/// What:
///     `fn read_all_bytes(mut stream: impl Read) -> Vec<u8>` reads until end of file and answers the bytes.
///     Its sibling is Node's `for await` over a readable stream.
/// Why:
///     The reader thread drains Beam's pipe while the main thread waits.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const readAllBytes = async (stream) => { const chunks = []; for await (const chunk of stream) chunks.push(chunk); return Buffer.concat(chunks); };
/// ```
fn read_all_bytes(mut stream: impl Read) -> Vec<u8> {
    let mut bytes: Vec<u8> = Vec::new();
    let _ = stream.read_to_end(&mut bytes);
    return bytes;
}

/// Start one reader thread for a Beam output pipe.
/// What:
///     `fn start_reader` moves one readable pipe into a new thread and answers its handle.
///     Its sibling is Node's asynchronous stream reader.
/// Why:
///     Both pipes must be drained while the main thread waits for Beam.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const startReader = (pipe) => spawnThread(() => readAllBytes(pipe));
/// ```
fn start_reader<T: Read + Send + 'static>(pipe: T) -> thread::JoinHandle<Vec<u8>> {
    // What: the new thread that reads this pipe to its end.
    // Why:  draining it keeps a large answer from blocking Beam.
    return thread::spawn(move || {
        return read_all_bytes(pipe);
    });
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
    // Why:  the rest adds today's flags and captured streams.
    let mut command: Command = Command::new(listing.executable.as_str());
    command.args(listing.leading.as_slice());
    command.args(["--no-input", "--json", "vm", "list"]);
    command.stdin(Stdio::null());
    command.stdout(Stdio::piped());
    command.stderr(Stdio::piped());
    // What: the moment the deadline counts from.
    // Why:  a program that never answers must be stopped after sixty seconds.
    let started: Instant = Instant::now();
    // What: the started Beam process, or a hand-over when it cannot start.
    // Why:  today's program prints the precise missing-program refusal.
    let mut child = match command.spawn() {
        Ok(started_child) => started_child,
        Err(_) => return None,
    };
    // What: the reader thread for standard output, when the pipe exists.
    // Why:  draining both pipes together avoids filling one and blocking Beam.
    let stdout_reader = child.stdout.take().map(start_reader);
    // What: the reader thread for standard error, when the pipe exists.
    // Why:  the error stream is part of today's masked failure text.
    let stderr_reader = child.stderr.take().map(start_reader);
    // What: how Beam finished, or the deadline that stopped it.
    // Why:  the parser's wording depends on both.
    let mut exit_status: Option<ExitStatus> = None;
    let mut timed_out: bool = false;
    loop {
        match child.try_wait() {
            Ok(Some(finished)) => {
                exit_status = Some(finished);
                break;
            }
            Ok(None) => {
                if started.elapsed() >= Duration::from_millis(LIST_TIMEOUT_MS) {
                    let _ = child.kill();
                    let _ = child.wait();
                    timed_out = true;
                    break;
                }
                thread::sleep(Duration::from_millis(POLL_MILLISECONDS));
            }
            Err(_) => {
                let _ = child.kill();
                let _ = child.wait();
                break;
            }
        }
    }
    // What: the bytes both pipes wrote before Beam ended.
    // Why:  the parser reads them as UTF-8 text like Node's stream collector.
    let stdout_bytes: Vec<u8> = match stdout_reader {
        Some(reader) => reader.join().unwrap_or_default(),
        None => Vec::new(),
    };
    let stderr_bytes: Vec<u8> = match stderr_reader {
        Some(reader) => reader.join().unwrap_or_default(),
        None => Vec::new(),
    };
    // What: the exit status when Beam ended by itself.
    // Why:  an absent status means a signal or the deadline ended it.
    let status: Option<i32> = match exit_status {
        Some(finished) => finished.code(),
        None => None,
    };
    return Some(BeamAnswer {
        status,
        stdout: String::from_utf8_lossy(stdout_bytes.as_slice()).into_owned(),
        stderr: String::from_utf8_lossy(stderr_bytes.as_slice()).into_owned(),
        timed_out,
    });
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
