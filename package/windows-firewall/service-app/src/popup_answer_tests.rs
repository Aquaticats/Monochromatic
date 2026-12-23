//! Controls for checking the pop-up answer line and building its stored rule.

/// What:
///     `super::*` brings every answer checker of `popup_answer.rs` into this test file,
///     private names included:
///     `parse_answer_line`,
///     `answer_matches_question`,
///     `rule_for_answer`,
///     `seen_target_for_question`,
///     `expiry_for`,
///     `rule_limit` and the answer types.
/// Why:
///     The controls parse answer lines,
///     match them against the asked question
///     and build the stored rule from the parsed answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as popupAnswer from './popup_answer.ts';
/// ```
use super::*;
/// What:
///     `wfwc_rule_core::Direction` is the incoming or outgoing side of a refusal.
/// Why:
///     `asked_event` gives the refused outgoing connection its `Direction` so the matching checks
///     compare answers with an outgoing question.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Direction } from 'wfwc_rule_core';
/// ```
use wfwc_rule_core::Direction;

/// Builds one outgoing TCP question for `ace.exe` to `203.0.113.5` on port 443.
fn asked_event() -> UndecidedEvent {
    return UndecidedEvent {
        program: WindowsPath::new(r"C:\Apps\ace.exe"),
        direction: Direction::Outgoing,
        port: 443,
        protocol: RefusalProtocol::Tcp,
        remote_address: "203.0.113.5".to_string(),
        local: wfwc_service_messages::ConnectionEnd {
            address: "10.0.2.15".to_string(),
            port: 50000,
        },
        time: "2026-12-22T10:00:00Z".to_string(),
    };
}

/// The documented program answer line parses with every field.
#[test]
fn documented_answer_line_parses() {
    let line: &str = r#"{"decision":"allow","duration":"until-restart","scope":{"kind":"program"},"answered_by":"person"}"#;
    let answer: PopupAnswer = parse_answer_line(line).expect("the documented line parses");
    assert_eq!(answer.decision, PopupDecision::Allow);
    assert_eq!(answer.duration, PopupDuration::UntilRestart);
    assert_eq!(answer.scope, PopupScope::Program);
    assert_eq!(answer.answered_by, AnsweredBy::Person);
}

/// Every duration JSON name parses to its variant and back.
#[test]
fn every_duration_name_round_trips() {
    let names: [(PopupDuration, &str); 8] = [
        (PopupDuration::Seconds30, "30-seconds"),
        (PopupDuration::Minutes5, "5-minutes"),
        (PopupDuration::Minutes15, "15-minutes"),
        (PopupDuration::Minutes30, "30-minutes"),
        (PopupDuration::Hour1, "1-hour"),
        (PopupDuration::Hours12, "12-hours"),
        (PopupDuration::UntilRestart, "until-restart"),
        (PopupDuration::Forever, "forever"),
    ];
    for (duration, name) in names {
        let line: String = format!(
            r#"{{"decision":"block","duration":"{name}","scope":{{"kind":"program"}},"answered_by":"person"}}"#
        );
        let answer: PopupAnswer = parse_answer_line(line.as_str()).expect("the duration parses");
        assert_eq!(answer.duration, duration);
    }
}

/// Port and address scope objects parse and keep their fields.
#[test]
fn port_and_address_scopes_parse() {
    let port_line: &str = r#"{"decision":"allow","duration":"forever","scope":{"kind":"program-port","port":443,"protocol":"tcp"},"answered_by":"person"}"#;
    let port_answer: PopupAnswer = parse_answer_line(port_line).expect("the port scope parses");
    assert_eq!(
        port_answer.scope,
        PopupScope::ProgramPort {
            port: 443,
            protocol: PopupProtocol::Tcp,
        }
    );
    let address_line: &str = r#"{"decision":"block","duration":"12-hours","scope":{"kind":"program-address","address":"203.0.113.5"},"answered_by":"needs_permission"}"#;
    let address_answer: PopupAnswer =
        parse_answer_line(address_line).expect("the address scope parses");
    assert_eq!(
        address_answer.scope,
        PopupScope::ProgramAddress {
            address: "203.0.113.5".to_string(),
        }
    );
}

