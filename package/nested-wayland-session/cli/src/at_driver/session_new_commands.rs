//! Creating an AT Driver session and matching requested capabilities.
//!
//! `session.new` is the one static command;
//! it needs a ready Orca,
//! matches requested capabilities,
//! and returns a UUID session id.

/// Error context,
/// results,
/// and early failure.
use anyhow::{
    Result,
    bail,
};
/// The compositor state holding the screen reader.
use crate::state::Compositor;
/// The active session record.
use super::ActiveSession;
/// The root AT Driver value holding connections and the active session.
use super::AtDriver;
/// The response builders.
use super::answers_and_events::{
    error_response,
    session_result,
    success_response,
};
/// The command and capability types and error codes.
use super::at_driver_commands::{
    DriverCommand,
    ERROR_SESSION_NOT_CREATED,
    RequestedCapability,
};
/// Queuing a response for a connection.
use super::driver_connection_answers::send_text;
/// Random session identifiers.
use super::random_secret_and_identifiers::random_session_id;
/// The screen-reader helper health check.
use super::screen_reader_health::check_driver_helpers;

/// Creates a session when Orca is ready and the requested capabilities match.
///
/// What:
///      `fn run_session_new(state, driver, connection, id, command)`.
/// Why:
///      The draft's `session.new` refuses a second session,
///  needs the running Orca version,
///  and matches requested capabilities before returning a UUID.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function runSessionNew(state, driver, connection, id, command) { ... }
/// ```
pub(super) fn run_session_new(
    state: &mut Compositor,
    driver: &mut AtDriver,
    connection: u64,
    id: u64,
    command: &DriverCommand,
) {
    let DriverCommand::SessionNew {
        capabilities,
    } = command
    else {
        return;
    };
    if driver.active_session.is_some() {
        send_text(
            driver,
            connection,
            error_response(
                Some(id),
                ERROR_SESSION_NOT_CREATED,
                "an active session already exists",
            ),
        );
        return;
    }
    if let Err(error) = check_driver_helpers(state) {
        send_text(
            driver,
            connection,
            error_response(
                Some(id),
                ERROR_SESSION_NOT_CREATED,
                &format!("{error:#}"),
            ),
        );
        return;
    }
    let version = match orca_version(state) {
        Ok(version) => version,
        Err(error) => {
            send_text(
                driver,
                connection,
                error_response(
                    Some(id),
                    ERROR_SESSION_NOT_CREATED,
                    &format!("{error:#}"),
                ),
            );
            return;
        }
    };
    if let Err(message) = match_capabilities(&capabilities.always_match, &version) {
        send_text(
            driver,
            connection,
            error_response(
                Some(id),
                ERROR_SESSION_NOT_CREATED,
                &message,
            ),
        );
        return;
    }
    let latest_sequence = match state.screen_reader.as_mut() {
        Some(reader) => match reader.latest_speech_sequence() {
            Ok(sequence) => sequence,
            Err(error) => {
                send_text(
                    driver,
                    connection,
                    error_response(
                        Some(id),
                        ERROR_SESSION_NOT_CREATED,
                        &format!("{error:#}"),
                    ),
                );
                return;
            }
        },
        None => {
            send_text(
                driver,
                connection,
                error_response(
                    Some(id),
                    ERROR_SESSION_NOT_CREATED,
                    "no screen reader (start with --screen-reader orca)",
                ),
            );
            return;
        }
    };
    let session_id = match random_session_id() {
        Ok(value) => value,
        Err(error) => {
            send_text(
                driver,
                connection,
                error_response(
                    Some(id),
                    ERROR_SESSION_NOT_CREATED,
                    &format!("generating a session id failed: {error:#}"),
                ),
            );
            return;
        }
    };
    driver.active_session = Some(ActiveSession {
        connection,
        event_sequence: latest_sequence,
    });
    let result = session_result(&session_id, "orca", &version, "linux");
    send_text(driver, connection, success_response(id, result));
}

/// Checks requested capabilities against the running Orca and platform.
///
/// What:
///      `fn match_capabilities(requested: &[RequestedCapability], version: &str) -> Result<(), String>`.
/// Why:
///      The draft returns `session not created` when a requested capability does not match.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function matchCapabilities(requested, version): void {
///   for (const cap of requested) {
///     if (cap.kind === "atName" && cap.value !== "orca") throw new Error(...);
///     if (cap.kind === "platformName" && cap.value !== "linux") throw new Error(...);
///     if (cap.kind === "atVersion" && !versionMatches(cap.value, version)) throw new Error(...);
///     if (cap.kind === "unsupported") throw new Error(...);
///   }
/// }
/// ```
fn match_capabilities(
    requested: &[RequestedCapability],
    version: &str,
) -> std::result::Result<(), String> {
    for capability in requested {
        match capability {
            RequestedCapability::AtName(name) => {
                if name != "orca" {
                    return Err(format!(
                        "requested atName {name:?} does not match this session's orca"
                    ));
                }
            }
            RequestedCapability::PlatformName(name) => {
                if name != "linux" {
                    return Err(format!(
                        "requested platformName {name:?} does not match this session's linux platform"
                    ));
                }
            }
            RequestedCapability::AtVersion(constraint) => {
                if !version_matches(constraint, version) {
                    return Err(format!(
                        "requested atVersion {constraint:?} does not match Orca version {version:?}"
                    ));
                }
            }
            RequestedCapability::Unsupported(key) => {
                return Err(format!(
                    "extension capability {key:?} is not supported by this endpoint"
                ));
            }
        }
    }
    return Ok(());
}

