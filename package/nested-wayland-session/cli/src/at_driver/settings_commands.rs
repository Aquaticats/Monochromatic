//! Serving the AT Driver settings module from Orca's live speech verbosity property.
//!
//! One static setting,
//! `speech.verbosityLevel`,
//! accepts `brief` or `verbose` and reads or writes Orca's D-Bus property.

/// The root AT Driver value holding connections.
use super::AtDriver;
/// The response builders.
use super::answers_and_events::{
    empty_result,
    error_response,
    settings_result,
    success_response,
};
/// The setting change type and error codes.
use super::at_driver_commands::{
    ERROR_INVALID_ARGUMENT,
    SettingChange,
};
/// The JSON value type used for setting values.
use super::bounded_json_parsing::JsonValue;
/// Queuing a response and an error for a connection.
use super::driver_connection_answers::{
    send_error_from_anyhow,
    send_text,
};
/// The screen-reader helper health check.
use super::screen_reader_health::check_driver_helpers;
/// The compositor state holding the screen reader.
use crate::state::Compositor;
/// Error results and early failure.
use anyhow::{
    Result,
    bail,
};

/// The one Orca setting this endpoint exposes.
///
/// What:
///      `const SETTING_VERBOSITY_LEVEL: &str = "speech.verbosityLevel";`.
/// Why:
///      The draft requires a static list of supported settings;
///  this setting maps to Orca's `SpeechPresenter.VerbosityLevel` property.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SETTING_VERBOSITY_LEVEL = "speech.verbosityLevel";
/// ```
const SETTING_VERBOSITY_LEVEL: &str = "speech.verbosityLevel";

/// The only setting names this endpoint supports.
///
/// What:
///      `const SUPPORTED_SETTINGS: [&str; 1] = [SETTING_VERBOSITY_LEVEL];`.
/// Why:
///      `settings.getSupportedSettings` and name validation iterate this static list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SUPPORTED_SETTINGS = ["speech.verbosityLevel"];
/// ```
const SUPPORTED_SETTINGS: [&str; 1] = [SETTING_VERBOSITY_LEVEL];

/// Answers `settings.getSupportedSettings` with every supported setting and its value.
///
/// What:
///      `fn run_settings_supported(state, driver, connection, id)`.
/// Why:
///      The draft returns one result item for each supported setting.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function runSettingsSupported(state, driver, connection, id) { ... }
/// ```
pub(super) fn run_settings_supported(
    state: &mut Compositor,
    driver: &mut AtDriver,
    connection: u64,
    id: u64,
) {
    if let Err(error) = check_driver_helpers(state) {
        send_error_from_anyhow(driver, connection, id, &error);
        return;
    }
    let mut items: Vec<(&str, JsonValue)> = Vec::with_capacity(SUPPORTED_SETTINGS.len());
    for name in SUPPORTED_SETTINGS {
        let value = match read_setting(state, name) {
            Ok(value) => value,
            Err(error) => {
                send_error_from_anyhow(driver, connection, id, &error);
                return;
            }
        };
        items.push((name, value));
    }
    send_text(
        driver,
        connection,
        success_response(id, settings_result(&items)),
    );
}

/// Answers `settings.getSettings` for the requested names.
///
/// What:
///      `fn run_settings_get(state, driver, connection, id, names)`.
/// Why:
///      An unknown setting name is `invalid argument`;
///  a broken Orca call is an error naming the part.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function runSettingsGet(state, driver, connection, id, names) { ... }
/// ```
pub(super) fn run_settings_get(
    state: &mut Compositor,
    driver: &mut AtDriver,
    connection: u64,
    id: u64,
    names: &[String],
) {
    for name in names {
        if !supported_setting(name) {
            send_text(
                driver,
                connection,
                error_response(
                    Some(id),
                    ERROR_INVALID_ARGUMENT,
                    &format!("unknown setting {name:?}; supported settings: speech.verbosityLevel"),
                ),
            );
            return;
        }
    }
    if let Err(error) = check_driver_helpers(state) {
        send_error_from_anyhow(driver, connection, id, &error);
        return;
    }
    let mut items: Vec<(&str, JsonValue)> = Vec::with_capacity(names.len());
    for name in names {
        let value = match read_setting(state, name) {
            Ok(value) => value,
            Err(error) => {
                send_error_from_anyhow(driver, connection, id, &error);
                return;
            }
        };
        items.push((name.as_str(), value));
    }
    send_text(
        driver,
        connection,
        success_response(id, settings_result(&items)),
    );
}

/// Applies `settings.setSettings` changes in order.
///
/// What:
///      `fn run_settings_set(state, driver, connection, id, settings)`.
/// Why:
///      Every name and value is validated before any Orca property is changed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function runSettingsSet(state, driver, connection, id, settings) { ... }
/// ```
pub(super) fn run_settings_set(
    state: &mut Compositor,
    driver: &mut AtDriver,
    connection: u64,
    id: u64,
    settings: &[SettingChange],
) {
    for change in settings {
        if !supported_setting(&change.name) {
            send_text(
                driver,
                connection,
                error_response(
                    Some(id),
                    ERROR_INVALID_ARGUMENT,
                    &format!(
                        "unknown setting {:?}; supported settings: speech.verbosityLevel",
                        change.name
                    ),
                ),
            );
            return;
        }
        let value = match change.value.as_str() {
            Some(text) if text == "brief" || text == "verbose" => text,
            _ => {
                send_text(
                    driver,
                    connection,
                    error_response(
                        Some(id),
                        ERROR_INVALID_ARGUMENT,
                        "speech.verbosityLevel must be the string \"brief\" or \"verbose\"",
                    ),
                );
                return;
            }
        };
        if let Err(error) = check_driver_helpers(state) {
            send_error_from_anyhow(driver, connection, id, &error);
            return;
        }
        let changed = match state.screen_reader.as_mut() {
            Some(reader) => reader.set_orca_speech_verbosity(value),
            None => Err(anyhow::Error::msg(
                "no screen reader (start with --screen-reader orca)",
            )),
        };
        if let Err(error) = changed {
            send_error_from_anyhow(driver, connection, id, &error);
            return;
        }
    }
    send_text(driver, connection, success_response(id, empty_result()));
}

/// Answers whether a setting name appears in the static supported list.
///
/// What:
///      `fn supported_setting(name: &str) -> bool`.
/// Why:
///      Both the get and set commands use the same static list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const supportedSetting = (name: string) => SUPPORTED_SETTINGS.includes(name);
/// ```
fn supported_setting(name: &str) -> bool {
    for candidate in SUPPORTED_SETTINGS {
        if candidate == name {
            return true;
        }
    }
    return false;
}

/// Reads one supported setting's current value from Orca.
///
/// What:
///      `fn read_setting(state, name) -> Result<JsonValue>`.
/// Why:
///      The value is read from Orca's D-Bus property so a disconnected Orca cannot answer stale data.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readSetting(state, name): string {
///   if (name !== SETTING_VERBOSITY_LEVEL) throw new Error(...);
///   return state.screenReader.orcaSpeechVerbosity();
/// }
/// ```
fn read_setting(
    state: &mut Compositor,
    name: &str,
) -> Result<JsonValue> {
    if name != SETTING_VERBOSITY_LEVEL {
        bail!("unknown setting {name:?}");
    }
    let Some(reader) = state.screen_reader.as_mut() else {
        bail!("no screen reader (start with --screen-reader orca)");
    };
    let value = reader.orca_speech_verbosity()?;
    return Ok(JsonValue::String(value));
}
