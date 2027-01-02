//! What:
//!  The typed readers of the install proof's container text answers:
//!  a commit status line,
//!  a failed-unit listing and journal line counts.
//! Why:
//!  The install proof judges its machine on these three host-side readings,
//!  so every reader is pure and testable without any container.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! statusOf({ printed }); nonEmptyLines({ listed }); countsOfJournalLines({ journal });
//! ```

/// What:
///  `parse_javascript_number` reads a number by JavaScript's rules,
///  and `trim_javascript_whitespace` trims both ends by the whitespace set JavaScript uses.
///  Their sibling `str::parse` would reject what JavaScript accepts and `str::trim` follows a different whitespace set.
/// Why:
///  the status line is read and the listing lines are trimmed the way the proof's TypeScript form did.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const number = Number(text); const line = candidate.trim();
/// ```
use git_policy_rented_try::rented_options_javascript_text::parse_javascript_number;
/// Import the trim of both ends as JavaScript does it.
use monochromatic_javascript_text::trim_javascript as trim_javascript_whitespace;

/// The prefix a background commit's status line starts with.
const STATUS_PREFIX: &str = "status=";
/// The marker a wrapper service writes when it starts under a release.
const START_MARKER: &str = "started release=";
/// The marker systemd writes when a start failed at the EXEC step.
const EXEC_FAILURE_MARKER: &str = "203/EXEC";
/// The marker systemd writes when a unit reached its start limit.
const START_LIMIT_MARKER: &str = "start-limit-hit";

/// What:
///  `is_signed_integer` accepts an optional minus and at least one ASCII digit.
/// Why:
///  The status reader accepts only `status=-15` or `status=007` shapes and refuses plus signs,
///  spaces and trailing words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const body = text.startsWith('-') ? text.slice(1) : text; if (body === '') return false; return [...body].every((c) => c >= '0' && c <= '9');
/// ```
fn is_signed_integer(text: &str) -> bool {
    let body: &str = text.strip_prefix('-').unwrap_or(text);
    if body.is_empty() {
        return false;
    }
    for character in body.chars() {
        if !character.is_ascii_digit() {
            return false;
        }
    }
    return true;
}

/// What:
///  `status_of` reads the status a background commit wrote,
///  or one when absent.
/// Why:
///  A printout with no valid whole-line status answers one,
///  which counts as a commit that did not land.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const line = printed.split('\n').find((candidate) => candidate.startsWith('status=')); if (line === undefined) return 1; const text = line.slice('status='.length); if (!isSignedInteger(text)) return 1; return Number(text);
/// ```
pub fn status_of(printed: &str) -> f64 {
    let line: &str = match printed
        .split('\n')
        .find(|candidate| return candidate.starts_with(STATUS_PREFIX))
    {
        Some(value) => value,
        None => return 1.0,
    };
    let text: &str = &line[STATUS_PREFIX.len()..];
    if !is_signed_integer(text) {
        return 1.0;
    }
    return match parse_javascript_number(text) {
        Some(value) => value,
        None => 1.0,
    };
}

/// What:
///  `non_empty_lines` trims each listing line with JavaScript rules and drops empties.
/// Why:
///  The failed-unit listing quotes only unit names that stand there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// listed.split('\n').map((line) => line.trim()).filter((line) => line !== '');
/// ```
pub fn non_empty_lines(listed: &str) -> Vec<String> {
    let mut output: Vec<String> = Vec::new();
    for line in listed.split('\n') {
        let trimmed: &str = trim_javascript_whitespace(line);
        if !trimmed.is_empty() {
            output.push(trimmed.to_owned());
        }
    }
    return output;
}

/// What:
///  `JournalCounts` counts starts,
///  EXEC failures and start-limit hits.
/// Why:
///  The install proof prints and judges these three counts together.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type JournalCounts = { readonly starts: number; readonly execFailures: number; readonly limits: number };
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct JournalCounts {
    /// How many starts of a wrapper service this run made.
    pub starts: usize,
    /// How many starts the manager failed at the EXEC step.
    pub exec_failures: usize,
    /// How many wrapper units reached the start limit.
    pub limits: usize,
}

/// What:
///  `count_holding` counts the journal lines that contain one marker.
/// Why:
///  Each journal count uses the same line-membership rule.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// lines.filter((line) => line.includes(needle)).length;
/// ```
fn count_holding(
    lines: &[&str],
    needle: &str,
) -> usize {
    let mut count: usize = 0;
    for line in lines {
        if line.contains(needle) {
            count += 1;
        }
    }
    return count;
}

/// What:
///  `counts_of_journal_lines` counts the three markers in one journal read.
/// Why:
///  The install proof requires at least one start,
///  no EXEC failure and no start-limit hit from its own machine journal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const lines = journal.split('\n'); return { starts: countHolding({ lines, needle: startMarker }), execFailures: countHolding({ lines, needle: execFailureMarker }), limits: countHolding({ lines, needle: startLimitMarker }) };
/// ```
pub fn counts_of_journal_lines(journal: &str) -> JournalCounts {
    let lines: Vec<&str> = journal.split('\n').collect();
    return JournalCounts {
        starts: count_holding(lines.as_slice(), START_MARKER),
        exec_failures: count_holding(lines.as_slice(), EXEC_FAILURE_MARKER),
        limits: count_holding(lines.as_slice(), START_LIMIT_MARKER),
    };
}
