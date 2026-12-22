//! A private `speech-dispatcher` that records what a client asked it to say.
//!
//! Speech is captured for assertions without a sound card and without touching the host's
//!  speech server or configuration:
//!  each `SpeechCapture` owns a directory under `XDG_RUNTIME_DIR` with its own `speechd.conf`,
//!  an empty module directory,
//!  a private socket,
//!  and an event log written by the hidden recording module in this same binary.
//! Clients receive the server's `SPEECHD_ADDRESS`;
//!  [`SpeechCapture::read_since`] returns the recorded utterances after a sequence number once
//!  speech has been quiet for the requested time.
//!
//! `speech-dispatcher` runs under the hidden supervisor process because its AppArmor profile
//!  clears a parent-death signal at exec;
//!  the supervisor ends it when the session process dies,
//!  including on `SIGKILL`.
//! The recording module sets its own parent-death signal inside its process so it ends with
//!  `speech-dispatcher`.

/// What:
///      `mod configuration_files_and_process_checks;`.
///  Declares the module that builds the private configuration files and checks helper processes.
/// Why:
///       The server start,
///  read,
///  and stop code all share the same file writes and process checks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as configurationFilesAndProcessChecks from "./speech_capture/configuration_files_and_process_checks";
/// ```
mod configuration_files_and_process_checks;

/// What:
///      `mod starting_the_private_server;`.
///  Declares the module that prepares the private directory and starts the server.
/// Why:
///       Keeps server startup and its readiness wait out of the module root.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as startingThePrivateServer from "./speech_capture/starting_the_private_server";
/// ```
mod starting_the_private_server;

/// What:
///      `mod checking_and_reading_the_server;`.
///  Declares the module that checks helper liveness and waits for recorded speech.
/// Why:
///       Keeps quiet reads and their timeout handling out of the module root.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as checkingAndReadingTheServer from "./speech_capture/checking_and_reading_the_server";
/// ```
mod checking_and_reading_the_server;

/// What:
///      `mod stopping_the_server;`.
///  Declares the module that stops the server and removes its private directory.
/// Why:
///       Keeps helper shutdown and directory cleanup together with the drop behavior.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as stoppingTheServer from "./speech_capture/stopping_the_server";
/// ```
mod stopping_the_server;

/// What:
///      `mod starting_with_audible_voice;`.
///  Declares the module that starts a capture whose module forwards utterances to the user's service.
/// Why:
///       Keeps the audible startup method out of the server startup file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as startingWithAudibleVoice from "./speech_capture/starting_with_audible_voice";
/// ```
mod starting_with_audible_voice;

/// Imports the standard child-process type for `speech-dispatcher`'s supervisor.
use std::process::Child;

/// Imports owned paths for the private speech directory and its files.
use std::path::{
    Path,
    PathBuf,
};

/// Imports the owned descriptor for the supervision pipe's write end.
use std::os::fd::OwnedFd;

/// Imports `PermissionsExt` for testing whether a helper path is executable.
use std::os::unix::fs::PermissionsExt;

/// Imports `HashMap` for assembling message events by sequence number.
use std::collections::HashMap;

/// Imports the duration type for quiet waits and the interruption window.
use std::time::Duration;

/// Imports shared error context and the result channel.
use anyhow::{
    Context,
    Result,
    bail,
};

/// Imports the shared event type and its line parser for the append-only log.
use crate::speech_record_log::{
    SpeechLogEvent,
    parse_event_line,
};

/// The system speech server executable's name.
///
/// What:
///      `pub const SPEECH_DISPATCHER_NAME: &str = "speech-dispatcher";`.
/// Why:
///       Every startup failure names the helper the session could not start or lost.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SPEECH_DISPATCHER_NAME = 'speech-dispatcher';
/// ```
pub const SPEECH_DISPATCHER_NAME: &str = "speech-dispatcher";

/// The hidden module's display name in errors and documentation.
///
/// What:
///      `pub const SPEECH_RECORDING_MODULE_NAME: &str = "speech recording module";`.
/// Why:
///       An exited module is reported by its role rather than only by a process number.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SPEECH_RECORDING_MODULE_NAME = 'speech recording module';
/// ```
pub const SPEECH_RECORDING_MODULE_NAME: &str = "speech recording module";

