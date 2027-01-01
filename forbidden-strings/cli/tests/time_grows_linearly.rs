//! What:
//!  Scanning many short lines and one very long line is timed at two sizes of input,
//!  and each test fails when the time grows much faster than the input.
//! Why:
//!  The scanner reads every changed file before a commit leaves the computer.
//!  A scan that reads the whole file again for each line would pass every correctness test
//!  and only slow down on the largest file a person commits.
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

/// Import the load option that compiles rules in memory without writing the user's cache.
/// What:
///     `CacheAccess` is this crate's two-way switch for a rules load:
///     `ReadWrite` may publish the compiled artifact,
///     and `ReadOnly` never writes one.
/// Why:
///     A speed test needs a real loaded scanner
///     but must leave no compiled artifact in shared cache state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { CacheAccess } from 'forbidden-strings';
/// ```
use forbidden_strings::CacheAccess;
/// Import the result type a scan returns.
/// What:
///     `CandidateScan` is the record holding the caller's identity,
///     the safe display path,
///     the structured findings
///     and how many bytes were inspected.
/// Why:
///     The repeated scan helper names this type on each result
///     and checks that both made-up rules matched.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { CandidateScan } from 'forbidden-strings';
/// ```
use forbidden_strings::CandidateScan;
/// Import the one loaded ruleset a scan reuses.
/// What:
///     `Scanner` owns compiled rules and scans caller-owned bytes and a logical path without reading a worktree file.
/// Why:
///     Loading happens once outside the timed closure,
///     so only the scan's own time is measured.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Scanner } from 'forbidden-strings';
/// ```
use forbidden_strings::Scanner;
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
/// Import a borrowed filesystem path.
/// What:
///     `Path` is a borrowed view of a filesystem path (its sibling `PathBuf` owns one).
/// Why:
///     `Scanner::scan` takes the candidate's logical name as a borrowed path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: string from node:path
/// ```
use std::path::Path;
/// Import an owned filesystem path.
/// What:
///     `PathBuf` is a filesystem path that owns its text (its sibling `&Path` only borrows one).
/// Why:
///     Each test keeps its disposable rules file under the build folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: string from node:path
/// ```
use std::path::PathBuf;

