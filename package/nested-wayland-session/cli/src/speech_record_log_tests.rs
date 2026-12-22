//! Unit tests for the shared speech event log format and text cleanup.

/// Imports the items under test from the parent module.
use super::{
    BEGIN_EVENT,
    END_EVENT,
    ERROR_EVENT,
    READY_EVENT,
    STOP_EVENT,
    SpeechLogEvent,
    clean_delivered_text,
    decode_hex,
    encode_event,
    encode_hex,
    parse_event_line,
};

/// Every event variant survives an encode,
///  line parse,
///  and decode round trip,
///  including non-ASCII text with spaces and newlines.
#[test]
fn events_round_trip_through_their_line_format() {
    let events = [
        SpeechLogEvent::Ready {
            pid: 4321,
            at_ms: 1_700_000_000_001,
        },
        SpeechLogEvent::Begin {
            sequence: 7,
            at_ms: 1_700_000_000_002,
            text: "Björk said:\nHello & <world>".to_owned(),
        },
        SpeechLogEvent::End {
            sequence: 7,
            at_ms: 1_700_000_000_003,
        },
        SpeechLogEvent::Stop {
            sequence: 8,
            at_ms: 1_700_000_000_004,
        },
        SpeechLogEvent::Error {
            message: "user speech service at unix socket /run/user/1000/a.sock: refused".to_owned(),
        },
    ];
    for event in &events {
        let encoded = encode_event(event);
        assert!(
            encoded.ends_with('\n'),
            "encoded event has no newline: {encoded:?}"
        );
        assert_eq!(
            encoded.matches('\n').count(),
            1,
            "encoded event spans lines: {encoded:?}"
        );
        let line = encoded.trim_end_matches('\n');
        let parsed = parse_event_line(line).expect("a round-tripped event line parses");
        assert_eq!(&parsed, event);
    }
}

/// A begin with empty text still has its fourth field and decodes to an empty string.
#[test]
fn a_begin_with_empty_text_round_trips() {
    let event = SpeechLogEvent::Begin {
        sequence: 1,
        at_ms: 2,
        text: String::new(),
    };
    let line = encode_event(&event);
    let parsed = parse_event_line(line.trim_end_matches('\n')).expect("empty begin parses");
    assert_eq!(parsed, event);
}

/// Unknown prefixes,
///  missing fields,
///  extra fields,
///  and bad numbers are refused.
#[test]
fn malformed_event_lines_are_refused() {
    let bad_lines = [
        "",
        "bogus 1 2",
        "ready",
        "ready not-a-pid 10",
        "ready 1 not-a-time",
        "ready 1 2 extra",
        "begin 1 2",
        "begin 1 2 0",
        "begin 1 2 zz",
        "begin 1 2 ff",
        "begin 1 2 4142 extra",
        "end 1",
        "stop 1 2 extra",
        "end 1 not-a-time",
        "error",
        "error zz",
        "error 4142 extra",
        "error 4142 3",
    ];
    for line in bad_lines {
        let outcome = parse_event_line(line);
        assert!(
            outcome.is_err(),
            "{line:?} should be refused, got {outcome:?}"
        );
    }
}

/// The event prefix constants are the words the module writes.
#[test]
fn event_prefixes_are_stable() {
    assert_eq!(READY_EVENT, "ready");
    assert_eq!(BEGIN_EVENT, "begin");
    assert_eq!(END_EVENT, "end");
    assert_eq!(STOP_EVENT, "stop");
    assert_eq!(ERROR_EVENT, "error");
}

/// Hex encoding preserves every byte and rejects malformed text.
#[test]
fn hex_encoding_round_trips_and_refuses_bad_text() {
    let raw = b"\x00\x01 hello \xc3\xb6\n\xff";
    let encoded = encode_hex(raw);
    assert_eq!(encoded, "00012068656c6c6f20c3b60aff");
    assert_eq!(decode_hex(&encoded).expect("encoded hex decodes"), raw);
    assert_eq!(decode_hex("4A4a").expect("uppercase hex decodes"), b"JJ");
    assert!(decode_hex("0").is_err());
    assert!(decode_hex("zz").is_err());
    assert!(decode_hex("4g").is_err());
}

/// Speech-dispatcher's wrapper,
///  index marks,
///  and text-mode escapes are removed from the recorded words.
#[test]
fn delivered_text_is_cleaned_to_the_spoken_words() {
    assert_eq!(
        clean_delivered_text(
            "<speak>Hello, world!<mark name=\"__spd_0\"/> Second sentence &amp; &lt;tag&gt;</speak>",
        ),
        "Hello, world! Second sentence & <tag>",
    );
    assert_eq!(clean_delivered_text("plain words"), "plain words");
    assert_eq!(clean_delivered_text("<speak>no close"), "<speak>no close");
    assert_eq!(
        clean_delivered_text("<speak>open mark <mark name=\"__spd_9\""),
        "<speak>open mark <mark name=\"__spd_9\"",
    );
    assert_eq!(
        clean_delivered_text("ampersand & alone"),
        "ampersand & alone"
    );
    assert_eq!(
        clean_delivered_text(
            "<speak><mark name=\"0:3\"/>Yes <mark name=\"4:10\"/>button</speak>",
        ),
        "Yes button",
    );
}
