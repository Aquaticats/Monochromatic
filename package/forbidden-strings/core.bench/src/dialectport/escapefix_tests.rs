//! Tests for the escape and verbose-whitespace rewrite pass.

use super::fix_escapes;

/// An unterminated class keeps its characters and gets no invented closing bracket.
///
/// What:
///  fixes `[abc`,
///  which has no closing `]`.
///  Why:
///  the class sanitizer dropped the last byte and appended a bracket,
///  turning it into `[ab]`.
#[test]
fn unterminated_class_keeps_its_last_character() {
    assert_eq!(fix_escapes("[abc"), "[abc");
}

/// Non-ASCII characters survive escape fixing and class sanitizing.
///
/// What:
///  fixes a literal and a class carrying `é`.
///  Why:
///  the byte-as-char casts in both loops produced a Latin-1 mis-decode.
#[test]
fn non_ascii_characters_survive_escape_fixing() {
    assert_eq!(fix_escapes("caf\u{00e9}"), "caf\u{00e9}");
    assert_eq!(fix_escapes("[\u{00e9}]"), "[\u{00e9}]");
}