/// What:
///     One made-up literal rule,
///     long enough to match anywhere without the short-literal word-boundary gate.
/// Why:
///     The literal matcher is one of the two scan paths the timed work must reach,
///     and a made-up rule touches no real secret or repository appendix.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MADE_UP_LITERAL = 'mq7v-TimeGrowthMadeUp-9k2p';
/// ```
const MADE_UP_LITERAL: &str = "mq7v-TimeGrowthMadeUp-9k2p";
/// What:
///     One made-up restricted-regex rule with a literal seed and a bounded repeat.
/// Why:
///     The regex engine is the other scan path,
///     and its seed lets the batch prefilter skip clean lines while still scanning the whole text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MADE_UP_REGEX_RULE = '/qk7v-time-[0-9]{4}-madeup/';
/// ```
const MADE_UP_REGEX_RULE: &str = "/qk7v-time-[0-9]{4}-madeup/";
/// What:
///     The input text that satisfies the made-up regex rule.
/// Why:
///     It proves the timed scan reached the end of the input and ran the regex path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MADE_UP_REGEX_TEXT = 'qk7v-time-1234-madeup';
/// ```
const MADE_UP_REGEX_TEXT: &str = "qk7v-time-1234-madeup";
/// What:
///     The suffix that makes both made-up rules match at the very end of the input.
/// Why:
///     A scan that stopped early would report fewer findings,
///     so the timed scan must cover the whole input.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function appendMadeUpTail(text: string): void
/// ```
fn append_made_up_tail(text: &mut String) {
    // What:     The parameter lends one owning text so this function can append to it;
    //           `&mut` says the change is visible to the caller.
    // Why:      Both input builders end with the same two made-up matches.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // function appendMadeUpTail(text: { value: string }): void
    // ```
    //
    // What:     `.push(c)` appends one character to an owning string,
    //           where `' '` is a character literal (its sibling `" "` is a string slice).
    // Why:      One separating space, then the made-up literal match.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // text.value += ' ' + MADE_UP_LITERAL;
    // ```
    text.push(' ');
    // What:     `.push_str(x)` appends a borrowed text to an owning one.
    // Why:      The made-up literal match follows the space.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // text.value += MADE_UP_LITERAL;
    // ```
    text.push_str(MADE_UP_LITERAL);
    // One more separating space, then the made-up regex match.
    text.push(' ');
    text.push_str(MADE_UP_REGEX_TEXT);
    // What:     `'\n'` is a character literal holding one newline.
    // Why:      The last line ends like the ordinary lines before it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // text.value += '\n';
    // ```
    text.push('\n');
}
/// What:
///     How many findings the two made-up rules produce on every input.
/// Why:
///     Checking the count derives the expectation from the rules the test defined,
///     and an early scan failure turns into a red test instead of a fast wrong pass.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MADE_UP_RULE_COUNT = 2;
/// ```
const MADE_UP_RULE_COUNT: usize = 2;
/// What:
///     The opaque identity the test hands the scan.
/// Why:
///     The scan requires one,
///     and this test does not inspect it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CANDIDATE_IDENTITY = 0;
/// ```
const CANDIDATE_IDENTITY: usize = 0;
/// What:
///     The logical pathname the test scans as.
/// Why:
///     It contains no made-up rule text,
///     so findings come from content alone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CANDIDATE_PATH = 'candidate.txt';
/// ```
const CANDIDATE_PATH: &str = "candidate.txt";
/// What:
///     One short ordinary line without either made-up rule.
/// Why:
///     Many copies make the input grow in line count with a fixed short line length.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ORDINARY_LINE = 'an ordinary line of text with no made-up needle in it\n';
/// ```
const ORDINARY_LINE: &str = "an ordinary line of text with no made-up needle in it\n";
/// What:
///     One ordinary piece without a newline or either made-up rule.
/// Why:
///     Repeating it makes one very long line with no line boundary to hide a square behind.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ORDINARY_PIECE = 'one-long-line-of-ordinary-text-';
/// ```
const ORDINARY_PIECE: &str = "one-long-line-of-ordinary-text-";
/// What:
///     The first line count the many-short-lines test starts from.
/// Why:
///     The shared measurement doubles it until a run takes long enough to time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FIRST_SHORT_LINE_COUNT = 1_000;
/// ```
const FIRST_SHORT_LINE_COUNT: usize = 1_000;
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
///     How many times one timed call scans the same input.
/// Why:
///     The shared measurement grows the smaller input until one timed call takes 250 microseconds.
///     On a fast machine that picks inputs of several megabytes,
///     and on a rented e2-standard-8 on 2026-12-27 the time per byte of the long line
///     was 0.20 nanoseconds below 16 MiB and 0.41 nanoseconds from 32 MiB upward,
///     a cache step that made four times the input look close to twice that.
///     Scanning each input sixteen times makes the picked size sixteen times smaller,
///     so both compared sizes stay in cache;
///     a scan that grew with the square of its input still grows sixteenfold
///     for four times the input.
///     Sixteen is the square of the pair's size factor,
///     so no bare number stands here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SCANS_PER_TIMED_RUN = LARGER_PER_SMALLER * LARGER_PER_SMALLER;
/// ```
const SCANS_PER_TIMED_RUN: usize =
    time_growth::LARGER_PER_SMALLER * time_growth::LARGER_PER_SMALLER;