/// An oversized line is refused before JSON parsing.
#[test]
fn oversized_answer_is_refused() {
    let mut line: String = String::from(
        r#"{"decision":"allow","duration":"forever","scope":{"kind":"program"},"answered_by":"person"}"#,
    );
    while line.len() <= MAX_POPUP_ANSWER_BYTES {
        line.push(' ');
    }
    let error: String = parse_answer_line(line.as_str()).expect_err("an oversized line is refused");
    assert!(error.contains("size limit"));
}

/// Unknown top-level and scope fields are refused.
#[test]
fn unknown_fields_are_refused() {
    let top: &str = r#"{"decision":"allow","duration":"forever","scope":{"kind":"program"},"answered_by":"person","extra":1}"#;
    assert!(parse_answer_line(top).is_err());
    let scope: &str = r#"{"decision":"allow","duration":"forever","scope":{"kind":"program","extra":1},"answered_by":"person"}"#;
    assert!(parse_answer_line(scope).is_err());
    let port: &str = r#"{"decision":"allow","duration":"forever","scope":{"kind":"program-port","port":443,"protocol":"tcp","extra":1},"answered_by":"person"}"#;
    assert!(parse_answer_line(port).is_err());
}

/// Malformed lines,
/// several lines and bad values are refused.
#[test]
fn malformed_answers_are_refused() {
    for line in [
        "",
        "not json",
        "[]",
        "{\"decision\":\"allow\"}",
        r#"{"decision":"allow","duration":"7-minutes","scope":{"kind":"program"},"answered_by":"person"}"#,
        r#"{"decision":"allow","duration":"forever","scope":{"kind":"program"},"answered_by":"machine"}"#,
    ] {
        assert!(
            parse_answer_line(line).is_err(),
            "line {line:?} must be refused"
        );
    }
    let two_lines: &str = "{\"decision\":\"allow\",\"duration\":\"forever\",\"scope\":{\"kind\":\"program\"},\"answered_by\":\"person\"}\n{}\n";
    assert!(parse_answer_line(two_lines).is_err());
    let zero_port: &str = r#"{"decision":"allow","duration":"forever","scope":{"kind":"program-port","port":0,"protocol":"tcp"},"answered_by":"person"}"#;
    assert!(parse_answer_line(zero_port).is_err());
    let empty_address: &str = r#"{"decision":"allow","duration":"forever","scope":{"kind":"program-address","address":""},"answered_by":"person"}"#;
    assert!(parse_answer_line(empty_address).is_err());
}

/// The countdown never answers with allow.
#[test]
fn countdown_allow_is_refused() {
    let line: &str = r#"{"decision":"allow","duration":"30-seconds","scope":{"kind":"program"},"answered_by":"countdown"}"#;
    let error: String = parse_answer_line(line).expect_err("countdown allow is refused");
    assert!(error.contains("countdown"));
}

