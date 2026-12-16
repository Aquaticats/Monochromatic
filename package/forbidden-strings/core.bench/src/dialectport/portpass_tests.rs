//! Tests for the per-pattern porting pass.

use super::{
    MONGODB_CORE,
    port_source,
};

/// A rule that merely starts like the mongodb rule ports faithfully.
///
/// What:
///  ports a `\b(mongodb...` rule that is not the connection-string rule and checks it keeps its own body.
///  Why:
///  the reshape matched any rule with that prefix and replaced it with the hardcoded connection-string core.
#[test]
fn a_mongodb_rule_that_is_not_the_connection_string_rule_ports_faithfully() {
    let (output, rules) = port_source("/\\b(mongodbother)/");
    assert_eq!(output, "/\\b(?:mongodbother)/");
    assert!(!rules[0].reshape);
    assert_ne!(rules[0].ported, MONGODB_CORE);
}

/// The connection-string rule still takes its credential-core reshape.
///
/// What:
///  ports the source shape of the shipped mongodb rule and checks it becomes the core.
///  Why:
///  the guard must keep the intended rule reshaped while rejecting look-alikes.
#[test]
fn the_connection_string_rule_keeps_its_credential_core_reshape() {
    let source = "\\b(mongodb(?:\\+srv)?://(?:[!-9;-~]{3,50}):(?:[!-?A-~]{3,88})@host)";
    let (output, rules) = port_source(&format!("/{source}/"));
    assert_eq!(output, format!("/{MONGODB_CORE}/"));
    assert!(rules[0].reshape);
}

/// Non-ASCII characters survive the whole port pass.
///
/// What:
///  ports `/café/` through every pass.
///  Why:
///  each byte-as-char loop corrupted the two UTF-8 bytes a little more.
#[test]
fn non_ascii_rule_bodies_survive_the_whole_port_pass() {
    let (output, _rules) = port_source("/caf\u{00e9}/");
    assert_eq!(output, "/caf\u{00e9}/");
}

/// An unbalanced group ports without losing its last character.
///
/// What:
///  ports `/(abc/`, whose group never closes, and checks the `c` survives.
///  Why:
///  the bogus closing index dropped the last byte and invented a closing parenthesis.
#[test]
fn unbalanced_parenthesis_ports_without_losing_the_last_character() {
    let (output, _rules) = port_source("/(abc/");
    assert_eq!(output, "/(?:abc/");
}

/// An unmatched complement open does not panic the port pass.
///
/// What:
///  ports `/a~(/(`... a complement open with no closing parenthesis.
///  Why:
///  the bogus closing index made the slice run backwards and panic.
#[test]
fn unmatched_complement_group_does_not_panic() {
    let (output, _rules) = port_source("/a~(2/".replace("~(2", "~(").as_str());
    assert_eq!(output, "/a~(2/");
}
