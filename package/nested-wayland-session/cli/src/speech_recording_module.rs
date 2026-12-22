//! The hidden speech-dispatcher output module that records every utterance.
//!
//! `speech-dispatcher` starts output modules as child processes and speaks a line protocol over
//!  their stdin and stdout.
//! This module runs from the same shipped binary,
//!  selected before the command-line parser by
//!  [`SPEECH_RECORDING_MODULE_VARIABLE`],
//!  and never passes client text through a shell.
//! It accepts a message,
//!  reports `701 BEGIN`,
//!  holds it for a speech-like duration so a follow-up message can interrupt it,
//!  and reports `702 END` or `703 STOP`.
//! Each begin,
//!  end,
//!  and stop is appended to the event log under the private speech directory.

/// Imports the OS path type for the module configuration path.
use std::ffi::OsStr;

/// Imports `Path` and `PathBuf` for the event log path in the module configuration.
use std::path::{
    Path,
    PathBuf,
};

/// Imports the channel the stdin reader thread sends lines through.
use std::sync::mpsc;

/// Imports the channel timeout error to distinguish periodic timeouts from a closed pipe.
use std::sync::mpsc::RecvTimeoutError;

/// Imports `Command`'s exit status type for the module's process result.
use std::process::ExitCode;

/// Imports the time types used for the hold deadline and event timestamps.
use std::time::{
    Duration,
    Instant,
    SystemTime,
    UNIX_EPOCH,
};

/// Imports file opening and buffered line reading for the module protocol.
use std::fs::{
    File,
    OpenOptions,
};

/// Imports `BufRead`,
/// `Read`,
/// and `Write` for stdin lines,
/// record appends,
/// and protocol replies.
use std::io::{
    BufRead,
    BufReader,
    Write,
};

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

/// Environment variable that switches the shaded binary into the recording module role.
///
/// What:
///      `pub const SPEECH_RECORDING_MODULE_VARIABLE: &str = "__MONOCHROMATIC_SPEECH_RECORDING_MODULE";`.
/// Why:
///       `speech-dispatcher` starts an output module with only the program path and the
///  configuration path as arguments,
///  so an inherited environment marker selects this hidden mode before clap parses arguments.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SPEECH_RECORDING_MODULE_VARIABLE = '__MONOCHROMATIC_SPEECH_RECORDING_MODULE';
/// ```
pub const SPEECH_RECORDING_MODULE_VARIABLE: &str = "__MONOCHROMATIC_SPEECH_RECORDING_MODULE";

/// Configuration key naming the append-only event log file.
///
/// What:
///      `const RECORD_FILE_KEY: &str = "record-file";`.
/// Why:
///       The session writes this key and the module parses it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const RECORD_FILE_KEY = 'record-file';
/// ```
const RECORD_FILE_KEY: &str = "record-file";

/// Configuration key naming the shortest hold in milliseconds.
///
/// What:
///      `const MINIMUM_HOLD_KEY: &str = "minimum-hold-ms";`.
/// Why:
///       Short utterances still occupy the synthesizer long enough for the next message to interrupt them.
const MINIMUM_HOLD_KEY: &str = "minimum-hold-ms";

/// Configuration key naming the speech time added per character in milliseconds.
///
/// What:
///      `const HOLD_PER_CHARACTER_KEY: &str = "hold-ms-per-character";`.
/// Why:
///       Longer utterances hold longer,
///      matching the time speech would take.
const HOLD_PER_CHARACTER_KEY: &str = "hold-ms-per-character";

/// Configuration key naming the longest hold in milliseconds.
///
/// What:
///      `const MAXIMUM_HOLD_KEY: &str = "maximum-hold-ms";`.
/// Why:
///       A long utterance must still end so a quiet read finishes in a test.
const MAXIMUM_HOLD_KEY: &str = "maximum-hold-ms";

/// Shortest time one recorded message is held,
/// in milliseconds.
///
/// What:
///      `pub(crate) const MINIMUM_HOLD_MILLISECONDS: u64 = 200;`.
/// Why:
///       Even a short word occupies the module briefly so a rapid second message interrupts it.
pub(crate) const MINIMUM_HOLD_MILLISECONDS: u64 = 200;

