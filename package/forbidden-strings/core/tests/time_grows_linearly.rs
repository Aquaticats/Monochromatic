//! What:
//!  Times the restricted regular-expression engine over many short lines and over one long line
//!  that nearly matches a made-up rule,
//!  at two input sizes,
//!  and fails a test when the time grows much faster than the input.
//! Why:
//!  The engine scans every changed file before a commit leaves the computer,
//!  and a scan that reads the whole line or buffer again for each candidate would pass correctness tests
//!  and only slow down on the largest input a person commits.
//!  The patterns are invented here so no real secret or repository appendix is read or copied.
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
///     the measurement package's `README.md` says why.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as timeGrowth from '../../../time-growth-with-input-size/core-rust/src/index.ts';
/// ```
#[path = "../../../time-growth-with-input-size/core-rust/src/lib.rs"]
mod time_growth;

/// Import the compiled rule set that the engine scans a line or buffer with.
/// What:
///     `RegexSet` owns one compiled engine per pattern and the set-level literal gate over them.
/// Why:
///     It is the public engine entry the scanner calls,
///     so timing it measures this crate's own matching work.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { RegexSet } from 'forbidden-regex';
/// ```
use forbidden_regex::RegexSet;
/// Import the hiding of a value from the optimiser.
/// What:
///     `black_box(x)` returns `x` while telling the compiler to assume it is used.
/// Why:
///     The timed scan result must not be skipped because nobody reads it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No 1:1 equivalent.
/// ```
use std::hint::black_box;

/// What:
///     One made-up rule whose seed repeats on the long line while its bounded suffix never matches.
/// Why:
///     Each repeated seed makes the gate check the rule,
///     so a second pass over the line for every candidate shows a square growth.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const NEAR_MISS_PATTERN = 'zzq7-near-made-up-[a-z0-9]{8}';
/// ```
const NEAR_MISS_PATTERN: &str = "zzq7-near-made-up-[a-z0-9]{8}";
/// What:
///     The first made-up text that the near-miss pattern fails to match.
/// Why:
///     Repeating it gives the long line many seed hits that each fail at the eighth suffix byte.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const NEAR_MISS_PIECE = 'zzq7-near-made-up-abcdefgX';
/// ```
const NEAR_MISS_PIECE: &str = "zzq7-near-made-up-abcdefgX";
/// What:
///     One made-up literal rule that matches only at the very end of the input.
/// Why:
///     Its hit proves the engine scanned the whole long line and the whole buffer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const TAIL_PATTERN = 'zzq7-tail-made-up';
/// ```
const TAIL_PATTERN: &str = "zzq7-tail-made-up";
/// What:
///     The text that matches the tail rule.
/// Why:
///     It is appended at the end of every sized input so a scan that stopped early reports nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const TAIL_TEXT = 'zzq7-tail-made-up';
/// ```
const TAIL_TEXT: &str = "zzq7-tail-made-up";
/// What:
///     The rule id of the tail pattern in the patterns array.
/// Why:
///     Asserting the hit names this rule derives the expectation from the pattern order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const TAIL_RULE = 1;
/// ```
const TAIL_RULE: usize = 1;
/// What:
///     One ordinary short line with no made-up needle in it.
/// Why:
///     Repeating it makes the input grow in line count with a fixed short line length.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ORDINARY_SHORT_LINE = 'an ordinary short line without a made-up needle\n';
/// ```
const ORDINARY_SHORT_LINE: &str = "an ordinary short line without a made-up needle\n";
/// What:
///     The first piece count the one-long-line test starts from.
/// Why:
///     The shared measurement doubles it until a run takes long enough to time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FIRST_LONG_LINE_PIECES = 4_000;
/// ```
const FIRST_LONG_LINE_PIECES: usize = 4_000;
/// What:
///     The first line count the many-short-lines test starts from.
/// Why:
///     The shared measurement doubles it until a run takes long enough to time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FIRST_SHORT_LINES = 1_000;
/// ```
const FIRST_SHORT_LINES: usize = 1_000;

/// What:
///     A buffer of many short lines plus the start offset of each line.
/// Why:
///     The engine's file scan takes the whole buffer and its line starts together.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ShortLines = { buffer: Uint8Array; starts: number[] };
/// ```
struct ShortLines {
    /// The whole buffer with its newline separators.
    buffer: Vec<u8>,
    /// The byte offset where each line starts,
    /// ascending from zero.
    starts: Vec<usize>,
}

/// What:
///     Compile the two made-up rules once before timing.
/// Why:
///     Rule compilation is not part of a scan,
///     and building it outside the timed closure measures only matching.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function engineWithMadeUpRules(): RegexSet
/// ```
fn engine_with_made_up_rules() -> RegexSet {
    // `RegexSet::new` takes the pattern texts by reference and builds the compiled engines once.
    let set: RegexSet = RegexSet::new(&[NEAR_MISS_PATTERN, TAIL_PATTERN])
        .expect("the two made-up patterns compile");
    // The compiled set is reused for every sized input.
    return set;
}

