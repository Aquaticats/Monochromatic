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

/// What:
///      `mod parsing_the_module_configuration;`.
///  Declares the module that parses the recording module's configuration file.
/// Why:
///       Keeps configuration key validation out of the module root.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as parsingTheModuleConfiguration from "./speech_recording_module/parsing_the_module_configuration";
/// ```
mod parsing_the_module_configuration;

/// What:
///      `mod module_protocol_lines_and_replies;`.
///  Declares the module that reads module protocol lines and writes replies.
/// Why:
///       Keeps stdin line reading and parameter block handling out of the module root.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as moduleProtocolLinesAndReplies from "./speech_recording_module/module_protocol_lines_and_replies";
/// ```
mod module_protocol_lines_and_replies;

/// What:
///      `mod speaking_a_message_and_logging_events;`.
///  Declares the module that holds a spoken message and appends its log events.
/// Why:
///       Keeps the speaking hold,
///  protocol loop,
///  and event log writes out of the module root.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as speakingAMessageAndLoggingEvents from "./speech_recording_module/speaking_a_message_and_logging_events";
/// ```
mod speaking_a_message_and_logging_events;

/// Imports the OS path type for the module configuration path.
use std::ffi::OsStr;

/// Imports `Command`'s exit status type for the module's process result.
use std::process::ExitCode;

/// Imports `Path` and `PathBuf` for the event log path in the module configuration.
use std::path::{
    Path,
    PathBuf,
};

/// Imports the duration type for hold timing.
use std::time::Duration;

/// Imports shared error context and the result channel.
use anyhow::{
    Context,
    Result,
    bail,
};

/// Imports configuration parsing for the module entry point.
use self::parsing_the_module_configuration::parse_configuration;

/// Imports the protocol loop for the module entry point.
use self::speaking_a_message_and_logging_events::run_module;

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

/// Configuration key naming the canonical user speech service address.
///
/// What:
///      `const AUDIBLE_SERVICE_KEY: &str = "audible-service";`.
/// Why:
///       An empty value means audible voice is off,
///  and a canonical address means the module forwards each utterance there after recording.
const AUDIBLE_SERVICE_KEY: &str = "audible-service";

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
///  Holds the event log path,
///  the three hold timing values,
///  and the optional canonical user speech service address.
/// Why:
///       The session writes this file beside the socket and the module reads it once at startup.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RecordingModuleConfiguration = {
///   recordFile: string; minimumHoldMs: number; holdMsPerCharacter: number; maximumHoldMs: number;
///   audibleService?: string;
/// };
/// ```
#[derive(Debug)]
pub(crate) struct RecordingModuleConfiguration {
    /// File the module appends its ready,
    ///  begin,
    ///  end,
    ///  stop,
    ///  and error lines to.
    pub(crate) record_file: PathBuf,
    /// Shortest hold in milliseconds.
    pub(crate) minimum_hold_ms: u64,
    /// Additional hold per character in milliseconds.
    pub(crate) hold_ms_per_character: u64,
    /// Longest hold in milliseconds.
    pub(crate) maximum_hold_ms: u64,
    /// Canonical user speech service address when audible voice is enabled.
    pub(crate) audible_service: Option<String>,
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
    audible_service: Option<&str>,
) -> String {
    let audible_text = audible_service.unwrap_or("");
    return format!(
        "{RECORD_FILE_KEY}={}\n{MINIMUM_HOLD_KEY}={minimum_hold_ms}\n{HOLD_PER_CHARACTER_KEY}={hold_ms_per_character}\n{MAXIMUM_HOLD_KEY}={maximum_hold_ms}\n{AUDIBLE_SERVICE_KEY}={audible_text}\n",
        record_file.display(),
    );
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
