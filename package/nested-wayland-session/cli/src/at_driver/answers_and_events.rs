//! Builders for AT Driver success and error responses and captured-output events.
//!
//! Every outgoing message is serialized here with the draft field names.

/// The captured-output event method name.
use super::at_driver_commands::EVENT_CAPTURED_OUTPUT;
/// The JSON value type shared with the command layer.
use super::bounded_json_parsing::JsonValue;

/// Builds an error response message.
///
/// What:
///      `pub fn error_response(id: Option<u64>, code: &str, message: &str) -> String`.
/// Why:
///      Every error path emits the same JSON object shape with `id`,
///  `error`,
///  and `message`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const errorResponse = (id: number | null, code: string, message: string) =>
///   JSON.stringify({ id, error: code, message });
/// ```
#[must_use]
pub fn error_response(
    id: Option<u64>,
    code: &str,
    message: &str,
) -> String {
    let id_value = match id {
        Some(value) => JsonValue::from(value),
        None => JsonValue::Null,
    };
    let response = object(vec![
        ("id", id_value),
        ("error", JsonValue::String(code.to_string())),
        ("message", JsonValue::String(message.to_string())),
    ]);
    return response.to_string();
}

/// Builds a success response message.
///
/// What:
///      `pub fn success_response(id: u64, result: JsonValue) -> String`.
/// Why:
///      Every successful command sends `result` under the command's id.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const successResponse = (id: number, result: unknown) => JSON.stringify({ id, result });
/// ```
#[must_use]
pub fn success_response(
    id: u64,
    result: JsonValue,
) -> String {
    let response = object(vec![("id", JsonValue::from(id)), ("result", result)]);
    return response.to_string();
}

/// Builds the empty result object used by setters and key intents.
///
/// What:
///      `pub fn empty_result() -> JsonValue`.
/// Why:
///      The draft's `EmptyResult` is the JSON object `{}`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const emptyResult = () => ({});
/// ```
#[must_use]
pub fn empty_result() -> JsonValue {
    return object(Vec::new());
}

/// Builds one `interaction.capturedOutput` event message.
///
/// What:
///      `pub fn captured_output_event(data: &str) -> String`.
/// Why:
///      The event has no command id and carries the utterance text under `params.data`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const capturedOutputEvent = (data: string) =>
///   JSON.stringify({ method: "interaction.capturedOutput", params: { data } });
/// ```
#[must_use]
pub fn captured_output_event(data: &str) -> String {
    let params = object(vec![("data", JsonValue::String(data.to_string()))]);
    let event = object(vec![
        (
            "method",
            JsonValue::String(EVENT_CAPTURED_OUTPUT.to_string()),
        ),
        ("params", params),
    ]);
    return event.to_string();
}

/// Builds the `session.new` result body.
///
/// What:
///      `pub fn session_result(session_id, at_name, at_version, platform_name) -> JsonValue`.
/// Why:
///      The result nests the three matched capabilities and this session's UUID.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const sessionResult = (sessionId, atName, atVersion, platformName) =>
///   ({ sessionId, capabilities: { atName, atVersion, platformName } });
/// ```
#[must_use]
pub fn session_result(
    session_id: &str,
    at_name: &str,
    at_version: &str,
    platform_name: &str,
) -> JsonValue {
    let capabilities = object(vec![
        ("atName", JsonValue::String(at_name.to_string())),
        ("atVersion", JsonValue::String(at_version.to_string())),
        ("platformName", JsonValue::String(platform_name.to_string())),
    ]);
    return object(vec![
        ("sessionId", JsonValue::String(session_id.to_string())),
        ("capabilities", capabilities),
    ]);
}

/// Builds a `SettingsGetSettingsResult` body from names and values.
///
/// What:
///      `pub fn settings_result(items: &[(&str, JsonValue)]) -> JsonValue`.
/// Why:
///      Both `settings.getSettings` and `settings.getSupportedSettings` return the same shape.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const settingsResult = (items: [string, unknown][]) =>
///   ({ settings: items.map(([name, value]) => ({ name, value })) });
/// ```
#[must_use]
pub fn settings_result(items: &[(&str, JsonValue)]) -> JsonValue {
    let mut entries: Vec<JsonValue> = Vec::with_capacity(items.len());
    for (name, value) in items {
        entries.push(object(vec![
            ("name", JsonValue::String((*name).to_string())),
            ("value", value.clone()),
        ]));
    }
    return object(vec![("settings", JsonValue::Array(entries))]);
}

/// Builds a JSON object from borrowed keys and owned values.
///
/// What:
///      `fn object(entries: Vec<(&str, JsonValue)>) -> JsonValue`.
///  `serde_json::Map` is the library's ordered object map behind `JsonValue::Object`.
/// Why:
///      Response builders can list fields without inserting each key into a map by hand,
///      and `preserve_order` keeps the listed field order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const object = (entries: [string, unknown][]) => Object.fromEntries(entries);
/// ```
fn object(entries: Vec<(&str, JsonValue)>) -> JsonValue {
    let mut map = serde_json::Map::with_capacity(entries.len());
    for (key, value) in entries {
        map.insert(key.to_string(), value);
    }
    return JsonValue::Object(map);
}
