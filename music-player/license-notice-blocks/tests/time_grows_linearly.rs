//! What:
//!  Times splitting notice text over a growing notice,
//!  at one size and at four times that size,
//!  and fails when the time grows much faster than the lines.
//! Why:
//!  the notices are about 2 MB and 40,000 lines,
//!  and the splitter runs before the Licenses page opens;
//!  a pass that repeated work for each line would pass every correctness test
//!  and only slow down on the real file.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // time-grows-linearly.unit.test.ts
//! ```

// The measured clock exists on Unix only, so this file is empty elsewhere.
#![cfg(unix)]

/// Import the splitter the timed work calls.
/// What:
///     `split_license_notices` turns one notice text into its bounded blocks.
/// Why:
///     this is the work a person waits for when the Licenses page opens.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { splitLicenseNotices } from 'license-notice-blocks';
/// ```
use license_notice_blocks::split_license_notices;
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
/// Import the hiding of a value from the optimiser.
/// What:
///     `black_box(value)` returns its argument while telling the compiler to assume it is observed,
/// so the timed work is not removed as unused.
/// Why:
///     a split nobody reads could be skipped and look infinitely fast.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No 1:1 equivalent.
/// ```
use std::hint::black_box;

/// What:
///     The first section count the measurement starts from.
/// Why:
///     The shared measurement doubles a size that runs faster than 250 microseconds,
///     and each section makes a heading and a paragraph.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FIRST_SECTIONS = 10;
/// ```
const FIRST_SECTIONS: usize = 10;

/// What:
///     One line of hard-wrapped prose long enough to join its paragraph.
/// Why:
///     the timed work must take the prose-joining branch as well as headings.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const WRAPPED_LINE = 'Invented notice prose long enough to count as a wrapped line of text.';
/// ```
const WRAPPED_LINE: &str = "Invented notice prose long enough to count as a wrapped line of text.";

/// What:
///     `notice_with(count)` builds a notice text with `count` sections,
///     each holding a section title,
///     a subsection title,
///     prose and a list of two libraries.
/// Why:
///     each size must exercise every kind of block the splitter recognizes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function noticeWith(count: number): string {
///   return Array.from({ length: count }, (_, at) => `...section ${at}...`).join('');
/// }
/// ```
fn notice_with(count: usize) -> String {
    // What:
    // `String::with_capacity(count * 400)` allocates room before the loop.
    // Why:
    // the builder should not grow its buffer repeatedly while it makes the input.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const text = '';
    // ```
    let mut text: String = String::with_capacity(count * 400);
    for at in 0..count {
        // What: one section with every block kind, in the notice file's rule widths.
        // Why:  each loop turn adds the lines the timed splitter reads.
        text.push_str(
            "========================================\n\
             Invented section title\n\
             ========================================\n\
             \n\
             ",
        );
        text.push_str(WRAPPED_LINE);
        text.push('\n');
        text.push_str(WRAPPED_LINE);
        text.push_str("\nend of paragraph\n\n");
        text.push_str(
            "Under invented license: 2 artifacts\n----------------------------------------\n\n",
        );
        text.push_str(&format!(
            "invented.example:first-{at}:1.0\ninvented.example:second-{at}:2.0\n\n"
        ));
    }
    return text;
}

/// What:
///     `#[test]` marks a test that times the splitter over one growing notice.
/// Why:
///     a splitter that repeated work per line would grow with the square of the lines.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('splits the notice text in time that grows with the lines', () => { ... });
/// ```
#[test]
fn time_growth_of_the_notice_split_is_linear() {
    assert_time_grows_linearly(
        "a license notice split into sections, subsections, prose and library lines",
        FIRST_SECTIONS,
        notice_with,
        |text: &mut String| {
            // What:
            // `split_license_notices(text)` cuts the text into its blocks.
            // Why:
            // this is the work the timed closure measures.
            let blocks = split_license_notices(text);
            // What:
            // `black_box(blocks)` keeps the built blocks observed so the optimiser cannot remove them.
            // Why:
            // the result is not otherwise used by the test.
            black_box(blocks);
        },
    );
}
