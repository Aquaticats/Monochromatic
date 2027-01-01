//! Independent controls for accepted and rejected verification input.
//! Campaign seeds stay with the fuzz targets.
use super::{
    ControlsKey,
    check_commit_shape_log,
    check_commit_shape_trace,
    check_controls_record,
    check_gate_record,
    check_policy_events,
    extract_policy_events,
    parse_commit_shape_log,
    parse_commit_shape_trace,
    parse_gate_record,
    record_is_of_controls,
};

#[test]
fn log_records_keep_their_boundaries() {
    let pair = "commit\0\u{001e}commit\0";
    assert_eq!(parse_commit_shape_log(pair).expect("two commits").len(), 2);
    check_commit_shape_log(pair.as_bytes());
    let torn = "commit\0\u{001e}incomplete";
    assert!(parse_commit_shape_log(torn).is_err());
    check_commit_shape_log(torn.as_bytes());
}

#[test]
fn round_trip_checks_the_header_and_count() {
    let accepted = r#"{"schemaVersion":1,"source":"fixture","commitCount":1,"pathCount":0,"commits":[{"changes":[]}]}"#;
    parse_commit_shape_trace(accepted).expect("a single empty commit");
    check_commit_shape_trace(accepted.as_bytes());
    let changed = accepted.replace("\"commitCount\":1", "\"commitCount\":0");
    assert!(parse_commit_shape_trace(&changed).is_err());
    check_commit_shape_trace(changed.as_bytes());
}

#[test]
fn a_non_event_cannot_mask_a_sequence_gap() {
    let message = r#"{"schemaVersion":1,"sequence":0,"type":"warning"}"#;
    let out_of_order = format!("{message}\n{message}");
    let parsed = extract_policy_events(&out_of_order);
    assert_eq!(parsed.events.len(), 2);
    assert_eq!(parsed.issues.len(), 1);
    check_policy_events(message.as_bytes());
    check_policy_events(out_of_order.as_bytes());
    check_policy_events(b"{");
}

#[test]
fn a_torn_gate_record_is_distinct_from_an_empty_object() {
    let object = br#"{"tests":true,"clippy":true}"#;
    assert!(parse_gate_record(object).expect("JSON").is_some());
    check_gate_record(object);
    assert!(parse_gate_record(b"false").expect("scalar").is_none());
    check_gate_record(b"false");
    assert!(parse_gate_record(b"{").is_err());
    check_gate_record(b"{");
}

#[test]
fn an_unreadable_member_cannot_prove_a_shorter_control_list() {
    let valid = br#"{"controlsSha256":"example","controls":["second","first"]}"#;
    let invalid = br#"{"controlsSha256":"example","controls":["second","first",false]}"#;
    let key = ControlsKey {
        sha256: String::from("example"),
        names: vec![String::from("first"), String::from("second")],
    };
    let good = parse_gate_record(valid).expect("JSON").expect("record");
    let bad = parse_gate_record(invalid).expect("JSON").expect("record");
    assert!(record_is_of_controls(&good, &key));
    assert!(!record_is_of_controls(&bad, &key));
    check_controls_record(valid);
    check_controls_record(invalid);
    check_controls_record(b"{}");
    check_controls_record(b"{");
}
