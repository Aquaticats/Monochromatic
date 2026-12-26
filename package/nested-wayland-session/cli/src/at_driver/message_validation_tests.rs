//! Unit tests for AT Driver command validation and answer construction.

/// The response and event builders used by the assertions.
use super::super::answers_and_events::{
    captured_output_event,
    empty_result,
    error_response,
    session_result,
    settings_result,
    success_response,
};
/// The production parser and builders under test.
use super::*;

/// Builds one text request and parses it.
fn parse(text: &str) -> IncomingMessage {
    return parse_incoming(text);
}

/// A complete session.new command validates and keeps its id.
#[test]
fn accepts_session_new_with_capabilities() {
    let message = parse(
        r#"{"id":1,"method":"session.new","params":{"capabilities":{"alwaysMatch":{"atName":"orca","atVersion":">= 51","platformName":"linux"}}}}"#,
    );
    let IncomingMessage::Command(command) = message else {
        panic!("session.new was rejected: {message:?}");
    };
    assert_eq!(command.id, 1);
    let DriverCommand::SessionNew {
        capabilities,
    } = command.command
    else {
        panic!("wrong command variant");
    };
    assert_eq!(capabilities.always_match.len(), 3);
    assert_eq!(
        capabilities.always_match[0],
        RequestedCapability::AtName("orca".to_string())
    );
    assert_eq!(
        capabilities.always_match[1],
        RequestedCapability::AtVersion(">= 51".to_string())
    );
    assert_eq!(
        capabilities.always_match[2],
        RequestedCapability::PlatformName("linux".to_string())
    );
}

/// Absent capabilities are accepted like the draft's explainer example.
#[test]
fn accepts_session_new_without_capabilities() {
    let message = parse(r#"{"id":2,"method":"session.new","params":{}}"#);
    let IncomingMessage::Command(command) = message else {
        panic!("empty params rejected: {message:?}");
    };
    let DriverCommand::SessionNew {
        capabilities,
    } = command.command
    else {
        panic!("wrong variant");
    };
    assert!(capabilities.always_match.is_empty());
}

/// Unknown methods and malformed messages answer the draft's error codes.
#[test]
fn classifies_shape_errors() {
    let unknown = parse(r#"{"id":3,"method":"no.such","params":{}}"#);
    let IncomingMessage::Error(unknown_error) = unknown else {
        panic!("unknown method accepted");
    };
    assert_eq!(unknown_error.id, Some(3));
    assert_eq!(unknown_error.code, ERROR_UNKNOWN_COMMAND);
    let missing_params = parse(r#"{"id":4,"method":"session.new"}"#);
    let IncomingMessage::Error(missing_error) = missing_params else {
        panic!("missing params accepted");
    };
    assert_eq!(missing_error.id, Some(4));
    assert_eq!(missing_error.code, ERROR_INVALID_ARGUMENT);
    let bad_json = parse("{");
    let IncomingMessage::Error(bad_json_error) = bad_json else {
        panic!("bad JSON accepted");
    };
    assert_eq!(bad_json_error.id, None);
    assert_eq!(bad_json_error.code, ERROR_INVALID_ARGUMENT);
}

/// Settings commands validate their arrays and items.
#[test]
fn validates_settings_commands() {
    let set = parse(
        r#"{"id":5,"method":"settings.setSettings","params":{"settings":[{"name":"speech.verbosityLevel","value":"brief"}]}}"#,
    );
    let IncomingMessage::Command(set_command) = set else {
        panic!("valid setSettings rejected: {set:?}");
    };
    let DriverCommand::SettingsSet {
        settings,
    } = set_command.command
    else {
        panic!("wrong variant");
    };
    assert_eq!(settings.len(), 1);
    assert_eq!(settings[0].name, "speech.verbosityLevel");
    assert_eq!(settings[0].value, JsonValue::String("brief".to_string()));
    let empty = parse(r#"{"id":6,"method":"settings.getSettings","params":{"settings":[]}}"#);
    let IncomingMessage::Error(error) = empty else {
        panic!("empty settings array accepted");
    };
    assert_eq!(error.code, ERROR_INVALID_ARGUMENT);
    let supported = parse(r#"{"id":7,"method":"settings.getSupportedSettings","params":{}}"#);
    let IncomingMessage::Command(supported_command) = supported else {
        panic!("getSupportedSettings rejected");
    };
    assert_eq!(supported_command.command, DriverCommand::SettingsSupported);
}

/// userIntent validates pressKeys keys and preserves unknown intent names.
#[test]
fn validates_user_intents() {
    let keys = parse(
        r#"{"id":8,"method":"interaction.userIntent","params":{"name":"pressKeys","keys":["\uE016","v"]}}"#,
    );
    let IncomingMessage::Command(keys_command) = keys else {
        panic!("pressKeys rejected: {keys:?}");
    };
    let DriverCommand::UserIntent {
        intent: keys_intent,
    } = keys_command.command
    else {
        panic!("wrong variant");
    };
    assert_eq!(
        keys_intent,
        UserIntent::PressKeys {
            keys: vec!['\u{e016}', 'v'],
        }
    );
    let unknown =
        parse(r#"{"id":9,"method":"interaction.userIntent","params":{"name":"other:thing"}}"#);
    let IncomingMessage::Command(unknown_command) = unknown else {
        panic!("extension intent rejected");
    };
    let DriverCommand::UserIntent {
        intent: unknown_intent,
    } = unknown_command.command
    else {
        panic!("wrong variant");
    };
    assert_eq!(
        unknown_intent,
        UserIntent::Unknown("other:thing".to_string())
    );
    let multi = parse(
        r#"{"id":10,"method":"interaction.userIntent","params":{"name":"pressKeys","keys":["ab"]}}"#,
    );
    let IncomingMessage::Error(error) = multi else {
        panic!("multi-character key accepted");
    };
    assert_eq!(error.code, ERROR_INVALID_ARGUMENT);
}

/// Responses and events serialize with the draft's field names and escaping.
#[test]
fn builds_responses_and_events() {
    assert_eq!(
        error_response(None, ERROR_INVALID_ARGUMENT, "bad"),
        r#"{"id":null,"error":"invalid argument","message":"bad"}"#
    );
    assert_eq!(
        success_response(1, empty_result()),
        r#"{"id":1,"result":{}}"#
    );
    assert_eq!(
        captured_output_event("a\"b\n"),
        r#"{"method":"interaction.capturedOutput","params":{"data":"a\"b\n"}}"#
    );
    let result = session_result("uuid", "orca", "51.2", "linux");
    assert_eq!(
        result.to_string(),
        r#"{"sessionId":"uuid","capabilities":{"atName":"orca","atVersion":"51.2","platformName":"linux"}}"#
    );
    let settings = settings_result(&[(
        "speech.verbosityLevel",
        JsonValue::String("brief".to_string()),
    )]);
    assert_eq!(
        settings.to_string(),
        r#"{"settings":[{"name":"speech.verbosityLevel","value":"brief"}]}"#
    );
}
