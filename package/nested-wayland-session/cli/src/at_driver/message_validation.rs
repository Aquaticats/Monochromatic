//! Parsing and validating one incoming AT Driver JSON message.
//!
//! Shape errors answer the draft error codes with the command id whenever one was readable.

/// The JSON parser and value type shared with the command layer.
use super::json_values_and_text::{
    JsonValue,
    parse_json,
};
/// The method names,
/// error codes,
/// and validated command types.
use super::at_driver_commands::{
    CapabilitiesRequest,
    DriverCommand,
    ERROR_INVALID_ARGUMENT,
    ERROR_UNKNOWN_COMMAND,
    IncomingError,
    IncomingMessage,
    KNOWN_METHODS,
    METHOD_GET_SETTINGS,
    METHOD_GET_SUPPORTED_SETTINGS,
    METHOD_SESSION_NEW,
    METHOD_SET_SETTINGS,
    METHOD_USER_INTENT,
    ParsedCommand,
    RequestedCapability,
    SettingChange,
    UserIntent,
};

/// Answers whether a method name is one this endpoint implements.
///
/// What:
///      `pub fn known_method(method: &str) -> bool`.
/// Why:
///      The draft maps unknown method names to `unknown command` even when other fields are malformed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const knownMethod = (method: string) => KNOWN_METHODS.includes(method);
/// ```
#[must_use]
pub fn known_method(method: &str) -> bool {
    for candidate in KNOWN_METHODS {
        if candidate == method {
            return true;
        }
    }
    return false;
}

/// Parses one incoming WebSocket text message.
///
/// What:
///      `pub fn parse_incoming(text: &str) -> IncomingMessage`.
/// Why:
///      Every command passes through one place that enforces the draft's message shape.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function parseIncoming(text: string): IncomingMessage { ... }
/// ```
#[must_use]
pub fn parse_incoming(text: &str) -> IncomingMessage {
    let parsed = match parse_json(text) {
        Ok(value) => value,
        Err(message) => {
            return IncomingMessage::Error(IncomingError {
                id: None,
                code: ERROR_INVALID_ARGUMENT,
                message: format!("invalid JSON: {message}"),
            });
        }
    };
    let Some(value) = object_id(&parsed) else {
        return shape_error(&parsed, "command is not a JSON object with an unsigned integer id");
    };
    let id = value;
    let Some(method_text) = parsed.get("method").and_then(JsonValue::as_str) else {
        return shape_error(&parsed, "command has no string method");
    };
    if !known_method(method_text) {
        return IncomingMessage::Error(IncomingError {
            id: Some(id),
            code: ERROR_UNKNOWN_COMMAND,
            message: format!("unknown command method: {method_text}"),
        });
    }
    let Some(params) = parsed.get("params") else {
        return IncomingMessage::Error(IncomingError {
            id: Some(id),
            code: ERROR_INVALID_ARGUMENT,
            message: "command params must be a JSON object".to_string(),
        });
    };
    if params.as_entries().is_none() {
        return IncomingMessage::Error(IncomingError {
            id: Some(id),
            code: ERROR_INVALID_ARGUMENT,
            message: "command params must be a JSON object".to_string(),
        });
    }
    let command = match validate_command(method_text, params) {
        Ok(command) => command,
        Err(message) => {
            return IncomingMessage::Error(IncomingError {
                id: Some(id),
                code: ERROR_INVALID_ARGUMENT,
                message,
            });
        }
    };
    return IncomingMessage::Command(ParsedCommand {
        id,
        command,
    });
}

/// Reads the command id when it is a valid unsigned integer.
///
/// What:
///      `fn object_id(value: &JsonValue) -> Option<u64>`.
/// Why:
///      Both the command match and the malformed-message error branch need the id rule.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const objectId = (value: unknown) =>
///   value && typeof value === "object" && !Array.isArray(value) && Number.isInteger(value.id) && value.id >= 0
///     ? value.id : undefined;
/// ```
fn object_id(value: &JsonValue) -> Option<u64> {
    value.as_entries()?;
    return value.get("id").and_then(JsonValue::as_u64);
}