/// What:
///     Build one long line of `pieces` near-miss pieces followed by the tail match.
/// Why:
///     This is the one-long-line shape:
///     work done once per candidate over the whole line grows with the square of its length.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function oneLongLine(pieces: number): Uint8Array
/// ```
fn one_long_line(pieces: usize) -> Vec<u8> {
    // `str::repeat` builds one owned text of the repeated near-miss piece.
    let mut text: String = NEAR_MISS_PIECE.repeat(pieces);
    // A separating space keeps the last near-miss piece apart from the tail rule's text.
    text.push(' ');
    // The tail match proves the scan reached the end of the whole line.
    text.push_str(TAIL_TEXT);
    // `.into_bytes()` consumes the owned text into the byte buffer the engine matches.
    return text.into_bytes();
}

/// What:
///     Build `lines` ordinary short lines followed by one line holding the tail match,
///     and record every line's start offset.
/// Why:
///     This is the many-short-lines shape:
///     work done once per line over the whole buffer grows with the square of the line count.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function manyShortLines(lines: number): ShortLines
/// ```
fn many_short_lines(lines: usize) -> ShortLines {
    // `Vec::new()` makes an empty owned byte buffer.
    let mut buffer: Vec<u8> = Vec::new();
    // A parallel list holds the byte offset where each line starts.
    let mut starts: Vec<usize> = Vec::new();
    for _line in 0..lines {
        // The next line starts where the buffer currently ends.
        starts.push(buffer.len());
        // `extend_from_slice` copies one borrowed line's bytes onto the owned buffer.
        buffer.extend_from_slice(ORDINARY_SHORT_LINE.as_bytes());
    }
    // The tail line starts at the current buffer end, and the list records it too.
    starts.push(buffer.len());
    buffer.extend_from_slice(TAIL_TEXT.as_bytes());
    // A final newline ends the tail line as every earlier line ended.
    buffer.push(b'\n');
    // The owned buffer and its start offsets travel together.
    return ShortLines {
        buffer,
        starts,
    };
}

/// What:
///     `#[test]` marks a test that times the engine over many short lines with one tail match.
/// Why:
///     A scan that reads the whole buffer again for every line grows with the square of the line count.
///     On 2026-12-25,
///     five runs on a rented 4-vCPU n2-standard-4 machine (Intel Xeon CPU @ 2.80 GHz)
///     measured growth of 2.94 to 4.34 times for four times the lines;
///     one and a half times the highest is 6.51,
///     and the helper's shared limit is eight.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('scans many short lines in time that grows with their number', () => { ... });
/// ```
#[test]
fn time_growth_over_many_short_lines_is_linear() {
    // The compiled set is built once before timing starts.
    let set: RegexSet = engine_with_made_up_rules();
    time_growth::assert_time_grows_linearly(
        "many short lines, scanned against made-up regex rules",
        FIRST_SHORT_LINES,
        many_short_lines,
        |input: &mut ShortLines| {
            // `line_matches` scans the whole buffer and returns every (line, rule) hit.
            let hits = set.line_matches(&input.buffer, &input.starts);
            // Only the tail line matches, and it is the last line of the input.
            assert_eq!(hits.len(), 1);
            assert_eq!(hits[0].0, input.starts.len() - 1);
            assert_eq!(hits[0].1, TAIL_RULE);
            // Keep the result alive so the optimiser cannot skip the scan.
            black_box(hits);
        },
    );
}

/// What:
///     `#[test]` marks a test that times the engine over one very long line that nearly matches.
/// Why:
///     A scan that starts over on the whole line at every candidate seed grows with the square of its length.
///     On 2026-12-25,
///     five runs on a rented 4-vCPU n2-standard-4 machine (Intel Xeon CPU @ 2.80 GHz)
///     measured growth of 3.95 to 4.04 times for four times the length;
///     one and a half times the highest is 6.06,
///     and the helper's shared limit is eight.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('scans one very long line in time that grows with its length', () => { ... });
/// ```
#[test]
fn time_growth_over_one_long_line_is_linear() {
    // The compiled set is built once before timing starts.
    let set: RegexSet = engine_with_made_up_rules();
    time_growth::assert_time_grows_linearly(
        "one very long line that nearly matches a made-up pattern, scanned by a made-up rule set",
        FIRST_LONG_LINE_PIECES,
        one_long_line,
        |line: &mut Vec<u8>| {
            // `is_match` answers whether any rule matches the whole line,
            // and the tail rule makes a true answer mean the engine reached the line's end.
            let matched: bool = set.is_match(line.as_slice());
            assert!(matched);
            // Keep the answer alive so the optimiser cannot skip the scan.
            black_box(matched);
        },
    );
}