/// What:
///     Writes the made-up rules file under the folder Cargo gives integration tests for scratch files,
///     then loads a scanner that may read the cache but never writes it.
/// Why:
///     The timed test needs real compiled rules before timing starts,
///     and a read-only load leaves no artifact in the user's cache.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function scannerWithMadeUpRules(name: string): Scanner
/// ```
fn scanner_with_made_up_rules(name: &str) -> Scanner {
    // What:     `PathBuf::from(x)` makes an owning path from `CARGO_TARGET_TMPDIR`,
    //           the build folder Cargo gives integration tests for scratch files.
    //           `.join(y)` appends one path part to it, and the `format!(...)` macro
    //           builds that part as an owning text from a template whose `{...}` slots
    //           are replaced by values.
    // Why:      Every test gets its own disposable folder for its rules file.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const folder = path.join(env.CARGO_TARGET_TMPDIR, `forbidden-strings-time-growth-${process.pid}-${name}`);
    // ```
    let folder: PathBuf = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!(
        "forbidden-strings-time-growth-{}-{name}",
        std::process::id()
    ));
    // What:     `.exists()` asks whether an earlier run left the folder;
    //           `std::fs::remove_dir_all(&folder)` removes it with everything in it,
    //           and `&folder` lends the path for that call.
    // Why:      A stale rules file or cache directory must not change what is loaded.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // rmSync(folder, { recursive: true, force: true });
    // ```
    if folder.exists() {
        std::fs::remove_dir_all(&folder).expect("an earlier run's fixture folder can be removed");
    }
    // `create_dir_all` makes the folder and its missing parents.
    std::fs::create_dir_all(&folder).expect("a fixture folder can be made");
    // The path of this test's rules file inside the fixture folder.
    let rules_path: PathBuf = folder.join("made-up-rules.txt");
    // What:     `format!(...)` builds the legacy rules file text with one made-up rule per line.
    // Why:      The public loader reads a rules file, and its contents are invented here.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const rulesText = `${MADE_UP_LITERAL}\n${MADE_UP_REGEX_RULE}\n`;
    // ```
    let rules_text: String = format!("{}\n{}\n", MADE_UP_LITERAL, MADE_UP_REGEX_RULE);
    // What:     `std::fs::write` writes the made-up rules text to the path;
    //           `&rules_path` and `&rules_text` lend the path and the text.
    // Why:      The loader reads the file from disk like a real invocation does.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // writeFileSync(rulesPath, rulesText);
    // ```
    std::fs::write(&rules_path, &rules_text).expect("the made-up rules file can be written");
    // What:     `Scanner::load_writing_cache(rules_path.as_path(), false, true, CacheAccess::ReadOnly)`
    //           loads the one rules file with the embedded baseline off, marks it explicitly named,
    //           and allows cache reads only; `.as_path()` borrows the owned path as a `&Path`.
    //           `.expect("...")` unwraps the `Result` and stops the test on `Err`.
    // Why:      The scanner must be fully loaded before timing, and a red test must name the load failure.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return Scanner.load(rulesPath, { builtinRules: false, explicit: true, cacheAccess: 'read-only' });
    // ```
    let scanner: Scanner =
        Scanner::load_writing_cache(rules_path.as_path(), false, true, CacheAccess::ReadOnly)
            .expect("the made-up rules load");
    // The loaded scanner reused by every timed run.
    return scanner;
}

/// What:
///     Builds `lines` copies of one ordinary short line
///     and appends the tail where both made-up rules match.
///     `String` is an owning,
///     growable text (its sibling `&str` only borrows one).
/// Why:
///     This is the many-short-lines shape:
///     work done once per line over the whole input grows with the square of the line count.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function manyShortLines(lines: number): string
/// ```
fn many_short_lines(lines: usize) -> String {
    // What:     `String::new()` makes an empty owning text.
    // Why:      The ordinary lines are pushed into it one by one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let text = '';
    // ```
    let mut text: String = String::new();
    for _line in 0..lines {
        // What:     `.push_str(x)` appends a borrowed text to an owning one.
        // Why:      One more ordinary line without a made-up match.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // text += ORDINARY_LINE;
        // ```
        text.push_str(ORDINARY_LINE);
    }
    // Both matches go at the end of the last line.
    append_made_up_tail(&mut text);
    // The whole input.
    return text;
}

/// What:
///     Builds one line of `pieces` repeated ordinary pieces
///     and appends the tail where both made-up rules match.
/// Why:
///     This is the one-long-line shape:
///     work done once per byte over the whole line grows with the square of its length.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function oneLongLine(pieces: number): string
/// ```
fn one_long_line(pieces: usize) -> String {
    // What:     `str::repeat(n)` writes the text `n` times into a new owning `String`.
    // Why:      The repeated pieces form a single line with no newline characters.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let text = ORDINARY_PIECE.repeat(pieces);
    // ```
    let mut text: String = ORDINARY_PIECE.repeat(pieces);
    // Both matches end the single line.
    append_made_up_tail(&mut text);
    // The whole input.
    return text;
}