/// Builds the error branch for a message that does not match the command shape.
///
/// What:
///      `fn shape_error(value: &JsonValue, message: &str) -> IncomingMessage`.
/// Why:
///      The draft keeps the id when readable and reports `unknown command` when a readable method is not known.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function shapeError(value: unknown, message: string): IncomingMessage {
///   const id = objectId(value);
///   const method = value?.method;
///   const code = typeof method === "string" && !knownMethod(method) ? "unknown command" : "invalid argument";
///   return { ok: false, error: { id, code, message } };
/// }
/// ```
fn shape_error(
    value: &JsonValue,
    message: &str,
) -> IncomingMessage {
    let id = object_id(value);
    let code = match value.get("method").and_then(JsonValue::as_str) {
        Some(method) if !known_method(method) => ERROR_UNKNOWN_COMMAND,
        _ => ERROR_INVALID_ARGUMENT,
    };
    return IncomingMessage::Error(IncomingError {
        id,
        code,
        message: message.to_string(),
    });
}

/// Validates the params object of one known method.
///
/// What:
///      `fn validate_command(method: &str, params: &JsonValue) -> Result<DriverCommand, String>`.
/// Why:
///      Method-specific parameter checks run before any session state is consulted.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function validateCommand(method: string, params: object): DriverCommand { ... }
/// ```
fn validate_command(
    method: &str,
    params: &JsonValue,
) -> Result<DriverCommand, String> {
    match method {
        METHOD_SESSION_NEW => {
            let capabilities = parse_capabilities(params)?;
            return Ok(DriverCommand::SessionNew {
                capabilities,
            });
        }
        METHOD_SET_SETTINGS => {
            let settings = parse_set_settings(params)?;
            return Ok(DriverCommand::SettingsSet {
                settings,
            });
        }
        METHOD_GET_SETTINGS => {
            let names = parse_get_settings(params)?;
            return Ok(DriverCommand::SettingsGet {
                names,
            });
        }
        METHOD_GET_SUPPORTED_SETTINGS => return Ok(DriverCommand::SettingsSupported),
        METHOD_USER_INTENT => {
            let intent = parse_user_intent(params)?;
            return Ok(DriverCommand::UserIntent {
                intent,
            });
        }
        _ => return Err(format!("unknown command method: {method}")),
    }
}

/// Validates `session.new`'s capabilities request.
///
/// What:
///      `fn parse_capabilities(params: &JsonValue) -> Result<CapabilitiesRequest, String>`.
///  An absent `capabilities` object means an empty request,
///  matching the draft's explainer example.
/// Why:
///      A requested capability is matched against Orca before a session is created.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function parseCapabilities(params: object): CapabilitiesRequest { ... }
/// ```
fn parse_capabilities(params: &JsonValue) -> Result<CapabilitiesRequest, String> {
    let Some(capabilities) = params.get("capabilities") else {
        return Ok(CapabilitiesRequest {
            always_match: Vec::new(),
        });
    };
    if capabilities.as_entries().is_none() {
        return Err("session.new capabilities must be a JSON object".to_string());
    }
    let Some(always_match) = capabilities.get("alwaysMatch") else {
        return Ok(CapabilitiesRequest {
            always_match: Vec::new(),
        });
    };
    let Some(entries) = always_match.as_entries() else {
        return Err("session.new capabilities.alwaysMatch must be a JSON object".to_string());
    };
    let mut requested: Vec<RequestedCapability> = Vec::new();
    for (key, value) in entries {
        let capability = match key.as_str() {
            "atName" => {
                let text = option_string(value, "capabilities.alwaysMatch.atName")?;
                RequestedCapability::AtName(text)
            }
            "atVersion" => {
                let text = option_string(value, "capabilities.alwaysMatch.atVersion")?;
                RequestedCapability::AtVersion(text)
            }
            "platformName" => {
                let text = option_string(value, "capabilities.alwaysMatch.platformName")?;
                RequestedCapability::PlatformName(text)
            }
            _ => {
                if !key.contains(':') {
                    return Err(format!(
                        "capability key {key:?} is neither standard nor a namespaced extension with a colon"
                    ));
                }
                RequestedCapability::Unsupported(key.clone())
            }
        };
        requested.push(capability);
    }
    return Ok(CapabilitiesRequest {
        always_match: requested,
    });
}

/// Reads a required string from one capability field.
///
/// What:
///      `fn option_string(value: &JsonValue, field: &str) -> Result<String, String>`.
/// Why:
///      Standard capabilities have fixed string types in the draft's `CapabilitiesRequest`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const optionString = (value: unknown, field: string) => {
///   if (typeof value !== "string") throw new Error(field + " must be a string");
///   return value;
/// };
/// ```
fn option_string(
    value: &JsonValue,
    field: &str,
) -> Result<String, String> {
    match value.as_str() {
        Some(text) => return Ok(text.to_string()),
        None => return Err(format!("{field} must be a JSON string")),
    }
}