/// Speech time added per spoken character,
/// in milliseconds.
///
/// What:
///      `pub(crate) const HOLD_MILLISECONDS_PER_CHARACTER: u64 = 25;`.
/// Why:
///       A typical utterance of twenty to forty characters then lasts half a second to a second,
///  enough for an interruption to arrive while speech is active.
pub(crate) const HOLD_MILLISECONDS_PER_CHARACTER: u64 = 25;

/// Longest time one recorded message is held,
/// in milliseconds.
///
/// What:
///      `pub(crate) const MAXIMUM_HOLD_MILLISECONDS: u64 = 1500;`.
/// Why:
///       A long message is still bounded so a quiet read finishes quickly.
pub(crate) const MAXIMUM_HOLD_MILLISECONDS: u64 = 1500;

/// The parsed configuration of one recording module process.
///
/// What:
///      `pub(crate) struct RecordingModuleConfiguration { ... }`.
///  Holds the event log path and the three hold timing values.
/// Why:
///       The session writes this file beside the socket and the module reads it once at startup.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RecordingModuleConfiguration = {
///   recordFile: string; minimumHoldMs: number; holdMsPerCharacter: number; maximumHoldMs: number;
/// };
/// ```
#[derive(Debug)]
pub(crate) struct RecordingModuleConfiguration {
    /// File the module appends its ready,
    ///  begin,
    ///  end,
    ///  and stop lines to.
    pub(crate) record_file: PathBuf,
    /// Shortest hold in milliseconds.
    pub(crate) minimum_hold_ms: u64,
    /// Additional hold per character in milliseconds.
    pub(crate) hold_ms_per_character: u64,
    /// Longest hold in milliseconds.
    pub(crate) maximum_hold_ms: u64,
}

/// Formats the module configuration file the session writes for `speech-dispatcher`.
///
/// What:
///      `pub(crate) fn recording_module_configuration_text(...) -> String`.
///  One `key=value` line per setting.
/// Why:
///       The session and the module use the same keys,
///  so the file cannot drift from its parser.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function configText(recordFile: string): string {
///   return `record-file=${recordFile}\nminimum-hold-ms=...\n...`;
/// }
/// ```
pub(crate) fn recording_module_configuration_text(
    record_file: &Path,
    minimum_hold_ms: u64,
    hold_ms_per_character: u64,
    maximum_hold_ms: u64,
) -> String {
    return format!(
        "{RECORD_FILE_KEY}={}\n{MINIMUM_HOLD_KEY}={minimum_hold_ms}\n{HOLD_PER_CHARACTER_KEY}={hold_ms_per_character}\n{MAXIMUM_HOLD_KEY}={maximum_hold_ms}\n",
        record_file.display(),
    );
}

/// Parses the recording module configuration file.
///
/// What:
///      `fn parse_configuration(text: &str) -> Result<RecordingModuleConfiguration>`.
///  Reads the four `key=value` lines and validates the hold bounds.
/// Why:
///       A malformed or missing setting must fail startup with a clear error rather than
///  record into the wrong place or hold forever.
///
/// # Errors
///
/// Fails when a required key is missing,
///  a number is not a positive decimal,
///  or the minimum exceeds the maximum.
fn parse_configuration(text: &str) -> Result<RecordingModuleConfiguration> {
    let mut record_file: Option<PathBuf> = None;
    let mut minimum_hold_ms: Option<u64> = None;
    let mut hold_ms_per_character: Option<u64> = None;
    let mut maximum_hold_ms: Option<u64> = None;
    for line in text.lines() {
        if line.trim().is_empty() {
            continue;
        }
        let Some((key, value)) = line.split_once('=') else {
            bail!("recording module configuration line has no '=': {line:?}");
        };
        match key {
            RECORD_FILE_KEY => record_file = Some(PathBuf::from(value)),
            MINIMUM_HOLD_KEY => minimum_hold_ms = Some(parse_decimal(value, key)?),
            HOLD_PER_CHARACTER_KEY => hold_ms_per_character = Some(parse_decimal(value, key)?),
            MAXIMUM_HOLD_KEY => maximum_hold_ms = Some(parse_decimal(value, key)?),
            other => bail!("recording module configuration has unknown key {other:?}"),
        }
    }
    let resolved_record_file =
        record_file.context("recording module configuration is missing record-file")?;
    if resolved_record_file.as_os_str().is_empty() {
        bail!("recording module configuration record-file is empty");
    }
    let configuration = RecordingModuleConfiguration {
        record_file: resolved_record_file,
        minimum_hold_ms: minimum_hold_ms
            .context("recording module configuration is missing minimum-hold-ms")?,
        hold_ms_per_character: hold_ms_per_character
            .context("recording module configuration is missing hold-ms-per-character")?,
        maximum_hold_ms: maximum_hold_ms
            .context("recording module configuration is missing maximum-hold-ms")?,
    };
    if configuration.minimum_hold_ms == 0 {
        bail!("recording module minimum-hold-ms must be greater than zero");
    }
    if configuration.minimum_hold_ms > configuration.maximum_hold_ms {
        bail!(
            "recording module minimum-hold-ms {} exceeds maximum-hold-ms {}",
            configuration.minimum_hold_ms,
            configuration.maximum_hold_ms,
        );
    }
    return Ok(configuration);
}

