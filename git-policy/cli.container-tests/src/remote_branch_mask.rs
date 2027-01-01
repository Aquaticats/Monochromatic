//! What:
//!  Masking and judging one rented step's captured output:
//!  machine and address placeholders,
//!  nextest failed names and summaries,
//!  and the scratch script's red-step rule.
//! Why:
//!  The kept log and the printed step line must carry the same masked text
//!  and the same failure names as the TypeScript task.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! import { maskMachineText, failedTestNamesOf, newFailedTestNamesOf, summaryLinesOf, stepIsBad } from './native-rented-branch-mask.ts';
//! ```

/// Import the supported known-pattern matcher.
use crate::remote_branch_pattern::KnownPattern;
/// Import UTF-16 ordering for JavaScript string behavior.
use monochromatic_javascript_text::javascript_order as compare_utf16;

/// Import the shared ASCII word-character test.
use crate::remote_branch_mask_text::is_word_character;
/// Re-export the machine text masking helper from its sibling module.
pub use crate::remote_branch_mask_text::mask_machine_text;
/// Answers the failed test name one nextest status line carries,
/// or nothing when the line is not a status line.
///
/// What:
///  only a line beginning with whitespace counts,
///  whose status word is `FAIL`,
///  `TIMEOUT` or a `SIG` word before a bracketed duration;
///  the name follows the duration and the optional progress parenthesis.
/// Why:
///  the masked step log names each newly failing test the way the TypeScript task printed it.
fn nextest_failure_name(line: &str) -> Option<String> {
    // What: `trimmed` is the line without leading whitespace.
    // Why:  the pattern starts with at least one whitespace character.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const match = /^\s+(FAIL|TIMEOUT|SIG\w+) ...$/.exec(line);
    // ```
    if line.is_empty() || !line.starts_with(char::is_whitespace) {
        return None;
    }
    let trimmed: &str = line.trim_start();
    // What: `status` is the failure word before the bracketed duration.
    // Why:  FAIL, TIMEOUT and SIG words mark failed tests.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const status = trimmed.split(' ')[0];
    // ```
    let bracket_at: usize = trimmed.find(" [")?;
    let status: &str = &trimmed[..bracket_at];
    let status_matches: bool = status == "FAIL"
        || status == "TIMEOUT"
        || (status.starts_with("SIG")
            && status.len() > 3
            && status[3..]
                .chars()
                .all(|character| return is_word_character(character)));
    if !status_matches {
        return None;
    }
    // What: `after_bracket` starts after the bracketed duration.
    // Why:  the name follows the progress and package tokens.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const after = trimmed.slice(trimmed.indexOf(']') + 1);
    // ```
    let close: usize = trimmed[bracket_at..].find(']')? + bracket_at;
    let mut after: &str = &trimmed[close + 1..];
    if !after.starts_with(' ') {
        return None;
    }
    after = &after[1..];
    if after.starts_with('(') {
        // What: `progress_end` is the end of the optional progress parenthesis.
        // Why:  nextest prints `(1/2) ` before package names on some lines.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // after = after.replace(/^\([^)]*\) /, '');
        // ```
        let progress_end: usize = after.find(')')?;
        after = &after[progress_end + 1..];
        if !after.starts_with(' ') {
            return None;
        }
        after = &after[1..];
    }
    if after.contains('\r') {
        return None;
    }
    let tokens: Vec<&str> = after.split(' ').collect();
    if tokens.len() != 2 && tokens.len() != 3 {
        return None;
    }
    for token in &tokens {
        if token.is_empty() {
            return None;
        }
    }
    // What: `last` is the trailing test name token.
    // Why:  the pattern's named group takes the line's last word.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return tokens.at(-1);
    // ```
    return Some((*tokens.last()?).to_owned());
}

/// Distinct failed test names in the masked output,
/// sorted as JavaScript sorts.
pub fn failed_test_names_of(text: &str) -> Vec<String> {
    // What: `names` holds each failed name once in appearance order.
    // Why:  duplicates are removed before sorting.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const names = new Set<string>();
    // ```
    let mut names: Vec<String> = Vec::new();
    for line in text.split('\n') {
        if let Some(name) = nextest_failure_name(line)
            && !names.contains(&name)
        {
            names.push(name);
        }
    }
    // What: `sort_by` orders by UTF-16 code units like JavaScript `toSorted`.
    // Why:  fixtures compare the sorted name list.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return [...names].toSorted();
    // ```
    names.sort_by(|left, right| return compare_utf16(left, right));
    return names;
}

