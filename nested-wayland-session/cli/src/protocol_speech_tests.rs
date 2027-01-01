//! Unit tests for the `speech` command parser.

/// Imports the command type and the parser under test.
use super::{
    DEFAULT_SPEECH_TIMEOUT_MS,
    parse,
};
use crate::protocol::{
    Command,
    parse_command,
};

/// The documented `--since N --quiet-ms M` form parses with the default timeout.
#[test]
fn the_documented_form_parses() {
    let command = parse_command("speech --since 3 --quiet-ms 500").expect("parse speech");
    let expected = Command::Speech(super::SpeechRequest {
        after_sequence: 3,
        quiet_ms: 500,
        timeout_ms: DEFAULT_SPEECH_TIMEOUT_MS,
        unregistered_app_status: false,
    });
    assert_eq!(command, expected);
}

/// Joined spellings,
/// option order,
/// timeout,
/// and the status flag all parse.
#[test]
fn options_parse_in_any_order_and_joined_form() {
    let command = parse_command(
        "speech --unregistered-app=status --timeout-ms=2500 --quiet-ms=700 --since=0",
    )
    .expect("parse speech");
    assert_eq!(
        command,
        Command::Speech(super::SpeechRequest {
            after_sequence: 0,
            quiet_ms: 700,
            timeout_ms: 2500,
            unregistered_app_status: true,
        })
    );
}

/// Missing,
/// repeated,
/// unknown,
/// and out-of-range options fail with a clear message.
#[test]
fn malformed_speech_options_are_rejected() {
    for (line, expected) in [
        ("speech", "requires --since"),
        ("speech --since 0", "requires --quiet-ms"),
        ("speech --since 0 --quiet-ms 1 --quiet-ms 2", "given twice"),
        ("speech --since x --quiet-ms 1", "whole number"),
        (
            "speech --since 0 --quiet-ms 1 --timeout-ms 0",
            "must be from 1",
        ),
        (
            "speech --since 0 --quiet-ms 1 --unregistered-app=error",
            "only --unregistered-app=status",
        ),
        ("speech --since 0 --quiet-ms 1 --bogus", "does not take"),
    ] {
        let error = parse_command(line).expect_err(line);
        assert!(error.contains(expected), "{line}: {error}");
    }
}

/// A bare `--unregistered-app` token is rejected instead of silently ignored.
#[test]
fn a_bare_unregistered_flag_is_rejected() {
    let mut tokens = "speech --since 0 --quiet-ms 1 --unregistered-app".split_whitespace();
    let _verb = tokens.next();
    let error = parse(&mut tokens).expect_err("bare flag must fail");
    assert!(error.contains("--unregistered-app"), "{error}");
}
