//! Parses the `speech` control command:
//!  `speech --since N --quiet-ms M [--timeout-ms T] [--unregistered-app=status]`.

/// Imports the command type shared with the rest of the protocol.
use super::Command;

/// How long a speech read may wait for quiet when `--timeout-ms` is omitted.
///
/// What:
///      `pub const DEFAULT_SPEECH_TIMEOUT_MS: u64 = 15_000`.
/// Why:
///       The recording module holds one message at most 1500 ms (`MAXIMUM_HOLD_MILLISECONDS`),
///  a speech read usually clears in a couple of seconds,
///  and 15 s still bounds a stalled helper or an endless stream of announcements.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const DEFAULT_SPEECH_TIMEOUT_MS = 15000;
/// ```
pub const DEFAULT_SPEECH_TIMEOUT_MS: u64 = 15_000;

/// Largest timeout a speech read accepts,
/// matching the other control-command waits.
const MAXIMUM_SPEECH_TIMEOUT_MS: u64 = 600_000;

/// Largest quiet window a speech read accepts,
/// matching the other control-command waits.
const MAXIMUM_SPEECH_QUIET_MS: u64 = 600_000;

/// One parsed `speech` read request.
///
/// What:
///      `pub struct SpeechRequest { ... }`.
///  Holds the sequence to read after,
///  the minimum quiet time,
///  the timeout,
///  and whether a missing application answers a status instead of an error.
/// Why:
///       The control layer needs the four values together on every timer poll.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type SpeechRequest = { afterSequence: number; quietMs: number; timeoutMs: number; unregisteredAppStatus: boolean };
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SpeechRequest {
    /// Return only utterances whose sequence number is greater than this.
    pub after_sequence: u64,
    /// Minimum time from the call,
    ///  and quiet time since the last speech event,
    ///  before the read answers.
    pub quiet_ms: u64,
    /// Timeout after which the read answers `err`.
    pub timeout_ms: u64,
    /// Answer `ok status=unregistered` instead of an error when no hosted app registered.
    pub unregistered_app_status: bool,
}

/// Parses one unsigned decimal option value.
///
/// What:
///      `fn parse_number(value: &str, option: &str) -> Result<u64, String>`.
/// Why:
///       Every numeric speech option is a non-negative whole number with one error shape.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function parseNumber(value: string, option: string): number {
///   if (!/^\d+$/.test(value)) throw new Error(`speech ${option} is not a whole number: ${value}`);
///   return Number(value);
/// }
/// ```
fn parse_number(
    value: &str,
    option: &str,
) -> Result<u64, String> {
    if value.is_empty() || !value.bytes().all(|byte| return byte.is_ascii_digit()) {
        return Err(format!(
            "speech {option} is not a whole number: {value}"
        ));
    }
    return match value.parse::<u64>() {
        Ok(number) => Ok(number),
        Err(_) => Err(format!(
            "speech {option} is not a whole number in range: {value}"
        )),
    };
}

/// Parses a bounded numeric option and records that it was given.
fn assign_number(
    option: &str,
    value: Option<&str>,
    minimum: u64,
    maximum: u64,
    slot: &mut Option<u64>,
) -> Result<(), String> {
    let Some(raw) = value else {
        return Err(format!("speech {option} needs a number"));
    };
    if slot.is_some() {
        return Err(format!("speech option {option} was given twice"));
    }
    let parsed = parse_number(raw, option)?;
    if parsed < minimum || parsed > maximum {
        return Err(format!(
            "speech {option} must be from {minimum} to {maximum}, got: {parsed}"
        ));
    }
    *slot = Some(parsed);
    return Ok(());
}

/// Parses the tokens after the `speech` verb.
///
/// What:
///      `pub(super) fn parse(tokens: &mut std::str::SplitWhitespace) -> Result<Command, String>`.
///  Accepts `--since N`,
///  `--quiet-ms M`,
///  `--timeout-ms T`,
///  and `--unregistered-app=status`,
///  in separated or `--option=value` spelling,
///  in any order.
/// Why:
///       The decision writes `speech --since N --quiet-ms M`;
///  requiring both names the values a caller must supply instead of guessing a quiet time.
///
/// # Errors
///
/// Fails when an option is unknown,
///  repeated,
///  missing its value,
///  not a whole number,
///  out of range,
///  or when `--since` or `--quiet-ms` is absent.
pub(super) fn parse(
    tokens: &mut std::str::SplitWhitespace,
) -> Result<Command, String> {
    let mut since: Option<u64> = None;
    let mut quiet: Option<u64> = None;
    let mut timeout: Option<u64> = None;
    let mut unregistered_status = false;
    while let Some(token) = tokens.next() {
        if token == "--since" {
            assign_number("--since", tokens.next(), 0, u64::MAX, &mut since)?;
        } else if let Some(value) = token.strip_prefix("--since=") {
            assign_number("--since", Some(value), 0, u64::MAX, &mut since)?;
        } else if token == "--quiet-ms" {
            assign_number(
                "--quiet-ms",
                tokens.next(),
                0,
                MAXIMUM_SPEECH_QUIET_MS,
                &mut quiet,
            )?;
        } else if let Some(value) = token.strip_prefix("--quiet-ms=") {
            assign_number(
                "--quiet-ms",
                Some(value),
                0,
                MAXIMUM_SPEECH_QUIET_MS,
                &mut quiet,
            )?;
        } else if token == "--timeout-ms" {
            assign_number(
                "--timeout-ms",
                tokens.next(),
                1,
                MAXIMUM_SPEECH_TIMEOUT_MS,
                &mut timeout,
            )?;
        } else if let Some(value) = token.strip_prefix("--timeout-ms=") {
            assign_number(
                "--timeout-ms",
                Some(value),
                1,
                MAXIMUM_SPEECH_TIMEOUT_MS,
                &mut timeout,
            )?;
        } else if token == "--unregistered-app=status" {
            if unregistered_status {
                return Err("speech option --unregistered-app was given twice".to_string());
            }
            unregistered_status = true;
        } else if let Some(value) = token.strip_prefix("--unregistered-app=") {
            return Err(format!(
                "speech --unregistered-app={value} is not supported; only --unregistered-app=status"
            ));
        } else {
            return Err(format!(
                "speech does not take {token}; its options are --since, --quiet-ms, --timeout-ms and --unregistered-app=status"
            ));
        }
    }
    let Some(after_sequence) = since else {
        return Err("speech requires --since N".to_string());
    };
    let Some(quiet_ms) = quiet else {
        return Err("speech requires --quiet-ms M".to_string());
    };
    return Ok(Command::Speech(SpeechRequest {
        after_sequence,
        quiet_ms,
        timeout_ms: timeout.unwrap_or(DEFAULT_SPEECH_TIMEOUT_MS),
        unregistered_app_status: unregistered_status,
    }));
}

/// Unit tests for the speech command parser.
#[cfg(test)]
#[path = "protocol_speech_tests.rs"]
mod tests;
