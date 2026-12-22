//! Parses the recording module configuration file.
//!
//! Reads the four `key=value` settings and validates the hold bounds
//!  before the module protocol loop starts.

/// Imports `PathBuf` for the event log path in the module configuration.
use std::path::PathBuf;

/// Imports shared error context and the result channel.
use anyhow::{
    Context,
    Result,
    bail,
};

/// Imports the configuration type and its keys from the module root.
use super::{
    AUDIBLE_SERVICE_KEY,
    HOLD_PER_CHARACTER_KEY,
    MAXIMUM_HOLD_KEY,
    MINIMUM_HOLD_KEY,
    RECORD_FILE_KEY,
    RecordingModuleConfiguration,
};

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
pub(super) fn parse_configuration(text: &str) -> Result<RecordingModuleConfiguration> {
    let mut record_file: Option<PathBuf> = None;
    let mut minimum_hold_ms: Option<u64> = None;
    let mut hold_ms_per_character: Option<u64> = None;
    let mut maximum_hold_ms: Option<u64> = None;
    let mut audible_service: Option<String> = None;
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
            AUDIBLE_SERVICE_KEY => {
                if value.is_empty() {
                    audible_service = None;
                } else {
                    audible_service = Some(value.to_owned());
                }
            }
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
        audible_service,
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