/// Parses one non-negative decimal configuration value.
///
/// What:
///      `fn parse_decimal(value: &str, key: &str) -> Result<u64>`.
/// Why:
///       Hold settings are non-negative integers in milliseconds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function parseDecimal(value: string, key: string): number {
///   if (!/^[0-9]+$/.test(value)) throw new Error(`bad ${key}`);
///   return Number(value);
/// }
/// ```
fn parse_decimal(
    value: &str,
    key: &str,
) -> Result<u64> {
    if value.is_empty() || !value.bytes().all(|byte| return byte.is_ascii_digit()) {
        bail!("recording module configuration {key} has invalid value {value:?}");
    }
    return value
        .parse::<u64>()
        .with_context(|| format!("parsing recording module configuration {key}"));
}

/// Computes how long one cleaned utterance is held.
///
/// What:
///      `fn hold_duration(configuration: &RecordingModuleConfiguration, text: &str) -> Duration`.
///  The minimum plus the per-character time,
///  capped at the maximum.
/// Why:
///       A message must stay active long enough for a rapid replacement or cancel to stop it
///  before its natural end.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function holdDuration(config, text): Duration {
///   const ms = Math.min(config.maximumHoldMs,
///     Math.max(config.minimumHoldMs, config.minimumHoldMs + text.length * config.holdMsPerCharacter));
///   return ms;
/// }
/// ```
fn hold_duration(
    configuration: &RecordingModuleConfiguration,
    text: &str,
) -> Duration {
    let characters = u64::try_from(text.chars().count()).unwrap_or(u64::MAX);
    let extended = configuration
        .minimum_hold_ms
        .saturating_add(characters.saturating_mul(configuration.hold_ms_per_character));
    let milliseconds = extended.min(configuration.maximum_hold_ms);
    return Duration::from_millis(milliseconds.max(configuration.minimum_hold_ms));
}

/// Returns the current wall-clock time in Unix milliseconds.
///
/// What:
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

/// Writes one protocol line to stdout and flushes it.
///
/// What:
///      `fn emit_protocol(text: &str) -> Result<()>`.
/// Why:
///       `speech-dispatcher` reads each reply immediately,
///  so a buffered line would stall the client.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function emitProtocol(text: string): void { stdout.write(text); }
/// ```
fn emit_protocol(text: &str) -> Result<()> {
    let stdout = std::io::stdout();
    let mut handle = stdout.lock();
    handle
        .write_all(text.as_bytes())
        .context("writing to the speech-dispatcher module protocol")?;
    return handle
        .flush()
        .context("flushing the speech-dispatcher module protocol");
}

/// Asks the kernel to kill this module when the `speech-dispatcher` parent ends.
///
/// What:
///      `fn end_with_the_dispatcher() -> Result<()>`.
/// Why:
///       The supervisor kills `speech-dispatcher` on session death,
///  and this signal makes the module end with its parent even when the parent gets `SIGKILL`.
///
/// # Errors
///
/// Fails when the process has no parent left or the kernel refuses the signal.
fn end_with_the_dispatcher() -> Result<()> {
    // What: `libc::getppid()` reads the parent process number as the C signed integer type.
    // Why:  Reading it before and after `prctl` closes the race where the parent dies in between.
    let parent = unsafe { libc::getppid() };
    if parent <= 1 {
        bail!("the speech recording module has no speech-dispatcher parent");
    }
    // What: `libc::prctl(PR_SET_PDEATHSIG, SIGKILL, ...)` asks the kernel to send SIGKILL to
    //       this process when its parent ends.
    // Why:  SIGKILL cannot be caught or ignored, so the module cannot outlive speech-dispatcher.
    let set = unsafe { libc::prctl(libc::PR_SET_PDEATHSIG, libc::SIGKILL, 0, 0, 0) };
    if set != 0 {
        return Err(std::io::Error::last_os_error())
            .context("setting the speech recording module parent-death signal");
    }
    if unsafe { libc::getppid() } != parent {
        bail!("speech-dispatcher ended before the recording module set its parent-death signal");
    }
    return Ok(());
}