/// Validates `settings.setSettings`'s setting list.
///
/// What:
///      `fn parse_set_settings(params: &JsonValue) -> Result<Vec<SettingChange>, String>`.
/// Why:
///      The draft requires a non-empty array of objects with a string name and any JSON value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function parseSetSettings(params: object): SettingChange[] { ... }
/// ```
fn parse_set_settings(params: &JsonValue) -> Result<Vec<SettingChange>, String> {
    let Some(settings_value) = params.get("settings") else {
        return Err("settings.setSettings requires a settings array".to_string());
    };
    let Some(items) = settings_value.as_array() else {
        return Err("settings.setSettings settings must be an array".to_string());
    };
    if items.is_empty() {
        return Err("settings.setSettings settings must hold at least one item".to_string());
    }
    let mut settings: Vec<SettingChange> = Vec::with_capacity(items.len());
    for item in items {
        if item.as_entries().is_none() {
            return Err("each settings.setSettings item must be a JSON object".to_string());
        }
        let Some(name) = item.get("name").and_then(JsonValue::as_str) else {
            return Err("each settings.setSettings item needs a string name".to_string());
        };
        let Some(value) = item.get("value") else {
            return Err(format!(
                "settings.setSettings item {name:?} needs a value field"
            ));
        };
        settings.push(SettingChange {
            name: name.to_string(),
            value: value.clone(),
        });
    }
    return Ok(settings);
}

/// Validates `settings.getSettings`'s requested names.
///
/// What:
///      `fn parse_get_settings(params: &JsonValue) -> Result<Vec<String>, String>`.
/// Why:
///      The draft requires a non-empty array of objects each with a string name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function parseGetSettings(params: object): string[] { ... }
/// ```
fn parse_get_settings(params: &JsonValue) -> Result<Vec<String>, String> {
    let Some(settings_value) = params.get("settings") else {
        return Err("settings.getSettings requires a settings array".to_string());
    };
    let Some(items) = settings_value.as_array() else {
        return Err("settings.getSettings settings must be an array".to_string());
    };
    if items.is_empty() {
        return Err("settings.getSettings settings must hold at least one item".to_string());
    }
    let mut names: Vec<String> = Vec::with_capacity(items.len());
    for item in items {
        if item.as_entries().is_none() {
            return Err("each settings.getSettings item must be a JSON object".to_string());
        }
        let Some(name) = item.get("name").and_then(JsonValue::as_str) else {
            return Err("each settings.getSettings item needs a string name".to_string());
        };
        names.push(name.to_string());
    }
    return Ok(names);
}

/// Validates `interaction.userIntent` and its standard `pressKeys` parameters.
///
/// What:
///      `fn parse_user_intent(params: &JsonValue) -> Result<UserIntent, String>`.
/// Why:
///      Every raw key must be one Unicode code point so it can map to one keyboard key.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function parseUserIntent(params: object): UserIntent { ... }
/// ```
fn parse_user_intent(params: &JsonValue) -> Result<UserIntent, String> {
    let Some(name) = params.get("name").and_then(JsonValue::as_str) else {
        return Err("interaction.userIntent requires a string name".to_string());
    };
    if name != "pressKeys" {
        return Ok(UserIntent::Unknown(name.to_string()));
    }
    let Some(keys_value) = params.get("keys") else {
        return Err("interaction.userIntent pressKeys requires a keys array".to_string());
    };
    let Some(items) = keys_value.as_array() else {
        return Err("interaction.userIntent keys must be an array".to_string());
    };
    if items.is_empty() {
        return Err("interaction.userIntent keys must hold at least one key".to_string());
    }
    let mut keys: Vec<char> = Vec::with_capacity(items.len());
    for item in items {
        let Some(text) = item.as_str() else {
            return Err("each interaction.userIntent key must be a string".to_string());
        };
        let mut characters = text.chars();
        let Some(character) = characters.next() else {
            return Err("an interaction.userIntent key cannot be an empty string".to_string());
        };
        if characters.next().is_some() {
            return Err(format!(
                "interaction.userIntent key {text:?} is more than one Unicode code point"
            ));
        }
        keys.push(character);
    }
    return Ok(UserIntent::PressKeys {
        keys,
    });
}

/// Unit tests for message validation and response building.
#[cfg(test)]
#[path = "message_validation_tests.rs"]
mod tests;
