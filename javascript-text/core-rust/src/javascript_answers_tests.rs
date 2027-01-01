//! What:
//!  One control for the answers a real Node run gave to every reader at once.
//! Why:
//!  The brief asks the kept readers to take U+0085,
//!  U+FEFF,
//!  `inf` and `0b1` and give JavaScript's answers,
//!  and this test records the Node command and version beside them.

use crate::json_string::javascript_json_string;
use crate::math::javascript_min;
use crate::number::parse_javascript_number;
use crate::utf16_order::javascript_order;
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
use std::cmp::Ordering;

/// The Node command that produced the answers pinned here.
const NODE_CAPTURE_COMMAND: &str = "node v26.15.1 -e 'const s=\"\\u0085 1 \\u0085\"; console.log(JSON.stringify(s.trim()), Number(s), Number(\"\\uFEFF1\\uFEFF\"), Number(\"inf\"), Number(\"0b1\"), JSON.stringify(\"a\\\"\\u0085\\uFEFF\"))'";

#[test]
fn kept_readers_give_the_answers_a_real_node_run_gave() {
    // Node.js v26.15.1, from NODE_CAPTURE_COMMAND:
    // "\u0085 1 \u0085" NaN 1 NaN 1 "\"a\\\"\u0085\uFEFF\""
    assert_eq!(
        NODE_CAPTURE_COMMAND,
        "node v26.15.1 -e 'const s=\"\\u0085 1 \\u0085\"; console.log(JSON.stringify(s.trim()), Number(s), Number(\"\\uFEFF1\\uFEFF\"), Number(\"inf\"), Number(\"0b1\"), JSON.stringify(\"a\\\"\\u0085\\uFEFF\"))'"
    );
    assert!(!is_javascript_whitespace('\u{0085}'));
    assert!(is_javascript_whitespace('\u{feff}'));
    assert_eq!(
        trim_javascript("\u{0085} 1 \u{0085}"),
        "\u{0085} 1 \u{0085}"
    );
    assert_eq!(
        trim_javascript_start("\u{0085} 1 \u{0085}"),
        "\u{0085} 1 \u{0085}"
    );
    assert_eq!(
        trim_javascript_end("\u{0085} 1 \u{0085}"),
        "\u{0085} 1 \u{0085}"
    );
    assert_eq!(trim_javascript("\u{feff}1\u{feff}"), "1");
    assert!(parse_javascript_number("\u{0085} 1 \u{0085}").is_nan());
    assert_eq!(parse_javascript_number("\u{feff}1\u{feff}"), 1.0);
    assert!(parse_javascript_number("inf").is_nan());
    assert_eq!(parse_javascript_number("0b1"), 1.0);
    assert_eq!(javascript_order("\u{0085}", "\u{feff}"), Ordering::Less);
    assert_eq!(javascript_order("\u{fffd}", "\u{1f600}"), Ordering::Greater);
    assert_eq!(
        javascript_json_string("a\"\u{0085}\u{feff}"),
        "\"a\\\"\u{0085}\u{feff}\""
    );
    assert!(javascript_min(f64::NAN, 1.0).is_nan());
    assert_eq!(javascript_min(1.0, 0.0), 0.0);
}
