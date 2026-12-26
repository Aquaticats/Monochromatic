//! Holds a spoken message and appends its begin,
//!  end,
//!  and stop events to the log.
//!
//! Runs the module protocol loop,
//!  waits for the speech-like hold deadline while listening for `STOP`,
//!  `PAUSE`,
//!  or `QUIT`,
//!  and writes each event as one appended log line.

/// Imports `Command`'s exit status type for the module's process result.
use std::process::ExitCode;

/// Imports the time types used for the hold deadline and event timestamps.
use std::time::{
    Duration,
    Instant,
    SystemTime,
    UNIX_EPOCH,
};

/// Imports `Path` for the event log path.
use std::path::Path;

/// Imports `Write` for appending one event line to the log file.
use std::io::Write;

/// Imports file opening and appending for the event log.
use std::fs::{
    File,
    OpenOptions,
};

/// Imports the channel the stdin reader thread sends lines through.
use std::sync::mpsc;

/// Imports the channel timeout error to distinguish periodic timeouts from a closed pipe.
use std::sync::mpsc::RecvTimeoutError;

/// Imports shared error context and the result channel.
use anyhow::{
    Context,
    Result,
    bail,
};

/// Imports the shared log event type and its encoder and text cleanup.
use crate::speech_record_log::{
    SpeechLogEvent,
    clean_delivered_text,
    encode_event,
};

/// Imports the SSIP client that forwards each utterance to the user's speech service.
use crate::speech_audible_service::AudibleSpeechService;

/// Imports the configuration,
///  command word,
///  and hold timing from the module root.
use super::{
    RecordingModuleConfiguration,
    command_word,
    hold_duration,
};

/// Imports the protocol line and reply helpers from the sibling module.
use super::module_protocol_lines_and_replies::{
    emit_protocol,
    handle_audio,
    read_message_text,
    read_parameter_block,
    receive_line,
    start_stdin_line_reader,
};

/// Returns the current wall-clock time in Unix milliseconds.
///
/// What:
/// The module's one voice,
///  as the reply to `LIST VOICES`.
///
/// What:
///      `const VOICE_LIST_REPLY: &str`.
/// Why:
///       The request is answered both between messages and while one is being held.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const VOICE_LIST_REPLY = '200-recorder\ten-US\tnone\n200 OK VOICE LIST SENT\n';
/// ```
const VOICE_LIST_REPLY: &str = "200-recorder\ten-US\tnone\n200 OK VOICE LIST SENT\n";

///      `fn current_unix_milliseconds() -> u64`.
/// Why:
///       The module and the reader compare event times to know how long speech has been quiet,
///  and Unix milliseconds are shared across the two processes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function nowMs(): number { return Date.now(); }
/// ```
fn current_unix_milliseconds() -> u64 {
    let since_epoch = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_else(|_error| return Duration::ZERO);
    return u64::try_from(since_epoch.as_millis()).unwrap_or(u64::MAX);
}

/// Opens the append-only event log.
///
/// What:
///      `fn open_event_log(path: &Path) -> Result<File>`.
///  Opens the file for appending and creating it when absent.
/// Why:
///       Each event is written with a single append so the reader sees whole lines.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function openEventLog(path: string): FileHandle { return openSync(path, 'a'); }
/// ```
fn open_event_log(path: &Path) -> Result<File> {
    return OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
        .with_context(|| format!("opening speech record log {}", path.display()));
}

/// Appends one event line to the log file.
///
/// What:
///      `fn append_event(log: &mut File, event: &SpeechLogEvent) -> Result<()>`.
/// Why:
///       A reader polling the file sees the whole line after this write returns.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function appendEvent(log: FileHandle, event: SpeechLogEvent): void {
///   writeSync(log.fd, encodeEvent(event));
/// }
/// ```
fn append_event(
    log: &mut File,
    event: &SpeechLogEvent,
) -> Result<()> {
    let line = encode_event(event);
    return log
        .write_all(line.as_bytes())
        .with_context(|| format!("appending speech record event {event:?}"));
}