/// Starts the thread that reads stdin lines into a channel.
///
/// What:
///      `fn start_stdin_line_reader() -> Result<mpsc::Receiver<std::io::Result<String>>>`.
/// Why:
///       The main module loop must wait for a hold deadline and still receive `STOP` or `QUIT`
///  immediately;
///  a channel with a receive timeout allows both without a second protocol parser.
///
/// # Errors
///
/// Fails when the reader thread cannot be started.
fn start_stdin_line_reader() -> Result<mpsc::Receiver<std::io::Result<String>>> {
    let (sender, receiver) = mpsc::channel();
    std::thread::Builder::new()
        .name("speech-module-stdin".to_owned())
        .spawn(move || {
            let stdin = std::io::stdin();
            let mut reader = BufReader::new(stdin.lock());
            loop {
                let mut line = String::new();
                match reader.read_line(&mut line) {
                    Ok(0) => return,
                    Ok(_) => {
                        if sender.send(Ok(line)).is_err() {
                            return;
                        }
                    }
                    Err(error) => {
                        let sent = sender.send(Err(error));
                        if sent.is_err() {
                            return;
                        }
                        return;
                    }
                }
            }
        })
        .context("starting the speech recording module stdin reader")?;
    return Ok(receiver);
}

/// Receives one stdin line,
/// blocking until it arrives.
///
/// What:
///      `fn receive_line(receiver: &mpsc::Receiver<std::io::Result<String>>) -> Result<Option<String>>`.
///  Returns `None` when the pipe closed.
/// Why:
///       Commands outside a hold wait indefinitely for `speech-dispatcher`.
///
/// # Errors
///
/// Fails when reading stdin reported an error.
fn receive_line(receiver: &mpsc::Receiver<std::io::Result<String>>) -> Result<Option<String>> {
    return match receiver.recv() {
        Ok(Ok(line)) => Ok(Some(line)),
        Ok(Err(error)) => Err(error).context("reading a speech-dispatcher module command"),
        Err(_disconnected) => Ok(None),
    };
}

/// Returns the command word of one protocol line without its line ending.
///
/// What:
///      `fn command_word(line: &str) -> &str`.
/// Why:
///       `speech-dispatcher` sends `STOP\n`,
///      `QUIT\n`,
///      and space-separated `LIST VOICES` lines.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function commandWord(line: string): string { return line.trimEnd(); }
/// ```
fn command_word(line: &str) -> &str {
    return line.trim_end_matches(['\r', '\n']);
}

/// Reads parameter lines up to and including the terminating `.` line.
///
/// What:
///      `fn read_parameter_block(receiver: &mpsc::Receiver<std::io::Result<String>>) -> Result<Vec<String>>`.
/// Why:
///       `SET`,
///      `AUDIO`,
///      and `LOGLEVEL` each send a block ended by `.\n`;
///  reading the block keeps the next command aligned.
///
/// # Errors
///
/// Fails on a stdin error or an unexpected end of pipe before the terminator.
fn read_parameter_block(receiver: &mpsc::Receiver<std::io::Result<String>>) -> Result<Vec<String>> {
    let mut parameters: Vec<String> = Vec::new();
    loop {
        let Some(line) = receive_line(receiver)? else {
            bail!("speech-dispatcher closed the module pipe inside a parameter block");
        };
        let word = command_word(&line);
        if word == "." {
            return Ok(parameters);
        }
        parameters.push(word.to_owned());
    }
}

