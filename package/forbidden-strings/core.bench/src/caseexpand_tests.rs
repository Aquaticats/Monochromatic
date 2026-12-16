//! Tests for the inline case-flag three-casing expander.

use super::expand_case;

/// A bare scoped-off flag turns case sensitivity back on for the rest of its scope.
///
/// What:
///  expands `(?i)a(?-i)b` and checks only the `a` run is three-cased.
///  Why:
///  the bare `(?-i)` was emitted as a literal-matching group while the flag stayed on.
#[test]
fn bare_scoped_off_flag_turns_case_sensitivity_back_on() {
    assert_eq!(expand_case("(?i)a(?-i)b"), "(?:a|A)b");
}

/// A bare scoped-off flag inside a group ends with that group.
///
/// What:
///  expands `(?i:a(?-i)b)c` and checks the outer `c` stays case-sensitive.
///  Why:
///  the flag state after the inner group must be the outer scope's.
#[test]
fn bare_scoped_off_flag_inside_a_group_ends_at_the_group() {
    assert_eq!(expand_case("(?i:a(?-i)b)c"), "(?:(?:a|A)b)c");
}

/// A bare scoped-off flag with no enclosing flag is dropped,
/// since case-sensitive is the engine default.
///
/// What:
///  expands `(?-i)abc` and checks the flag text is gone.
///  Why:
///  the engine rejects inline case flags and the pattern already means the case-sensitive form.
#[test]
fn bare_scoped_off_flag_alone_is_dropped() {
    assert_eq!(expand_case("(?-i)abc"), "abc");
}

/// Non-ASCII characters survive case expansion intact.
///
/// What:
///  expands a literal and a class carrying `é`.
///  Why:
///  byte-as-char casts turned the two UTF-8 bytes into a Latin-1 mis-decode,
///  and the class walker split a byte.
#[test]
fn non_ascii_characters_survive_case_expansion() {
    assert_eq!(
        expand_case("(?i)caf\u{00e9}"),
        "(?:caf\u{00e9}|Caf\u{00e9}|CAF\u{00e9})"
    );
    assert_eq!(expand_case("(?i)[\u{00e9}]"), "[\u{00e9}]");
}

/// An unbalanced group keeps the characters it holds.
///
/// What:
///  expands `(?i)(ab`,
///  whose group never closes,
///  and checks the `b` survives.
///  Why:
///  the bogus closing index dropped the last byte.
#[test]
fn unbalanced_group_keeps_its_content() {
    assert_eq!(expand_case("(?i)(ab"), "((?:ab|Ab|AB)");
}
