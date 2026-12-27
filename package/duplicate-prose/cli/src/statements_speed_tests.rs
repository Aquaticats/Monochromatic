//! What:
//!     Times cutting statements over a long line of short sentences at two sentence counts in turns
//!     and fails when the time grows much faster than the line's length.
//! Why:
//!     Every sentence under six words joins the statement before it,
//!     and recounting that growing statement on each join would pass correctness tests
//!     and only slow down on a long paragraph.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // statements-speed.unit.test.ts
//! ```

/// Import the statement cut from the statements module.
/// What:
///     `statements_of_place` cuts one place's text into statements with word counts.
/// Why:
///     The speed test times the same cut the later rerank step calls on each place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { statementsOfPlace } from './statements.ts';
/// ```
use crate::statements::statements_of_place;
/// Import the shared growth measurement.
/// What:
///     `assert_time_grows_linearly` times a function at two input sizes in turns on the thread's
///     processor clock and fails when the larger input took more than eight times the smaller
///     for four times the input.
/// Why:
///     It is the repository's helper for a function over large input,
///     with its measured spread documented beside it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { expectLinearTimeGrowth } from '@monochromatic-dev/test-harness-core-expect';
/// ```
use monochromatic_time_growth_with_input_size::assert_time_grows_linearly;
/// Import the hiding of a value from the optimizer.
/// What:
///     `black_box(value)` returns its argument while telling the compiler to assume it is observed.
/// Why:
///     A statement list nobody reads could be skipped and look infinitely fast.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No 1:1 equivalent.
/// ```
use std::hint::black_box;

/// What:
///     How many sentences one series starts with.
/// Why:
///     The helper doubles the first size until one run takes 250 microseconds;
///     this count starts close enough that a few doublings suffice in a release build
///     and the larger input stays small enough to keep the suite quick.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FIRST_SENTENCE_COUNT = 300;
/// ```
const FIRST_SENTENCE_COUNT: usize = 300;

/// What:
///     One sentence under six words repeated in the generated long line.
/// Why:
///     Each sentence joins the statement before it,
///     so a cut that recounts the joined statement every time shows its quadratic cost here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SHORT_SENTENCE = 'One short line. ';
/// ```
const SHORT_SENTENCE: &str = "One short line. ";

/// What:
///     Builds one line holding the requested number of short sentences.
/// Why:
///     Rebuilding the input inside the timed builder keeps memory growth out of the timed work.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function lineOf(sentences: number): string {
///   return SHORT_SENTENCE.repeat(sentences);
/// }
/// ```
fn line_of(sentences: usize) -> String {
    return SHORT_SENTENCE.repeat(sentences);
}

/// What:
///     Cuts the generated line into statements and hides the result from the optimizer.
/// Why:
///     The whole cut is timed,
///     including the final allocation of the returned statements.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readAll(text: &mut str) {
///   black_box(statementsOfPlace(text));
/// }
/// ```
fn read_all(text: &mut str) {
    // `black_box` forces every statement to be built before the call returns.
    black_box(statements_of_place(text));
}

/// What:
///     Checks that cutting a long line of short sentences grows linearly with its length.
/// Why:
///     The test runner discovers and runs this test,
///     and a quadratic join fails it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('cutting statements grows linearly with the line length', () => {
///   assertTimeGrowsLinearly('a line of short sentences', FIRST_SENTENCE_COUNT, lineOf, readAll);
/// });
/// ```
#[test]
fn cutting_statements_grows_linearly_with_the_line_length() {
    // The helper builds inputs through `line_of` and times `read_all` at four times the line length.
    assert_time_grows_linearly(
        "a line of many short sentences",
        FIRST_SENTENCE_COUNT,
        |sentences: usize| return line_of(sentences),
        |text: &mut String| read_all(text.as_mut_str()),
    );
}
