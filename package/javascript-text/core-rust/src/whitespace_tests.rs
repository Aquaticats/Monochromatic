//! What:
//!  Tests for the ECMAScript whitespace set and the three trims.
//! Why:
//!  They pin the exact set and the U+0085 and U+FEFF answers a real Node run gave.

/// Import the test for a character JavaScript trims,
/// and the trim of both ends as JavaScript does it,
/// and the trim of the end as JavaScript does it,
/// and the trim of the start as JavaScript does it.
use crate::whitespace::{
    is_javascript_whitespace,
    trim_javascript,
    trim_javascript_end,
    trim_javascript_start,
};

/// Every character ECMAScript trims,
/// each once.
const TRIMMED: &[char] = &[
    '\u{0009}', '\u{000a}', '\u{000b}', '\u{000c}', '\u{000d}', '\u{0020}', '\u{00a0}', '\u{1680}',
    '\u{2000}', '\u{2001}', '\u{2002}', '\u{2003}', '\u{2004}', '\u{2005}', '\u{2006}', '\u{2007}',
    '\u{2008}', '\u{2009}', '\u{200a}', '\u{2028}', '\u{2029}', '\u{202f}', '\u{205f}', '\u{3000}',
    '\u{feff}',
];

/// Characters that are not ECMAScript whitespace.
const KEPT: &[char] = &[
    '\u{0085}', '\u{180e}', '\u{200b}', '\u{200c}', '\u{200d}', '\u{2060}', 'x', '\u{0000}',
    '\u{001f}',
];

#[test]
fn whitespace_set_is_exactly_ecmascript_whitespace() {
    for character in TRIMMED {
        assert!(is_javascript_whitespace(*character), "{character:?}");
    }
    for character in KEPT {
        assert!(!is_javascript_whitespace(*character), "{character:?}");
    }
}

#[test]
fn trims_match_node_for_u0085_and_ufeff() {
    // Node.js v26.15.1: "\u0085".trim() is "\u0085";
    // "\uFEFF1\uFEFF".trim() is "1";
    // " \t\n".trim() is "".
    assert_eq!(
        trim_javascript("\u{0085} 1 \u{0085}"),
        "\u{0085} 1 \u{0085}"
    );
    assert_eq!(trim_javascript("\u{feff}1\u{feff}"), "1");
    assert_eq!(
        trim_javascript(
            "\t\n\u{000B}\u{000C}\r \u{00A0}\u{1680}\u{2000}\u{200A}\u{2028}\u{2029}\u{202F}\u{205F}\u{3000}\u{FEFF}x\u{FEFF}"
        ),
        "x"
    );
    assert_eq!(trim_javascript(""), "");
    assert_eq!(trim_javascript(" \t\n"), "");
}

#[test]
fn start_and_end_trims_match_node() {
    assert_eq!(trim_javascript_start("\u{0085}x"), "\u{0085}x");
    assert_eq!(trim_javascript_start("\u{feff}\u{2028}x "), "x ");
    assert_eq!(
        trim_javascript_end("\u{feff}pid 1\u{2029}"),
        "\u{feff}pid 1"
    );
    assert_eq!(trim_javascript_end("\u{0085}"), "\u{0085}");
    assert_eq!(trim_javascript_end(""), "");
}