/// Records one audible forwarding failure and returns its error.
///
/// What:
///      `fn record_audible_result(log: &mut File, result: Result<()>) -> Result<()>`.
/// Why:
///       Appending an error event makes startup,
///  the session poll,
///  and `speech` reads report the named speech service instead of silence.
///
/// # Errors
///
/// Fails on a log write error or with the forwarding failure itself.
fn record_audible_result(
    log: &mut File,
    result: Result<()>,
) -> Result<()> {
    match result {
        Ok(()) => return Ok(()),
        Err(error) => {
            let message = format!("{error:#}");
            append_event(
                log,
                &SpeechLogEvent::Error {
                    message,
                },
            )?;
            return Err(error);
        }
    }
}

/// Handles one speaking command after its command line was read.
///
/// What:
///      `fn handle_speak(...) -> Result<HoldResult>`.
///  Reads the message,
///  records its begin,
///  forwards it when audible voice is on,
///  announces speaking,
///  and waits until the hold expires or `STOP`,
///      `PAUSE`,
///      or `QUIT` arrives.
/// Why:
///       Holding the message for a speech-like time lets a later message or a cancel stop it,
///  which is what makes interruption records possible.
///
/// # Errors
///
/// Fails on stdin,
///  log write,
///  or speech service forwarding errors.
fn handle_speak(
    configuration: &RecordingModuleConfiguration,
    log: &mut File,
    receiver: &mpsc::Receiver<std::io::Result<String>>,
    next_sequence: &mut u64,
    audible: &mut Option<AudibleSpeechService>,
) -> Result<HoldResult> {
    emit_protocol("202 OK RECEIVING MESSAGE\n")?;
    let delivered = read_message_text(receiver)?;
    let text = clean_delivered_text(&delivered);
    let hold = hold_duration(configuration, &text);
    let sequence = *next_sequence;
    *next_sequence = (*next_sequence).saturating_add(1);
    append_event(
        log,
        &SpeechLogEvent::Begin {
            sequence,
            at_ms: current_unix_milliseconds(),
            text: text.clone(),
        },
    )?;
    if let Some(service) = audible.as_mut() {
        record_audible_result(log, service.speak(text.as_str()))?;
    }
    emit_protocol("200 OK SPEAKING\n")?;
    emit_protocol("701 BEGIN\n")?;
    let deadline = Instant::now() + hold;
    loop {
        let remaining = deadline.saturating_duration_since(Instant::now());
        if remaining.is_zero() {
            append_event(
                log,
                &SpeechLogEvent::End {
                    sequence,
                    at_ms: current_unix_milliseconds(),
                },
            )?;
            emit_protocol("702 END\n")?;
            return Ok(HoldResult::Continue);
        }
        match receiver.recv_timeout(remaining) {
            Ok(Ok(line)) => match command_word(&line) {
                "STOP" => {
                    append_event(
                        log,
                        &SpeechLogEvent::Stop {
                            sequence,
                            at_ms: current_unix_milliseconds(),
                        },
                    )?;
                    if let Some(service) = audible.as_mut() {
                        record_audible_result(log, service.stop())?;
                    }
                    emit_protocol("703 STOP\n")?;
                    return Ok(HoldResult::Continue);
                }
                "PAUSE" => {
                    append_event(
                        log,
                        &SpeechLogEvent::Stop {
                            sequence,
                            at_ms: current_unix_milliseconds(),
                        },
                    )?;
                    if let Some(service) = audible.as_mut() {
                        record_audible_result(log, service.stop())?;
                    }
                    emit_protocol("704 PAUSE\n")?;
                    return Ok(HoldResult::Continue);
                }
                "QUIT" => {
                    append_event(
                        log,
                        &SpeechLogEvent::Stop {
                            sequence,
                            at_ms: current_unix_milliseconds(),
                        },
                    )?;
                    emit_protocol("210 OK QUIT\n")?;
                    return Ok(HoldResult::Quit);
                }
                // speech-dispatcher asks for voices at any time and waits for the answer.
                other if other.starts_with("LIST VOICES") => emit_protocol(VOICE_LIST_REPLY)?,
                _other => {}
            },
            Ok(Err(error)) => {
                return Err(error)
                    .context("reading speech-dispatcher module command while speaking");
            }
            Err(RecvTimeoutError::Timeout) => {
                append_event(
                    log,
                    &SpeechLogEvent::End {
                        sequence,
                        at_ms: current_unix_milliseconds(),
                    },
                )?;
                emit_protocol("702 END\n")?;
                return Ok(HoldResult::Continue);
            }
            Err(RecvTimeoutError::Disconnected) => {
                bail!("speech-dispatcher closed the module pipe while a message was speaking");
            }
        }
    }
}

