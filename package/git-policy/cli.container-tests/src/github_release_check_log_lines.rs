//! What:
//!  The log-line readers and de-duplicating appender the GitHub release check's share check uses.
//! Why:
//!  The share check compares nextest rows and merges lines into one gate log,
//!  and its own file stays within the code-line budget.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // nextestResultRowOf(line), pushOnce(lines, seen, line)
//! ```

/// Import the ordered set that remembers lines already added.
use std::collections::BTreeSet;

/// Whether one status word is a nextest result row tag.
fn is_result_status(status: &str) -> bool {
    if matches!(
        status,
        "PASS" | "FAIL" | "SKIP" | "UNRUN" | "LEAK" | "TIMEOUT"
    ) {
        return true;
    }
    return status.starts_with("SIG")
        && status.len() > 3
        && status[3..].chars().all(|character| {
            return character.is_ascii_uppercase()
                || character.is_ascii_digit()
                || character == '_';
        });
}

/// Parse one nextest result row into its status word and test name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function nextestResultRowOf(line: string): { status: string; name: string } | undefined
/// ```
pub(crate) fn nextest_result_row_of(line: &str) -> Option<(String, String)> {
    let trimmed: &str = line.trim_start();
    let bracket_at: usize = trimmed.find(" [")?;
    let status: &str = &trimmed[..bracket_at];
    if !is_result_status(status) {
        return None;
    }
    let after_open: &str = &trimmed[bracket_at + 2..];
    let close: usize = after_open.find(']')?;
    let mut after: &str = &after_open[close + 1..];
    if !after.starts_with(' ') {
        return None;
    }
    after = &after[1..];
    if after.starts_with('(') {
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
    let mut parts = after.splitn(2, ' ');
    let suite: &str = parts.next()?;
    let name: &str = parts.next()?.trim();
    if suite.is_empty() || name.is_empty() {
        return None;
    }
    return Some((status.to_string(), name.to_string()));
}

/// Add one line to the merged log only once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function pushOnce(lines: string[], seen: Set<string>, line: string): void
/// ```
pub(crate) fn push_once(
    lines: &mut Vec<String>,
    seen: &mut BTreeSet<String>,
    line: &str,
) {
    let owned: String = line.trim_end().to_string();
    if seen.insert(owned.clone()) {
        lines.push(owned);
    }
}