/// Standard directories searched after `PATH` for `speech-dispatcher`.
///
/// What:
///      `const SPEECH_DISPATCHER_DIRECTORIES: [&str; 4] = [...]`.
///  The common Linux install locations for the server binary.
/// Why:
///       A service or test process may have a minimal `PATH` that omits `/usr/bin`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SPEECH_DISPATCHER_DIRECTORIES = ['/usr/bin', '/usr/local/bin', '/usr/libexec', '/usr/lib'];
/// ```
const SPEECH_DISPATCHER_DIRECTORIES: [&str; 4] =
    ["/usr/bin", "/usr/local/bin", "/usr/libexec", "/usr/lib"];

/// How often startup and quiet checks poll their state.
///
/// What:
///      `const POLL_INTERVAL: Duration = Duration::from_millis(10);`.
/// Why:
///       Short enough that startup and quiet detection finish promptly without spinning.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const POLL_INTERVAL_MS = 10;
/// ```
const POLL_INTERVAL: Duration = Duration::from_millis(10);

/// How much silence after a newer message's begin still counts as an interruption.
///
/// What:
///      `const INTERRUPTION_WINDOW: Duration = Duration::from_millis(500);`.
/// Why:
///       `speech-dispatcher` sends only `STOP` to an output module for both a replaced message
///  and a cancelled one;
///  the speak thread sends the replacing message immediately after the stop report,
///  so a new begin within this window identifies an interruption while a later unrelated
///  message remains a cancellation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const INTERRUPTION_WINDOW_MS = 500;
/// ```
const INTERRUPTION_WINDOW: Duration = Duration::from_millis(500);

/// What happened to one recorded utterance.
///
/// What:
///      `pub enum SpeechOutcome { Spoken, Interrupted, Cancelled }`.
///  `Spoken` reached its natural end,
///  `Interrupted` was stopped while a newer utterance began right after,
///  and `Cancelled` was stopped without a replacement before the quiet window ended.
/// Why:
///       Tests distinguish a complete announcement from one cut short by a newer utterance
///  or by a cancel.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type SpeechOutcome = 'spoken' | 'interrupted' | 'cancelled';
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SpeechOutcome {
    /// The utterance reached its natural end.
    Spoken,
    /// The utterance was stopped and another utterance began immediately after.
    Interrupted,
    /// The utterance was stopped and no utterance replaced it within the interruption window.
    Cancelled,
}

/// One recorded utterance as a caller reads it.
///
/// What:
///      `pub struct SpeechRecord { pub sequence: u64, pub text: String, pub outcome: SpeechOutcome }`.
/// Why:
///       A caller compares the spoken text and its fate against the expected screen-reader output,
///  and uses the sequence number to read only newer speech next time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type SpeechRecord = { sequence: number; text: string; outcome: SpeechOutcome };
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SpeechRecord {
    /// Monotonic message number assigned by the recording module.
    pub sequence: u64,
    /// The text a client asked to speak,
    /// cleaned of speech-dispatcher markup.
    pub text: String,
    /// Whether the utterance finished,
    ///  was interrupted,
    ///  or was cancelled.
    pub outcome: SpeechOutcome,
}

/// One message's begin and optional end or stop from the event log.
///
/// What:
///      `struct CapturedMessage { ... }`.
///  Internal assembly record before it becomes a [`SpeechRecord`].
/// Why:
///       The module writes begin and end or stop as separate lines,
///  and the reader joins them by sequence number.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type CapturedMessage = { sequence: number; text: string; startedMs: number; finish?: { kind: 'end' | 'stop'; atMs: number } };
/// ```
#[derive(Debug)]
struct CapturedMessage {
    /// Message number.
    sequence: u64,
    /// Spoken text.
    text: String,
    /// Wall-clock begin time in Unix milliseconds.
    started_ms: u64,
    /// Natural end or stop time,
    /// absent while the message is still active.
    finished: Option<MessageFinish>,
}