/// Answers whether the installed version satisfies a requested version constraint.
///
/// What:
///      `fn version_matches(constraint: &str, version: &str) -> bool`.
///  Supports equality and the `<`,
///      `<=`,
///      `>`,
///      `>=` prefixes the draft names,
///  comparing dot-separated numeric components.
/// Why:
///      The draft leaves the comparison implementation-defined but requires those operators.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function versionMatches(constraint: string, version: string): boolean { ... }
/// ```
fn version_matches(
    constraint: &str,
    version: &str,
) -> bool {
    let trimmed = constraint.trim();
    let (operator, requested_text) = if let Some(rest) = trimmed.strip_prefix("<=") {
        (CompareOperator::LessOrEqual, rest.trim())
    } else if let Some(rest) = trimmed.strip_prefix(">=") {
        (CompareOperator::GreaterOrEqual, rest.trim())
    } else if let Some(rest) = trimmed.strip_prefix('<') {
        (CompareOperator::Less, rest.trim())
    } else if let Some(rest) = trimmed.strip_prefix('>') {
        (CompareOperator::Greater, rest.trim())
    } else {
        (CompareOperator::Equal, trimmed)
    };
    let Some(requested) = parse_version_parts(requested_text) else {
        return false;
    };
    let Some(actual) = parse_version_parts(version) else {
        return false;
    };
    let comparison = compare_version_parts(&requested, &actual);
    return match operator {
        CompareOperator::Equal => comparison == std::cmp::Ordering::Equal,
        CompareOperator::Less => comparison == std::cmp::Ordering::Less,
        CompareOperator::LessOrEqual => comparison != std::cmp::Ordering::Greater,
        CompareOperator::Greater => comparison == std::cmp::Ordering::Greater,
        CompareOperator::GreaterOrEqual => comparison != std::cmp::Ordering::Less,
    };
}

/// The version comparison operator of one requested `atVersion`.
///
/// What:
///      `enum CompareOperator { Equal, Less, LessOrEqual, Greater, GreaterOrEqual }`.
/// Why:
///      Keeping the operator explicit avoids string checks in the comparison match.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type CompareOperator = "=" | "<" | "<=" | ">" | ">=";
/// ```
enum CompareOperator {
    /// Exact version equality.
    Equal,
    /// Requested version is less than the installed one.
    Less,
    /// Requested version is at most the installed one.
    LessOrEqual,
    /// Requested version is greater than the installed one.
    Greater,
    /// Requested version is at least the installed one.
    GreaterOrEqual,
}

/// Parses the leading dot-separated numbers of a version string.
///
/// What:
///      `fn parse_version_parts(text: &str) -> Option<Vec<u64>>`.
///  Stops after the first non-numeric part so `51.2 (rev abc)` compares as `51.2`.
/// Why:
///      Orca's `GetVersion` may append a revision in parentheses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function parseVersionParts(text: string): number[] | undefined { ... }
/// ```
fn parse_version_parts(text: &str) -> Option<Vec<u64>> {
    let mut parts: Vec<u64> = Vec::new();
    let mut value: u64 = 0;
    let mut digits_seen = false;
    for byte in text.bytes() {
        if byte.is_ascii_digit() {
            value = value.saturating_mul(10).saturating_add(u64::from(byte - b'0'));
            digits_seen = true;
            continue;
        }
        if byte == b'.' {
            if !digits_seen {
                break;
            }
            parts.push(value);
            value = 0;
            digits_seen = false;
            continue;
        }
        break;
    }
    if digits_seen {
        parts.push(value);
    }
    if parts.is_empty() {
        return None;
    }
    return Some(parts);
}

/// Compares two parsed versions component by component.
///
/// What:
///      `fn compare_version_parts(left: &[u64], right: &[u64]) -> std::cmp::Ordering`.
///  Missing trailing components count as zero.
/// Why:
///      Version comparison needs the draft's operators without string ordering mistakes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function compareVersionParts(a: number[], b: number[]) {
///   const length = Math.max(a.length, b.length);
///   for (let i = 0; i < length; i++) { const x = a[i] ?? 0, y = b[i] ?? 0; if (x !== y) return x < y ? -1 : 1; }
///   return 0;
/// }
/// ```
fn compare_version_parts(
    left: &[u64],
    right: &[u64],
) -> std::cmp::Ordering {
    let length = left.len().max(right.len());
    let mut index = 0;
    while index < length {
        let left_value = if index < left.len() {
            left[index]
        } else {
            0
        };
        let right_value = if index < right.len() {
            right[index]
        } else {
            0
        };
        if left_value < right_value {
            return std::cmp::Ordering::Less;
        }
        if left_value > right_value {
            return std::cmp::Ordering::Greater;
        }
        index += 1;
    }
    return std::cmp::Ordering::Equal;
}

/// Reads Orca's version through the running screen reader.
///
/// What:
///      `fn orca_version(state) -> Result<String>`.
/// Why:
///      `session.new` reports `atVersion` from the installed Orca that is actually running.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function orcaVersion(state): string {
///   return state.screenReader?.orcaVersion() ?? (() => { throw new Error("no screen reader"); })();
/// }
/// ```
fn orca_version(state: &mut Compositor) -> Result<String> {
    let Some(reader) = state.screen_reader.as_mut() else {
        bail!("no screen reader (start with --screen-reader orca)");
    };
    return reader.orca_version();
}