/// Reads the message text of `SPEAK`,
/// `CHAR`,
/// `KEY`,
/// or `SOUND_ICON`.
///
/// What:
///      `fn read_message_text(receiver: &mpsc::Receiver<std::io::Result<String>>) -> Result<String>`.
///  Removes the doubled leading dot `speech-dispatcher` adds and the final newline,
///  as the reference module's `cmd_speak` does.
/// Why:
///       The client's text may contain lines beginning with a dot and spans several lines.
///
/// # Errors
///
/// Fails on a stdin error or an unexpected end of pipe before the terminator.
fn read_message_text(receiver: &mpsc::Receiver<std::io::Result<String>>) -> Result<String> {
    let mut text = String::new();
    loop {
        let Some(line) = receive_line(receiver)? else {
            bail!("speech-dispatcher closed the module pipe inside a message");
        };
        if command_word(&line) == "." {
            if text.ends_with('\n') {
                text.pop();
            }
            return Ok(text);
        }
        if let Some(rest) = line.strip_prefix('.') {
            text.push_str(rest);
        } else {
            text.push_str(&line);
        }
    }
}

/// Handles the `AUDIO` command block and reports whether the module refuses server-side audio.
///
/// What:
///      `fn handle_audio(receiver: &mpsc::Receiver<std::io::Result<String>>) -> Result<()>`.
///  Rejects an `audio_output_method=server` block so `speech-dispatcher` uses its module-local
///  audio path with no audio device open,
///  and accepts the follow-up block without opening any device.
/// Why:
///       Accepting server audio makes `speech-dispatcher` open the host's real audio device
///  even though this module sends no samples;
///  a recording module must make no sound and touch no host audio.
///
/// # Errors
///
/// Fails on a stdin error or an unexpected end of pipe.
fn handle_audio(receiver: &mpsc::Receiver<std::io::Result<String>>) -> Result<()> {
    emit_protocol("207 OK RECEIVING AUDIO SETTINGS\n")?;
    let parameters = read_parameter_block(receiver)?;
    let server_audio = parameters
        .iter()
        .any(|parameter| return parameter == "audio_output_method=server");
    if server_audio {
        emit_protocol("303 ERROR INVALID PARAMETER OR VALUE\n")?;
        return Ok(());
    }
    emit_protocol("203 OK AUDIO INITIALIZED\n")?;
    return Ok(());
}

/// Handles one speaking command after its command line was read.
///
/// What:
///      `fn handle_speak(...) -> Result<HoldResult>`.
///  Reads the message,
///  records its begin,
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
/// Fails on stdin or log write errors.
fn handle_speak(
    configuration: &RecordingModuleConfiguration,
    log: &mut File,
    receiver: &mpsc::Receiver<std::io::Result<String>>,
    next_sequence: &mut u64,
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
            text,
        },
    )?;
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
fn run_module(configuration: &RecordingModuleConfiguration) -> Result<ExitCode> {
    let mut log = open_event_log(&configuration.record_file)?;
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
            emit_protocol("200-recorder\ten-US\tnone\n200 OK VOICE LIST SENT\n")?;
        } else if word == "SPEAK" || word == "CHAR" || word == "KEY" || word == "SOUND_ICON" {
            if matches!(
                handle_speak(configuration, &mut log, &receiver, &mut next_sequence)?,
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

/// Runs the hidden recording module for the configuration file `speech-dispatcher` passed.
///
/// What:
///      `pub fn run_for_configuration(configuration_path: &OsStr) -> Result<ExitCode>`.
///  Reads the configuration,
///  installs the module's parent-death signal,
///  and runs the protocol loop.
/// Why:
///       `main` calls this when [`SPEECH_RECORDING_MODULE_VARIABLE`] is set,
///  before clap parses the normal command line.
///
/// # Errors
///
/// Fails when the configuration cannot be read or parsed,
///  or the module protocol fails.
pub fn run_for_configuration(configuration_path: &OsStr) -> Result<ExitCode> {
    end_with_the_dispatcher()?;
    let path = Path::new(configuration_path);
    let text = std::fs::read_to_string(path)
        .with_context(|| format!("reading recording module configuration {}", path.display()))?;
    let configuration = parse_configuration(&text)?;
    return run_module(&configuration);
}

/// Unit tests for module configuration and hold timing.
#[cfg(test)]
#[path = "speech_recording_module_tests.rs"]
mod tests;
