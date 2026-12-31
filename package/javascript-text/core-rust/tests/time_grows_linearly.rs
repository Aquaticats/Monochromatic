//! What:
//!  Times each text rule at two sizes of its input.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! describe('the time of the text rules', () => { ... });
//! ```

use monochromatic_empty_home as _;

/// The text rules under test.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { trim, order, jsonString, number } from '@monochromatic-dev/javascript-text';
/// ```
use monochromatic_javascript_text::{
    javascript_json_string,
    javascript_order,
    parse_javascript_number,
    trim_javascript,
};
/// What:
///  Times work at two sizes of its input,
///  and fails the test when the time grew much faster than the input.
/// Why:
///  A limit in seconds cannot tell a slow program from a busy computer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { assertTimeGrowsLinearly } from '@monochromatic-dev/time-growth-with-input-size';
/// ```
use monochromatic_time_growth_with_input_size::assert_time_grows_linearly;

/// So many characters of white space around one letter.
fn padded(count: usize) -> String {
    let padding: String = "\u{feff}".repeat(count);
    return format!("{padding}x{padding}");
}

/// A binary literal of so many digits.
fn literal(count: usize) -> String {
    return format!("0b{}", "1".repeat(count));
}

/// Text in which every other character must be escaped.
fn quoted_text(count: usize) -> String {
    return "\"x".repeat(count);
}

/// Each rule reads its text once,
/// so twice the text takes about twice the time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('the time of a text rule grows with its text', () => ...);
/// ```
#[test]
fn the_time_of_a_text_rule_grows_with_its_text() {
    assert_time_grows_linearly("trimming", 10_000, padded, |text: &mut String| {
        std::hint::black_box(trim_javascript(text.as_str()));
    });
    assert_time_grows_linearly("reading a number", 10_000, literal, |text: &mut String| {
        std::hint::black_box(parse_javascript_number(text.as_str()));
    });
    assert_time_grows_linearly("quoting", 10_000, quoted_text, |text: &mut String| {
        std::hint::black_box(javascript_json_string(text.as_str()));
    });
    assert_time_grows_linearly("comparing", 10_000, quoted_text, |text: &mut String| {
        std::hint::black_box(javascript_order(text.as_str(), text.as_str()));
    });
}