/// What `handle_speak` asks the module loop to do next.
///
/// What:
///      `enum HoldResult { Continue, Quit }`.
/// Why:
///       `QUIT` can arrive during a hold and must end the module loop instead of continuing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type HoldResult = 'continue' | 'quit';
/// ```
enum HoldResult {
    /// The message ended or stopped and the loop should read the next command.
    Continue,
    /// `speech-dispatcher` asked the module to exit.
    Quit,
}

/// Runs the module protocol loop until `QUIT` or the stdin pipe closes.
///
/// What:
///      `fn run_module(configuration: &RecordingModuleConfiguration) -> Result<ExitCode>`.
/// Why:
///       This is the whole hidden module process after configuration is read.
///
/// # Errors
///
/// Fails on protocol,
///  log,
///  or stdin errors.
pub(super) fn run_module(configuration: &RecordingModuleConfiguration) -> Result<ExitCode> {
    let mut log = open_event_log(&configuration.record_file)?;
    let mut audible: Option<AudibleSpeechService> = match configuration.audible_service.as_deref() {
        Some(address) => match AudibleSpeechService::connect(address) {
            Ok(service) => Some(service),
            Err(error) => {
                let message = format!("{error:#}");
                append_event(
                    &mut log,
                    &SpeechLogEvent::Error {
                        message,
                    },
                )?;
                return Err(error);
            }
        },
        None => None,
    };
    let process_number = std::process::id();
    append_event(
        &mut log,
        &SpeechLogEvent::Ready {
            pid: process_number,
            at_ms: current_unix_milliseconds(),
        },
    )?;
    let receiver = start_stdin_line_reader()?;
    let Some(initial) = receive_line(&receiver)? else {
        bail!("speech-dispatcher closed the module pipe before INIT");
    };
    if command_word(&initial) != "INIT" {
        bail!(
            "speech-dispatcher module did not start with INIT but with {:?}",
            command_word(&initial),
        );
    }
    emit_protocol("299 OK LOADED SUCCESSFULLY\n")?;
    let mut next_sequence: u64 = 1;
    loop {
        let Some(line) = receive_line(&receiver)? else {
            return Ok(ExitCode::from(1));
        };
        let word = command_word(&line);
        if word == "SET" {
            emit_protocol("203 OK RECEIVING SETTINGS\n")?;
            read_parameter_block(&receiver)?;
            emit_protocol("203 OK SETTINGS RECEIVED\n")?;
        } else if word == "AUDIO" {
            handle_audio(&receiver)?;
        } else if word == "LOGLEVEL" {
            emit_protocol("207 OK RECEIVING LOGLEVEL SETTINGS\n")?;
            read_parameter_block(&receiver)?;
            emit_protocol("203 OK LOGLEVEL SET\n")?;
        } else if word.starts_with("LIST VOICES") {
            emit_protocol(VOICE_LIST_REPLY)?;
        } else if word == "SPEAK" || word == "CHAR" || word == "KEY" || word == "SOUND_ICON" {
            if matches!(
                handle_speak(
                    configuration,
                    &mut log,
                    &receiver,
                    &mut next_sequence,
                    &mut audible
                )?,
                HoldResult::Quit
            ) {
                return Ok(ExitCode::SUCCESS);
            }
        } else if word == "STOP" || word == "PAUSE" {
            // A stop when nothing is speaking needs no reply; the server already knows it asked.
        } else if word == "QUIT" {
            emit_protocol("210 OK QUIT\n")?;
            return Ok(ExitCode::SUCCESS);
        } else if word.is_empty() {
            // The trailing newline after a message terminator can arrive as an empty line.
        } else {
            emit_protocol("300 ERR UNKNOWN COMMAND\n")?;
        }
    }
}
