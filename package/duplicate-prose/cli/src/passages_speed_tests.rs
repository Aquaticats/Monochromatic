//! What:
//!     Times passage extraction over a document of paragraphs at two input sizes in turns
//!     and fails when the time grows much faster than the number of paragraphs.
//! Why:
//!     The scan is meant to read one file at a time and stay linear in its length;
//!     a parser walk that rescanned line starts for each passage would pass correctness tests
//!     and only slow down on a long Markdown file.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // passages-speed.unit.test.ts
//! ```

/// Import the passage extractor from the crate root.
/// What:
///     `passages_of_markdown` turns one Markdown source string into its passages.
/// Why:
///     The speed test times the same extraction the command runs for each file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { passagesOfMarkdown } from './passages.ts';
/// ```
use crate::passages_of_markdown;
/// Import the shared growth measurement.
/// What:
///     `assert_time_grows_linearly` times a function at two input sizes in turns on the thread's
///     processor clock and fails when the larger input took more than eight times the smaller
///     for four times the input.
/// Why:
///     It is the repository's helper for a function over large input;
///     `package/time-growth-with-input-size/core-rust/README.md` records its measured spread.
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
///     A passage list nobody reads could be skipped and look infinitely fast.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No 1:1 equivalent.
/// ```
use std::hint::black_box;

/// What:
///     How many paragraphs one series starts with.
/// Why:
///     The helper doubles the first size until one run takes 250 microseconds;
///     this count starts close enough that a few doublings suffice in a release build
///     and the larger input stays small enough to keep the suite quick.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FIRST_PARAGRAPH_COUNT = 300;
/// ```
const FIRST_PARAGRAPH_COUNT: usize = 300;

/// What:
///     The fixed word count in each generated paragraph.
/// Why:
///     Every generated paragraph exceeds the named minimum,
///     so every paragraph produces a passage and the test times extraction rather than skipping.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const WORDS_PER_PARAGRAPH = MINIMUM_PASSAGE_WORDS + 8;
/// ```
const WORDS_PER_PARAGRAPH: usize = crate::MINIMUM_PASSAGE_WORDS + 8;

/// What:
///     Builds one Markdown document of the requested paragraph count.
/// Why:
///     Rebuilding the document inside the timed input builder keeps the test from timing memory growth of a shared string.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function documentOf(paragraphs: number): string {
///   const text = 'word '.repeat(WORDS_PER_PARAGRAPH);
///   return (text + '\n\n').repeat(paragraphs);
/// }
/// ```
fn document_of(paragraphs: usize) -> String {
    // `format!` puts the fixed word count in one paragraph text.
    let paragraph: String = (0..WORDS_PER_PARAGRAPH)
        .map(|index| return format!("word{index}"))
        .collect::<Vec<String>>()
        .join(" ");
    // `repeat` repeats the paragraph and its blank separator to reach the requested count.
    return format!("{paragraph}\n\n").repeat(paragraphs);
}

/// What:
///     Reads every passage of the generated document and hides the result from the optimizer.
/// Why:
///     The whole extraction path is timed,
///     including the final allocation of the returned list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readAll(text: &mut str) {
///   black_box(passagesOfMarkdown(text));
/// }
/// ```
fn read_all(text: &mut str) {
    // `black_box` forces the extracted passages to be computed before the call returns.
    black_box(passages_of_markdown(text));
}

/// What:
///     Checks that passage extraction grows linearly with the document's paragraph count.
/// Why:
///     The test runner discovers and runs this test,
///     and a quadratic extraction fails it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('extracting passages grows linearly with the document size', () => {
///   assertTimeGrowsLinearly('a Markdown document of paragraphs', FIRST_PARAGRAPH_COUNT, documentOf, readAll);
/// });
/// ```
#[test]
fn extracting_passages_grows_linearly_with_the_document_size() {
    // The helper builds inputs through `document_of` and times `read_all` at four times the input size.
    assert_time_grows_linearly(
        "a Markdown document of many paragraphs",
        FIRST_PARAGRAPH_COUNT,
        |paragraphs: usize| return document_of(paragraphs),
        |text: &mut String| read_all(text.as_mut_str()),
    );
}
