//! Controls for building the pop-up question JSON line.

/// What:
///     `super::*` brings the question builder of `popup_question.rs` into this test file,
///     private names included:
///     `build_question`,
///     `to_json_line`,
///     `PopupQuestion`,
///     `PopupProtocol` and `PopupConnection`.
/// Why:
///     The controls build a question from a refusal event and read its JSON line back
///     to check the exact fields the window reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as popupQuestion from './popup_question.ts';
/// ```
use super::*;
/// What:
///     `serde_json::Value` reads the built line back for exact field checks.
/// Why:
///     The test compares the JSON shape the window reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const value = JSON.parse(line);
/// ```
use serde_json::Value;
/// Builds one outgoing TCP refusal of `ace.exe`.
fn outgoing_event(
    program: &str,
    port: u16,
) -> UndecidedEvent {
    return UndecidedEvent {
        program: wfwc_rule_core::WindowsPath::new(program),
        direction: Direction::Outgoing,
        port,
        protocol: RefusalProtocol::Tcp,
        remote_address: "203.0.113.5".to_string(),
        local: wfwc_service_messages::ConnectionEnd {
            address: "10.0.2.15".to_string(),
            port: 50000,
        },
        time: "2026-12-22T10:00:00Z".to_string(),
    };
}

/// A built question has the exact four fields the window reads,
/// with the file name as heading and the checked signer.
#[test]
fn question_has_the_exact_window_fields() {
    let event: UndecidedEvent = outgoing_event(r"C:\Apps\ace.exe", 443);
    let question: PopupQuestion = build_question(&event, Some("Contoso".to_string()))
        .expect("the outgoing TCP refusal builds a question");
    assert_eq!(question.name, "ace.exe");
    assert_eq!(question.path, r"C:\Apps\ace.exe");
    assert_eq!(question.signer.as_deref(), Some("Contoso"));
    let line: String = to_json_line(&question).expect("the question serializes");
    assert!(line.ends_with('\n'));
    assert_eq!(line.matches('\n').count(), 1);
    let value: Value = serde_json::from_str(line.trim_end()).expect("the line is JSON");
    let object = value.as_object().expect("the question is a JSON object");
    let mut keys: Vec<&str> = object.keys().map(|key| return key.as_str()).collect();
    keys.sort_unstable();
    assert_eq!(keys, vec!["connection", "name", "path", "signer"]);
    assert_eq!(object["connection"]["protocol"], "tcp");
    assert_eq!(object["connection"]["port"], 443);
    assert_eq!(object["connection"]["address"], "203.0.113.5");
    assert_eq!(object["signer"], "Contoso");
}

/// An unsigned program carries a null signer the window accepts.
#[test]
fn unsigned_question_has_null_signer() {
    let event: UndecidedEvent = outgoing_event(r"C:\Apps\tool.exe", 80);
    let question: PopupQuestion =
        build_question(&event, None).expect("the unsigned refusal builds a question");
    let line: String = to_json_line(&question).expect("the question serializes");
    let value: Value = serde_json::from_str(line.trim_end()).expect("the line is JSON");
    assert!(value["signer"].is_null());
}

/// UDP is named as `udp` in the connection.
#[test]
fn udp_refusal_keeps_its_protocol() {
    let mut event: UndecidedEvent = outgoing_event(r"C:\Apps\dns.exe", 5353);
    event.protocol = RefusalProtocol::Udp;
    let question: PopupQuestion =
        build_question(&event, None).expect("the UDP refusal builds a question");
    assert_eq!(question.connection.protocol, PopupProtocol::Udp);
}

/// svchost.exe,
/// incoming visitors and other IP protocols never build a question.
#[test]
fn non_questionable_refusals_are_refused() {
    let svchost: UndecidedEvent = outgoing_event(r"C:\Windows\System32\svchost.exe", 443);
    assert!(build_question(&svchost, None).is_err());
    let system: UndecidedEvent = outgoing_event("System", 445);
    assert!(
        build_question(&system, None).is_err(),
        "System never gets a pop-up question"
    );
    let mut incoming: UndecidedEvent = outgoing_event(r"C:\Apps\server.exe", 443);
    incoming.direction = Direction::Incoming;
    assert!(build_question(&incoming, None).is_err());
    let mut other: UndecidedEvent = outgoing_event(r"C:\Apps\ping.exe", 443);
    other.protocol = RefusalProtocol::Other(1);
    assert!(build_question(&other, None).is_err());
}

/// An event without a port or address cannot become a question.
#[test]
fn missing_connection_details_are_refused() {
    let zero_port: UndecidedEvent = outgoing_event(r"C:\Apps\ace.exe", 0);
    assert!(build_question(&zero_port, None).is_err());
    let mut empty_address: UndecidedEvent = outgoing_event(r"C:\Apps\ace.exe", 443);
    empty_address.remote_address = String::new();
    assert!(build_question(&empty_address, None).is_err());
    let mut empty_path: UndecidedEvent = outgoing_event("", 443);
    empty_path.program = wfwc_rule_core::WindowsPath::new("");
    assert!(build_question(&empty_path, None).is_err());
}