/// How a captured message stopped.
///
/// What:
///      `enum MessageFinish { End(u64), Stop(u64) }` with the stop time in Unix milliseconds.
/// Why:
///       The two endings have different outcome handling at read time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type MessageFinish = { kind: 'end'; atMs: number } | { kind: 'stop'; atMs: number };
/// ```
#[derive(Debug)]
enum MessageFinish {
    /// Natural end at this Unix-millisecond time.
    End(
        /// Unix-millisecond time when the message reached its natural end.
        u64,
    ),
    /// Stop at this Unix-millisecond time.
    Stop(
        /// Unix-millisecond time when the message was stopped.
        u64,
    ),
}

/// A running private `speech-dispatcher` and its recording module.
///
/// What:
///      `pub struct SpeechCapture { ... }`.
///  Owns the private directory,
///  the supervised `speech-dispatcher` process,
///  the supervision pipe's write end,
///  and the process numbers of the server and module.
/// Why:
///       Dropping the value ends every helper and removes the private directory,
///  and while it lives it gives the client address and reads the recorded speech.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class SpeechCapture {
///   directory: string; socketPath: string; recordFile: string; address: string;
///   supervisor: ChildProcess; control: FileDescriptor | null; dispatcherPid: number; modulePid: number;
/// }
/// ```
pub struct SpeechCapture {
    /// Private directory under `XDG_RUNTIME_DIR` holding the config,
    ///  socket,
    ///  logs,
    ///  and record file.
    directory: PathBuf,
    /// Private `speech-dispatcher` socket path.
    socket_path: PathBuf,
    /// Append-only event log written by the recording module.
    record_file: PathBuf,
    /// Value a client sets in `SPEECHD_ADDRESS`.
    address: String,
    /// Supervisor process that ends `speech-dispatcher` with the session.
    supervisor: Child,
    /// Write end of the supervision pipe;
    ///  closing it tells the supervisor to stop its helper.
    control: Option<OwnedFd>,
    /// Process number of the supervised `speech-dispatcher`.
    dispatcher_pid: u32,
    /// Process number of the recording module reported in the log's ready line.
    module_pid: u32,
    /// Whether cleanup already ran.
    stopped: bool,
}

/// Finding the host's `speech-dispatcher` executable.
///
/// What:
///      `pub fn find_speech_dispatcher() -> Result<PathBuf>`.
///  Searches each `PATH` directory and then the standard directories.
/// Why:
///       The server comes from the host,
///  as `dbus-daemon` and `at-spi2-registryd` do.
///
/// # Errors
///
/// Fails with a message naming `speech-dispatcher` when no executable is found.
pub fn find_speech_dispatcher() -> Result<PathBuf> {
    let mut candidates: Vec<PathBuf> = Vec::new();
    if let Some(search_path) = std::env::var_os("PATH") {
        for directory in std::env::split_paths(&search_path) {
            candidates.push(directory.join(SPEECH_DISPATCHER_NAME));
        }
    }
    for directory in SPEECH_DISPATCHER_DIRECTORIES {
        candidates.push(Path::new(directory).join(SPEECH_DISPATCHER_NAME));
    }
    for candidate in &candidates {
        if is_executable_file(candidate) {
            return Ok(candidate.clone());
        }
    }
    bail!(
        "{SPEECH_DISPATCHER_NAME} was not found on PATH or in {}",
        SPEECH_DISPATCHER_DIRECTORIES.join(", "),
    )
}

/// Answers whether `path` names an executable regular file.
///
/// What:
///      `fn is_executable_file(path: &Path) -> bool`.
/// Why:
///       A directory named like the helper is not runnable.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isExecutableFile(path: string): boolean {
///   const info = statSync(path); return info.isFile() && (info.mode & 0o111) !== 0;
/// }
/// ```
fn is_executable_file(path: &Path) -> bool {
    let Ok(metadata) = std::fs::metadata(path) else {
        return false;
    };
    return metadata.is_file() && (metadata.permissions().mode() & 0o111) != 0;
}

