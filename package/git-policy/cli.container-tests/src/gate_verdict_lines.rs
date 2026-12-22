//! Gate log lines reduced to the verdict lines a person reads.
//!
//! Nextest's summary,
//! failed or stopped test tags,
//! error lines and the gate's own exit-status line are the lines that answer what happened in a gate.

/// Import `HashSet` to keep each interesting line once in linear time.
///
/// What:
///     `HashSet` is Rust's hash-backed set;
///     a `BTreeSet` sibling would order strings differently and cost logarithmic lookups.
/// Why:
///     nextest repeats a test's status line,
///     and a log can be megabytes,
///     so deduplication must stay one pass with constant-time membership.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// new Set<string>()
/// ```
use std::collections::HashSet;

/// Import the shared exit-status marker constant.
///
/// What:
///     `GATE_EXIT_STATUS_MARKER` is the text a gate unit writes before its status.
/// Why:
///     a line carrying it always belongs in the verdict.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { gateExitStatusMarker } from './native-gate-unit.ts';
/// ```
use crate::gate_verdict_constants::GATE_EXIT_STATUS_MARKER;
/// Import the verdict line bound constant.
///
/// What:
///     `VERDICT_LINE_LIMIT` is how many interesting lines a verdict prints.
/// Why:
///     the last lines of a log are where failures and the summary stand.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const verdictLineLimit = 40;
/// ```
use crate::gate_verdict_constants::VERDICT_LINE_LIMIT;

/// Text nextest prints in front of its summary of the whole run.
///
/// What:
///     `SUMMARY_MARKER` is a borrowed static substring.
/// Why:
///     the summary line belongs to every verdict.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const summaryMarker = 'Summary [';
/// ```
const SUMMARY_MARKER: &str = "Summary [";

/// The text an error line begins with.
///
/// What:
///     `ERROR_STARTS` is a borrowed static prefix.
/// Why:
///     a line beginning with `error` names what stopped or failed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const errorStarts = 'error';
/// ```
const ERROR_STARTS: &str = "error";

/// The tags nextest prints before a failed or stopped test's name.
///
/// What:
///     `FAILURE_STARTS` is an array of borrowed static tags.
/// Why:
///     each tag starts a status line whose word must not continue as `FAILURE`
///     or `SIGKILLED`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const failureStarts = ['FAIL', 'SIGABRT', 'SIGKILL', 'TIMEOUT'];
/// ```
const FAILURE_STARTS: [&str; 4] = ["FAIL", "SIGABRT", "SIGKILL", "TIMEOUT"];

/// Tells whether one character continues a word after a failure tag.
///
/// What:
///     accepts ASCII letters,
///     ASCII digits and underscore;
///     `None` means the line ended after the tag.
///     Its sibling a Unicode letter check would treat
///     accented letters as word characters where the TypeScript checks ASCII.
/// Why:
///     `FAIL [` starts a status line while `FAILURE` does not.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function continuesWord(c) {
///   return (c >= 'a' && c <= 'z') || (c >= 'A' && c <= 'Z') || (c >= '0' && c <= '9') || c === '_';
/// }
/// ```
fn continues_word(character: Option<char>) -> bool {
    match character {
        Some(value) => {
            return value.is_ascii_alphanumeric() || value == '_';
        }
        None => {
            return false;
        }
    }
}

/// Tells whether one character is whitespace as JavaScript's `trimStart` reads it.
///
/// What:
///     `char::is_whitespace` covers Unicode White_Space,
///     and the byte-order mark `\u{feff}` is added because JavaScript strips it too.
/// Why:
///     nextest indents status lines with spaces,
///     and the TypeScript reads the same whitespace set.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// line.trimStart()
/// ```
fn is_js_whitespace(character: char) -> bool {
    return character.is_whitespace() || character == '\u{feff}';
}

/// Strip leading whitespace as JavaScript's `trimStart` does.
///
/// What:
///     removes every leading character `is_js_whitespace` accepts and lends the remaining slice;
///     a `String` sibling would allocate on every line.
/// Why:
///     failure tags are compared after the progress indent is removed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// line.trimStart()
/// ```
fn trim_start_js(text: &str) -> &str {
    return text.trim_start_matches(is_js_whitespace);
}

/// Tells whether one line of a gate log answers what happened.
///
/// What:
///     returns true for a summary line,
///     a gate exit-status line,
///     an error line,
///     or a failed or stopped test tag at the start of the trimmed line.
/// Why:
///     a verdict prints these lines instead of the whole log.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// isInterestingLine({ line });
/// ```
pub fn is_interesting_line(line: &str) -> bool {
    if line.contains(SUMMARY_MARKER)
        || line.contains(GATE_EXIT_STATUS_MARKER)
        || line.starts_with(ERROR_STARTS)
    {
        return true;
    }
    let trimmed: &str = trim_start_js(line);
    for tag in FAILURE_STARTS {
        if let Some(rest) = trimmed.strip_prefix(tag) {
            let next_character: Option<char> = rest.chars().next();
            if !continues_word(next_character) {
                return true;
            }
        }
    }
    return false;
}

/// Keep the interesting lines of a log without duplicates,
/// at most the limit.
///
/// What:
///     splits on line feeds,
///     keeps lines `is_interesting_line` accepts once in order,
///     then keeps the last `VERDICT_LINE_LIMIT` of them.
/// Why:
///     a verdict is the answer rather than the whole log,
///     and the run's failures are at the end.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// [...new Set(text.split('\n').filter((line) => isInterestingLine({ line })))]
///   .slice(-verdictLineLimit)
/// ```
pub fn verdict_lines_of(text: &str) -> Vec<String> {
    let mut seen: HashSet<String> = HashSet::new();
    let mut lines: Vec<String> = Vec::new();
    for line in text.split('\n') {
        if !is_interesting_line(line) {
            continue;
        }
        if seen.insert(line.to_string()) {
            lines.push(line.to_string());
        }
    }
    if lines.len() > VERDICT_LINE_LIMIT {
        let start: usize = lines.len() - VERDICT_LINE_LIMIT;
        lines = lines.split_off(start);
    }
    return lines;
}

/// Keep the last lines of one log,
/// without the empty line a trailing newline leaves.
///
/// What:
///     splits on line feeds,
///     removes a final empty element,
///     and keeps the last `count` lines.
///     A count of zero keeps every line as JavaScript's `slice(-0)` does.
/// Why:
///     a wait with no verdict prints how far the run got.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function tailLinesOf({ text, count }) {
///   const lines = text.split('\n');
///   return (lines.at(-1) === '' ? lines.slice(0, -1) : lines).slice(-count);
/// }
/// ```
pub fn tail_lines_of(
    text: &str,
    count: usize,
) -> Vec<String> {
    let mut lines: Vec<&str> = text.split('\n').collect();
    if lines.last() == Some(&"") {
        lines.pop();
    }
    if count == 0 {
        return lines.into_iter().map(String::from).collect();
    }
    if lines.len() > count {
        let start: usize = lines.len() - count;
        lines = lines.split_off(start);
    }
    return lines.into_iter().map(String::from).collect();
}
