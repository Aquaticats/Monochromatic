//! What:
//!     Times the line classifiers over one long line of near misses with a live
//!     label at its end.
//! Why:
//!     Every classifier reads a line once,
//!     so four times the line takes about four
//!     times as long;
//!     a reader that starts over at each token would grow with the
//!     square of its length.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // time-grows-with-input-size.unit.test.ts
//! ```

// The measured clock exists on Unix only.
#![cfg(unix)]

/// Gives this test binary an empty home before main.
use monochromatic_empty_home as _;

/// Import the line classifier under test.
use monochromatic_machine_traces_in_text::refusing_classes_in_line;
/// Import the measurement helper that fails a test when time grows too fast.
use monochromatic_time_growth_with_input_size::assert_time_grows_linearly;
/// Import the hiding of a value from the optimiser.
use std::hint::black_box;

/// The first number of repeated near-miss pieces.
const FIRST_PIECES: usize = 10_000;

/// What:
///     Builds one long line of ordinary prose pieces followed by a live label.
/// Why:
///     The label at the end makes a scan that stops early report no class.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function oneLongLine(pieces: number): string
/// ```
fn one_long_line(pieces: usize) -> String {
    // The line being built.
    let mut line = String::new();
    for _ in 0..pieces {
        line.push_str("the machine stood in BHS5 and its prose held nothing to report ");
    }
    line.push_str("zz-live-one");
    return line;
}

/// What:
///     Test that times one pass over a long line.
/// Why:
///     The scan reads each line for every refusing class and must stay linear.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('grows with the length of one line', () => { ... });
/// ```
#[test]
fn time_over_one_long_line_grows_with_its_length() {
    // The one label the listing holds, so the scan finds it at the line's end.
    let live_names = vec![String::from("zz-live-one")];
    assert_time_grows_linearly(
        "one long line of near misses with a live label at its end",
        FIRST_PIECES,
        one_long_line,
        |line: &mut String| {
            // The classes the line holds, which must include the label at the end.
            let classes = refusing_classes_in_line(line, live_names.as_slice(), "doc/evidence.md");
            assert_eq!(classes.len(), 1);
            black_box(classes);
        },
    );
}