/// Parses all complete lines of the event log.
///
/// What:
///      `fn parse_complete_events(content: &str) -> Result<Vec<SpeechLogEvent>>`.
///  A trailing partial line without a newline is ignored because the module may be mid-write.
/// Why:
///       The reader polls the file while the module appends,
///  so a half-written final line must not fail the read.
///
/// # Errors
///
/// Fails on a complete line that does not match the event format.
fn parse_complete_events(content: &str) -> Result<Vec<SpeechLogEvent>> {
    let Some(last_newline) = content.rfind('\n') else {
        return Ok(Vec::new());
    };
    let complete = &content[..=last_newline];
    let mut events = Vec::new();
    for line in complete.lines() {
        let event = parse_event_line(line)
            .map_err(|message| anyhow::anyhow!("parsing speech record log: {message}"))?;
        events.push(event);
    }
    return Ok(events);
}

/// Reads and parses the complete event lines currently in the log file.
///
/// What:
///      `fn read_log_events(path: &Path) -> Result<Vec<SpeechLogEvent>>`.
/// Why:
///       Startup and quiet polling both read the same append-only file.
///
/// # Errors
///
/// Fails when the file cannot be read or a complete line is malformed.
fn read_log_events(path: &Path) -> Result<Vec<SpeechLogEvent>> {
    let content = std::fs::read_to_string(path)
        .with_context(|| format!("reading speech record log {}", path.display()))?;
    return parse_complete_events(&content);
}

/// Returns the first forwarding error message recorded in the log,
///  if any.
///
/// What:
///      `pub(crate) fn error_message_from_events(events: &[SpeechLogEvent]) -> Option<&str>`.
/// Why:
///       A forwarding failure is recorded as an event so startup,
///  the session poll,
///  and `speech` reads report the speech service instead of a later module-exit error.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function errorMessageFromEvents(events: SpeechLogEvent[]): string | undefined {
///   return events.find(e => e.kind === 'error')?.message;
/// }
/// ```
pub(crate) fn error_message_from_events(events: &[SpeechLogEvent]) -> Option<&str> {
    for event in events {
        if let SpeechLogEvent::Error {
            message,
        } = event
        {
            return Some(message.as_str());
        }
    }
    return None;
}

/// Joins begin,
///  end,
///  and stop events into messages sorted by sequence number.
///
/// What:
///      `fn assemble_messages(events: &[SpeechLogEvent]) -> Result<Vec<CapturedMessage>>`.
/// Why:
///       The outcome calculation needs each message's text,
///  start time,
///  and stop time together.
///
/// # Errors
///
/// Fails on an end or stop without a matching begin.
fn assemble_messages(events: &[SpeechLogEvent]) -> Result<Vec<CapturedMessage>> {
    let mut by_sequence: HashMap<u64, CapturedMessage> = HashMap::new();
    for event in events {
        match event {
            SpeechLogEvent::Ready {
                ..
            }
            | SpeechLogEvent::Error {
                ..
            } => {}
            SpeechLogEvent::Begin {
                sequence,
                at_ms,
                text,
            } => {
                by_sequence.insert(
                    *sequence,
                    CapturedMessage {
                        sequence: *sequence,
                        text: text.clone(),
                        started_ms: *at_ms,
                        finished: None,
                    },
                );
            }
            SpeechLogEvent::End {
                sequence,
                at_ms,
            } => {
                let message = by_sequence
                    .get_mut(sequence)
                    .with_context(|| format!("speech log end for unknown sequence {sequence}"))?;
                message.finished = Some(MessageFinish::End(*at_ms));
            }
            SpeechLogEvent::Stop {
                sequence,
                at_ms,
            } => {
                let message = by_sequence
                    .get_mut(sequence)
                    .with_context(|| format!("speech log stop for unknown sequence {sequence}"))?;
                message.finished = Some(MessageFinish::Stop(*at_ms));
            }
        }
    }
    let mut messages: Vec<CapturedMessage> = by_sequence.into_values().collect();
    messages.sort_by_key(|message| return message.sequence);
    return Ok(messages);
}