/// A port or address scope answers only the exact port,
/// protocol or address that was asked about.
#[test]
fn answer_must_match_the_question_asked() {
    let event: UndecidedEvent = asked_event();
    let matching_port: PopupAnswer = parse_answer_line(
        r#"{"decision":"allow","duration":"forever","scope":{"kind":"program-port","port":443,"protocol":"tcp"},"answered_by":"person"}"#,
    )
    .expect("the port answer parses");
    assert!(answer_matches_question(&matching_port, &event));
    let other_port: PopupAnswer = parse_answer_line(
        r#"{"decision":"allow","duration":"forever","scope":{"kind":"program-port","port":80,"protocol":"tcp"},"answered_by":"person"}"#,
    )
    .expect("the port answer parses");
    assert!(!answer_matches_question(&other_port, &event));
    let other_protocol: PopupAnswer = parse_answer_line(
        r#"{"decision":"allow","duration":"forever","scope":{"kind":"program-port","port":443,"protocol":"udp"},"answered_by":"person"}"#,
    )
    .expect("the port answer parses");
    assert!(!answer_matches_question(&other_protocol, &event));
    let matching_address: PopupAnswer = parse_answer_line(
        r#"{"decision":"block","duration":"forever","scope":{"kind":"program-address","address":"203.0.113.5"},"answered_by":"person"}"#,
    )
    .expect("the address answer parses");
    assert!(answer_matches_question(&matching_address, &event));
    let other_address: PopupAnswer = parse_answer_line(
        r#"{"decision":"block","duration":"forever","scope":{"kind":"program-address","address":"198.51.100.1"},"answered_by":"person"}"#,
    )
    .expect("the address answer parses");
    assert!(!answer_matches_question(&other_address, &event));
}

/// Every duration maps to its expiry and scopes map to limits and rule target.
#[test]
fn duration_and_scope_build_the_stored_rule() {
    let event: UndecidedEvent = asked_event();
    let expected: [(PopupDuration, Expiry); 6] = [
        (
            PopupDuration::Seconds30,
            Expiry::At {
                unix_seconds: 130,
            },
        ),
        (
            PopupDuration::Minutes5,
            Expiry::At {
                unix_seconds: 400,
            },
        ),
        (
            PopupDuration::Minutes15,
            Expiry::At {
                unix_seconds: 1_000,
            },
        ),
        (
            PopupDuration::Minutes30,
            Expiry::At {
                unix_seconds: 1_900,
            },
        ),
        (
            PopupDuration::Hour1,
            Expiry::At {
                unix_seconds: 3_700,
            },
        ),
        (
            PopupDuration::Hours12,
            Expiry::At {
                unix_seconds: 43_300,
            },
        ),
    ];
    for (duration, expiry) in expected {
        assert_eq!(expiry_for(duration, 100, 7), expiry);
    }
    assert_eq!(
        expiry_for(PopupDuration::UntilRestart, 100, 7),
        Expiry::UntilRestart {
            boot_id: 7,
        }
    );
    assert_eq!(expiry_for(PopupDuration::Forever, 100, 7), Expiry::Forever);
    let address_answer: PopupAnswer = parse_answer_line(
        r#"{"decision":"block","duration":"forever","scope":{"kind":"program-address","address":"203.0.113.5"},"answered_by":"person"}"#,
    )
    .expect("the address answer parses");
    let rule: Rule = rule_for_answer(
        &address_answer,
        12,
        &event,
        Some("Contoso".to_string()),
        100,
        7,
    );
    assert_eq!(rule.id, "popup-12");
    assert_eq!(rule.action, Action::Block);
    assert_eq!(
        rule.target,
        Target::Program {
            path: WindowsPath::new(r"C:\Apps\ace.exe"),
            signer: Some("Contoso".to_string()),
            limit: Some(Limit::Address {
                address: "203.0.113.5".to_string(),
            }),
        }
    );
    let port_answer: PopupAnswer = parse_answer_line(
        r#"{"decision":"allow","duration":"until-restart","scope":{"kind":"program-port","port":443,"protocol":"tcp"},"answered_by":"person"}"#,
    )
    .expect("the port answer parses");
    assert_eq!(
        rule_for_answer(&port_answer, 13, &event, None, 100, 7).target,
        Target::Program {
            path: WindowsPath::new(r"C:\Apps\ace.exe"),
            signer: None,
            limit: Some(Limit::Port {
                port: PortLimit {
                    port: 443,
                    protocol: PortProtocol::Tcp,
                },
            }),
        }
    );
    let seen: SeenTarget = seen_target_for_question(&event, Some("Contoso".to_string()));
    assert_eq!(
        seen,
        SeenTarget::Program {
            path: WindowsPath::new(r"C:\Apps\ace.exe"),
            signer: Some("Contoso".to_string()),
        }
    );
}
