//! What:
//!     Times place extraction over a document of sections at two input sizes in turns
//!     and fails when the time grows much faster than the number of sections.
//! Why:
//!     Place extraction walks the parser,
//!     headings and paragraphs for each file;
//!     a quadratic regroup or string copy would pass correctness tests and only slow down on a long document.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // places-speed.unit.test.ts
//! ```

/// Import the place extractor from the crate's places module.
/// What:
///     `places_of_markdown` turns one Markdown source string into its places.
/// Why:
///     The speed test times the same extraction step 1 of the method for places uses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { placesOfMarkdown } from './places.ts';
/// ```
use crate::places::places_of_markdown;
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
///     A place list nobody reads could be skipped and look infinitely fast.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No 1:1 equivalent.
/// ```
use std::hint::black_box;

/// What:
///     How many sections one series starts with.
/// Why:
///     The helper doubles the first size until one run takes 250 microseconds;
///     this count starts close enough that a few doublings suffice in a release build
///     and the larger input stays small enough to keep the suite quick.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FIRST_SECTION_COUNT = 300;
/// ```
const FIRST_SECTION_COUNT: usize = 300;

/// What:
///     The fixed word count in each generated paragraph.
/// Why:
///     Every generated paragraph exceeds the paragraph minimum and every place passes the 40-word floor,
///     so the test times extraction rather than skipping.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const WORDS_PER_PARAGRAPH = MINIMUM_PASSAGE_WORDS + 8;
/// ```
const WORDS_PER_PARAGRAPH: usize = crate::MINIMUM_PASSAGE_WORDS + 8;

/// What:
///     Builds one Markdown document of the requested section count.
/// Why:
///     Rebuilding the document inside the timed input builder keeps the test from timing memory growth of a shared string.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function documentOf(sections: number): string {
///   const paragraph = 'word '.repeat(WORDS_PER_PARAGRAPH);
///   return (`# Section\n\n` + paragraph + `\n\n`).repeat(sections);
/// }
/// ```
fn document_of(sections: usize) -> String {
    // `format!` puts the fixed word count in one paragraph text.
    let paragraph: String = (0..WORDS_PER_PARAGRAPH)
        .map(|index| return format!("word{index}"))
        .collect::<Vec<String>>()
        .join(" ");
    // `repeat` repeats the heading and paragraph pair to reach the requested section count.
    return format!("# Section\n\n{paragraph}\n\n").repeat(sections);
}

/// What:
///     Reads every place of the generated document and hides the result from the optimizer.
/// Why:
///     The whole extraction path is timed,
///     including the final allocation of the returned list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readAll(text: &mut str) {
///   blackBox(placesOfMarkdown(text));
/// }
/// ```
fn read_all(text: &mut str) {
    // `black_box` forces the extracted places to be computed before the call returns.
    black_box(places_of_markdown(text));
}

/// What:
///     Checks that place extraction grows linearly with the document's section count.
/// Why:
///     The test runner discovers and runs this test,
///     and a quadratic extraction fails it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('extracting places grows linearly with the document size', () => {
///   assertTimeGrowsLinearly('a Markdown document of sections', FIRST_SECTION_COUNT, documentOf, readAll);
/// });
/// ```
#[test]
fn extracting_places_grows_linearly_with_the_document_size() {
    // The helper builds inputs through `document_of` and times `read_all` at four times the input size.
    assert_time_grows_linearly(
        "a Markdown document of many sections",
        FIRST_SECTION_COUNT,
        |sections: usize| return document_of(sections),
        |text: &mut String| read_all(text.as_mut_str()),
    );
}
