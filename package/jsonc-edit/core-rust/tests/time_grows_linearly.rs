//! What:
//!  The JSONC parser and writer are timed at two sizes of input,
//!  and each test fails when the time grows much faster than the input.
//! Why:
//!  Each shape here is one that would expose a part doing work for every pair of items.
//!  Nesting is not among them:
//!  the parser refuses more than 512 containers inside each other,
//!  so depth does not grow with the input.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // time-grows-linearly.unit.test.ts
//! ```

// The measured clock exists on Unix only, so this file is empty elsewhere.
#![cfg(unix)]

use monochromatic_empty_home as _;

/// What:
///     `#[path = "..."] mod time_growth;` compiles the named file as a module of this test program,
///     as if its text stood here.
///     It is the one source file of `package/time-growth-with-input-size/core-rust`.
/// Why:
///     This crate goes to crates.io and cannot list that unpublished package as a development dependency;
///     the package's `README.md` says why.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as timeGrowth from '../../../time-growth-with-input-size/core-rust/src/index.ts';
/// ```
#[path = "../../../time-growth-with-input-size/core-rust/src/lib.rs"]
mod time_growth;

/// Import the writer.
/// What:
///     `emit_jsonc_value` writes a parsed value back as text with its comments.
/// Why:
///     The comment test writes what it parsed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { emitJsoncValue } from '../src/index.ts';
/// ```
use monochromatic_jsonc_edit::emit_jsonc_value;
/// Import the parser.
/// What:
///     `parse_jsonc` reads JSON with comments into a tree of values.
/// Why:
///     Two tests time it alone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { parseJsonc } from '../src/index.ts';
/// ```
use monochromatic_jsonc_edit::parse_jsonc;
/// Import the parser that remembers positions.
/// What:
///     `parse_jsonc_with_spans` also answers the line and column where every value and key stands.
/// Why:
///     Counting positions is a part of its own that could grow with the square of the input.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { parseJsoncWithSpans } from '../src/index.ts';
/// ```
use monochromatic_jsonc_edit::parse_jsonc_with_spans;
/// Import the hiding of a value from the optimiser.
/// What:
///     `black_box(x)` returns `x` while telling the compiler to assume it is used.
/// Why:
///     The timed work must not be skipped because nobody reads its result.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No 1:1 equivalent.
/// ```
use std::hint::black_box;

/// What:
///     A list of `members` objects,
///     one to a line,
///     each with a comment.
/// Why:
///     Every value and key has a position.
///     Counting each one's line from the start of the text would grow with the square of the length.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function manyMembers(members: number): string
/// ```
fn many_members(members: usize) -> String {
    // What:     `String::from("...")` makes an owned, growable text (its sibling `&str` only borrows one).
    // Why:      The members are added to it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let text = '[\n';
    // ```
    let mut text: String = String::from("[\n");
    for index in 0..members {
        // What:     `.push_str(&x)` appends; `&` lends the formatted piece and `{{` is a literal `{`.
        // Why:      One member and its comment.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // text += `  {"name": "package-${index}"}, // member ${index}\n`;
        // ```
        text.push_str(&format!(
            "  {{\"name\": \"package-{index}\", \"size\": {index}}}, // member {index}\n"
        ));
    }
    text.push_str("]\n");
    // The whole document.
    return text;
}

/// What:
///     One object member with `lines` comment lines above it.
/// Why:
///     The parser joins the lines into one comment.
///     Building the joined text anew for each line would grow with the square of their number.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function manyCommentLines(lines: number): string
/// ```
fn many_comment_lines(lines: usize) -> String {
    let mut text: String = String::from("{\n");
    for index in 0..lines {
        text.push_str(&format!("  // line {index} of one long comment\n"));
    }
    text.push_str("  \"key\": 1\n}\n");
    return text;
}

/// What:
///     A list holding one string made of `escapes` escaped characters.
///     `r#"..."#` is a text in which `\` means itself and `"` needs no escape.
/// Why:
///     Decoding goes from escape to escape;
///     looking from the start of the string at each one would grow with the square of its length.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function longEscapedString(escapes: number): string
/// ```
fn long_escaped_string(escapes: usize) -> String {
    // What:     `x.repeat(n)` is the text written `n` times; `String + &str` appends.
    // Why:      A newline, an e with an accent and a quote, each written as an escape.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return '["' + String.raw`\n\u00e9\"`.repeat(escapes) + '"]';
    // ```
    return String::from("[\"") + &r#"\n\u00e9\""#.repeat(escapes) + "\"]";
}

/// What:
///     `#[test]` marks a test.
///     `time_growth::assert_time_grows_linearly` reaches the function inside the included module;
///     `|text: &mut String| { ... }` is the work timed,
///     on the input built by `many_members`.
/// Why:
///     This is how a configuration or a manifest is read when a mistake must be reported with its place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('parses with positions in time that grows with the length', () => { ... });
/// ```
#[test]
fn parsing_many_members_with_their_positions_is_linear() {
    time_growth::assert_time_grows_linearly(
        "a list of many commented objects, parsed with positions",
        2_000,
        many_members,
        |text: &mut String| {
            // What:     `.expect("...")` takes the value out of a result and stops the test on an error.
            // Why:      A document refused early would be timed for almost no work.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // parseJsoncWithSpans(text);
            // ```
            black_box(parse_jsonc_with_spans(text).expect("the document parses"));
        },
    );
}

/// What:
///     Parses and writes back one member under a long comment.
/// Why:
///     Both the joining of comment lines and their writing are on the way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('joins and writes a long comment in time that grows with its length', () => { ... });
/// ```
#[test]
fn a_long_comment_is_joined_and_written_in_linear_time() {
    time_growth::assert_time_grows_linearly(
        "one member under many comment lines, parsed and written back",
        2_000,
        many_comment_lines,
        |text: &mut String| {
            // What:     `&value` lends the parsed tree to the writer.
            // Why:      The writer splits the comment into lines again.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // emitJsoncValue(parseJsonc(text));
            // ```
            let value = parse_jsonc(text).expect("the document parses");
            black_box(emit_jsonc_value(&value));
        },
    );
}

/// What:
///     Parses and decodes one long string of escapes.
/// Why:
///     A long value,
///     such as an embedded script,
///     is read this way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('decodes a long escaped string in time that grows with its length', () => { ... });
/// ```
#[test]
fn a_long_string_of_escapes_is_decoded_in_linear_time() {
    time_growth::assert_time_grows_linearly(
        "one string made of escapes, parsed and decoded",
        5_000,
        long_escaped_string,
        |text: &mut String| {
            let value = parse_jsonc(text).expect("the document parses");
            // What:     `.elements()` answers the list's members and `.text()` a member's string,
            //           each as `Some(..)` or nothing; `.and_then(..)` goes on only from `Some`.
            // Why:      The one string is what is decoded.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const decoded = JSON.parse(text)[0];
            // ```
            let written = value
                .elements()
                .and_then(|elements| return elements.first())
                .and_then(|element| return element.text())
                .expect("the list holds one string");
            black_box(written.decoded().expect("the string decodes"));
        },
    );
}