/// What:
///     Scans `text` once for each of `SCANS_PER_TIMED_RUN` turns,
///     checks that both made-up rules matched every turn,
///     and hides each report from the optimiser.
/// Why:
///     One timed call does this many scans so the shared measurement picks an input small enough
///     for both compared sizes to stay in cache,
///     while a scan that grows too fast still shows its growth.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function scanMadeUpRulesRepeatedly(scanner: Scanner, text: string): void {
///   for (let scan = 0; scan < SCANS_PER_TIMED_RUN; scan += 1) {
///     const report = scanner.scan(CANDIDATE_IDENTITY, CANDIDATE_PATH, text);
///     expect(report.findings.length).toBe(MADE_UP_RULE_COUNT);
///     blackBox(report);
///   }
/// }
/// ```
fn scan_made_up_rules_repeatedly(
    scanner: &Scanner,
    text: &str,
) {
    for _scan in 0..SCANS_PER_TIMED_RUN {
        let report: CandidateScan = scanner.scan(
            CANDIDATE_IDENTITY,
            Path::new(CANDIDATE_PATH),
            text.as_bytes(),
        );
        assert_eq!(report.findings.len(), MADE_UP_RULE_COUNT);
        black_box(report);
    }
}

/// What:
///     `#[test]` marks a test.
///     `time_growth::assert_time_grows_linearly` reaches the function inside the included module;
///     `|text: &mut String| { ... }` is the work timed,
///     on the input built by `many_short_lines`.
/// Why:
///     Many short lines can hide work done once per line over the whole text,
///     and this fails when that work grows much faster than the line count.
///     On a rented 8-vCPU e2-standard-8 on 2026-12-27,
///     three runs on one processor and three on all eight
///     measured growth of 3.90 to 3.94 times for four times the lines,
///     below the shared limit of eight.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('scans many short lines in time that grows with their number', () => { ... });
/// ```
#[test]
fn scanning_many_short_lines_is_linear() {
    // What:     The scanner is loaded once before timing, from made-up rules only.
    // Why:      Rule compilation is not what this test times.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const scanner = scannerWithMadeUpRules('many-short-lines');
    // ```
    let scanner: Scanner = scanner_with_made_up_rules("many-short-lines");
    time_growth::assert_time_grows_linearly(
        "many short lines, scanned against made-up literal and regex rules",
        FIRST_SHORT_LINE_COUNT,
        many_short_lines,
        |text: &mut String| {
            // What:     The helper scans the borrowed text with the loaded rules
            //           and checks both made-up findings on every scan.
            // Why:      Repeating the user-visible candidate scan keeps the picked input inside cache.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // scanMadeUpRulesRepeatedly(scanner, text);
            // ```
            scan_made_up_rules_repeatedly(&scanner, text.as_str());
        },
    );
}

/// What:
///     `#[test]` marks a test.
///     `time_growth::assert_time_grows_linearly` reaches the function inside the included module;
///     `|text: &mut String| { ... }` is the work timed,
///     on the input built by `one_long_line`.
/// Why:
///     One very long line can hide work done once per byte over the whole line,
///     and this fails when that work grows much faster than the line length.
///     On a rented 8-vCPU e2-standard-8 on 2026-12-27,
///     three runs on one processor and three on all eight
///     measured growth of 4.23 to 4.59 times for four times the length,
///     below the shared limit of eight.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('scans one very long line in time that grows with its length', () => { ... });
/// ```
#[test]
fn scanning_one_very_long_line_is_linear() {
    // The scanner loaded once from made-up rules only.
    let scanner: Scanner = scanner_with_made_up_rules("one-long-line");
    time_growth::assert_time_grows_linearly(
        "one very long line, scanned against made-up literal and regex rules",
        FIRST_LONG_LINE_PIECES,
        one_long_line,
        |text: &mut String| {
            // The same public candidate scan, now over a single line.
            scan_made_up_rules_repeatedly(&scanner, text.as_str());
        },
    );
}