/// Failed names no known pattern matches,
/// in given order.
pub fn new_failed_test_names_of(
    failed: &[String],
    known: &[KnownPattern],
) -> Vec<String> {
    // What: `result` collects unmatched failed names.
    // Why:  known failures do not make a step red.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // failed.filter((name) => !known.some((pattern) => pattern.test(name)));
    // ```
    let mut result: Vec<String> = Vec::new();
    for name in failed {
        let mut matched: bool = false;
        for pattern in known {
            if pattern.test(name.as_str()) {
                matched = true;
                break;
            }
        }
        if !matched {
            result.push(name.clone());
        }
    }
    return result;
}

/// Every summary sentence the output carries from `Summary` to its line end.
pub fn summary_lines_of(text: &str) -> Vec<String> {
    // What: `lines` collects each matched summary text.
    // Why:  nextest prints one summary per run.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // [...text.matchAll(/Summary[^\r\n]*/gu)].map((match) => match[0]);
    // ```
    let mut lines: Vec<String> = Vec::new();
    // What: `offset` is the search position for the next `Summary` word.
    // Why:  global regex matching advances past each match.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let offset = 0;
    // ```
    let mut offset: usize = 0;
    while let Some(relative) = text[offset..].find("Summary") {
        let start: usize = offset + relative;
        // What: `end` stops at the first carriage return or newline.
        // Why:  the regex character class excludes line endings.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let end = start; while (end < text.length && !/[\r\n]/.test(text[end])) end++;
        // ```
        let mut end: usize = start + "Summary".len();
        for character in text[end..].chars() {
            if character == '\r' || character == '\n' {
                break;
            }
            end += character.len_utf8();
        }
        lines.push(text[start..end].to_owned());
        offset = end;
    }
    return lines;
}

/// Whether text holds nextest's count of tests a run started.
fn tests_run_count(text: &str) -> bool {
    // What: `bytes` lets the scan find an ASCII digit run and fixed words.
    // Why:  the count pattern is `[1-9]\d* tests? run`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // /[1-9]\d* tests? run/u.test(text);
    // ```
    let bytes: &[u8] = text.as_bytes();
    for start in 0..bytes.len() {
        if !(b'1'..=b'9').contains(&bytes[start]) {
            continue;
        }
        // What: `end` extends the digit run.
        // Why:  the whole count must be digits starting with a non-zero digit.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let end = start; while (/\d/.test(text[end] ?? '')) end++;
        // ```
        let mut end: usize = start + 1;
        while end < bytes.len() && bytes[end].is_ascii_digit() {
            end += 1;
        }
        // What: `rest` is the text after the digits.
        // Why:  one of the two fixed suffixes must follow.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const rest = text.slice(end);
        // ```
        let rest: &str = &text[end..];
        if rest.starts_with(" test run") || rest.starts_with(" tests run") {
            return true;
        }
    }
    return false;
}

/// Whether one step is red by the scratch script's rule.
pub fn step_is_bad(
    what: &str,
    status: i32,
    failed: &[String],
    new_failed: &[String],
    text: &str,
) -> bool {
    // What: `failed_badly` is a failed exit with a new failure or no failure line.
    // Why:  known failures alone do not make a nonzero step red.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const failedBadly = status !== 0 && (newFailed.length > 0 || failed.length === 0);
    // ```
    let failed_badly: bool = status != 0 && (!new_failed.is_empty() || failed.is_empty());
    // What: `ran_no_test` is a test action whose output names no test run count.
    // Why:  a test step that ran zero tests is red even at exit zero.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const ranNoTest = what.startsWith('test') && !TESTS_RUN_COUNT.test(text);
    // ```
    let ran_no_test: bool = what.starts_with("test") && !tests_run_count(text);
    return failed_badly || ran_no_test;
}