/// Builds public records for messages after `after_sequence` and reports whether any is active.
///
/// What:
///      `fn records_from_messages(messages: &[CapturedMessage], after_sequence: u64) -> (Vec<SpeechRecord>, bool)`.
/// Why:
///       A stopped message becomes `Interrupted` when a newer message starts within
///  [`INTERRUPTION_WINDOW`],
///  and `Cancelled` otherwise;
///  an unterminated message keeps the read from reporting quiet.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function recordsFromMessages(messages, after): [SpeechRecord[], boolean] { ... }
/// ```
fn records_from_messages(
    messages: &[CapturedMessage],
    after_sequence: u64,
) -> (Vec<SpeechRecord>, bool) {
    let mut records = Vec::new();
    let mut active = false;
    for (index, message) in messages.iter().enumerate() {
        let outcome = match message.finished {
            None => {
                active = true;
                continue;
            }
            Some(MessageFinish::End(_at_ms)) => SpeechOutcome::Spoken,
            Some(MessageFinish::Stop(at_ms)) => {
                let replaced_in_time = messages
                    .iter()
                    .skip(index + 1)
                    .find(|candidate| return candidate.sequence > message.sequence)
                    .is_some_and(|next| {
                        let gap = next.started_ms.saturating_sub(at_ms);
                        return next.started_ms >= at_ms
                            && gap <= INTERRUPTION_WINDOW.as_millis() as u64;
                    });
                if replaced_in_time {
                    SpeechOutcome::Interrupted
                } else {
                    SpeechOutcome::Cancelled
                }
            }
        };
        if message.sequence <= after_sequence {
            continue;
        }
        records.push(SpeechRecord {
            sequence: message.sequence,
            text: message.text.clone(),
            outcome,
        });
    }
    return (records, active);
}

/// Reads the private server's address,
///  directory,
///  and process numbers.
impl SpeechCapture {
    /// The private server address a client receives as `SPEECHD_ADDRESS`.
    ///
    /// What:
    ///      `pub fn address(&self) -> &str`.
    /// Why:
    ///       `spd-say` and `libspeechd` read this `unix_socket:path` value.
    #[must_use]
    pub fn address(&self) -> &str {
        return self.address.as_str();
    }

    /// The private directory under `XDG_RUNTIME_DIR` holding the server's files.
    ///
    /// What:
    ///      `pub fn directory(&self) -> &Path`.
    /// Why:
    ///       Tests and diagnostics can inspect the config and logs and check no host path is used.
    #[must_use]
    pub fn directory(&self) -> &Path {
        return self.directory.as_path();
    }

    /// The private socket path.
    ///
    /// What:
    ///      `pub fn socket_path(&self) -> &Path`.
    /// Why:
    ///       A client or test can confirm the socket lives under the private directory.
    #[must_use]
    pub fn socket_path(&self) -> &Path {
        return self.socket_path.as_path();
    }

    /// The process number of the supervised `speech-dispatcher`.
    ///
    /// What:
    ///      `pub fn dispatcher_process_id(&self) -> u32`.
    /// Why:
    ///       Tests kill or check the server process this session owns.
    #[must_use]
    pub fn dispatcher_process_id(&self) -> u32 {
        return self.dispatcher_pid;
    }

    /// The process number of the recording module.
    ///
    /// What:
    ///      `pub fn module_process_id(&self) -> u32`.
    /// Why:
    ///       Tests kill or check the module process this server owns.
    #[must_use]
    pub fn module_process_id(&self) -> u32 {
        return self.module_pid;
    }

    /// The process number of the supervisor that ends `speech-dispatcher`.
    ///
    /// What:
    ///      `pub fn supervisor_process_id(&self) -> u32`.
    /// Why:
    ///       Tests confirm the supervisor also ends with the session.
    #[must_use]
    pub fn supervisor_process_id(&self) -> u32 {
        return self.supervisor.id();
    }
}

/// Unit tests for the private speech server and its recording module.
#[cfg(test)]
#[path = "speech_capture_tests.rs"]
mod tests;
