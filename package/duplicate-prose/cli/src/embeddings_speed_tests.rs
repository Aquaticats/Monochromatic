//! What:
//!     Times the per-passage hash and token estimate over texts at two counts in turns
//!     and fails when the time grows much faster than the text count.
//! Why:
//!     The embed scan hashes and estimates every listed passage before its first request;
//!     a quadratic or repeated pass would pass correctness tests and only slow a full repository run.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // embeddings-speed.unit.test.ts
//! ```

/// Import the per-passage preparation helper from the embeddings module.
/// What:
///     `hash_and_estimate` computes one text's SHA-256 and estimated token count.
/// Why:
///     The speed test times the same work the embed scan does for each passage.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { hashAndEstimate } from './embeddings.ts';
/// ```
use crate::embeddings::hash_and_estimate;
/// Import the shared growth measurement.
/// What:
///     `assert_time_grows_linearly` times a function at two input sizes in turns on the thread's
///     processor clock and fails when the larger input took more than eight times the smaller
///     for four times the input.
/// Why:
///     It is the repository's helper for a function over large input,
/// with its measured spread documented beside it.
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
///     A computed hash nobody reads could be skipped and look infinitely fast.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No 1:1 equivalent.
/// ```
use std::hint::black_box;

/// What:
///     How many texts one series starts with.
/// Why:
///     The helper doubles the first size until one run takes 250 microseconds;
///     this count starts close enough that a few doublings suffice in a release build
///     and the larger input stays small enough to keep the suite quick.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FIRST_TEXT_COUNT = 200;
/// ```
const FIRST_TEXT_COUNT: usize = 200;

/// What:
///     The fixed character length of one generated text.
/// Why:
///     A realistic passage length keeps SHA-256 and the character count in the same work shape.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const TEXT_LENGTH = 120;
/// ```
const TEXT_LENGTH: usize = 120;

/// What:
///     Builds a list of the requested number of distinct texts.
/// Why:
///     Rebuilding the input inside the timed builder keeps memory growth out of the timed work.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function texts(count: number): string[] {
///   return Array.from({ length: count }, (_, index) => `text ${index} `.padEnd(TEXT_LENGTH, 'x'));
/// }
/// ```
fn texts(count: usize) -> Vec<String> {
    return (0..count)
        .map(|index| {
            let prefix: String = format!("text {index} ");
            let padding: usize = TEXT_LENGTH.saturating_sub(prefix.len());
            return format!("{prefix}{}", "x".repeat(padding));
        })
        .collect();
}

/// What:
///     Hashes and estimates every generated text and hides the result from the optimizer.
/// Why:
///     The whole per-passage preparation is timed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function prepareAll(values: string[]) {
///   for (const value of values) black_box(hashAndEstimate(value));
/// }
/// ```
fn prepare_all(values: &[String]) {
    for value in values {
        // `black_box` forces the hash and estimate to be computed before the loop moves on.
        black_box(hash_and_estimate(value.as_str()));
    }
}

/// What:
///     Checks that per-passage preparation grows linearly with the text count.
/// Why:
///     The test runner discovers and runs this test,
///     and a quadratic preparation fails it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('hash and estimate time grows linearly with the text count', () => {
///   assertTimeGrowsLinearly('a list of passage texts', FIRST_TEXT_COUNT, texts, (values) => prepareAll(values));
/// });
/// ```
#[test]
fn hash_and_estimate_time_grows_linearly_with_the_text_count() {
    // The helper builds inputs through `texts` and times `prepare_all` at four times the text count.
    assert_time_grows_linearly(
        "a list of passage texts to hash and estimate",
        FIRST_TEXT_COUNT,
        |count: usize| return texts(count),
        |values: &mut Vec<String>| prepare_all(values.as_slice()),
    );
}
