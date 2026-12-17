//! What:
//! Writes changes into a line.
//! Why:
//! A rule finds all its places in the line as it was,
//! and parallel rules do too,
//! so the changes are written together.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function writeChanges(line: string, changes: TextEdit[]): string;
//! ```

/// What:
/// One piece of text to replace.
/// Why:
/// Each change says which bytes to replace and with what.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { TextEdit } from './what_a_rule_looks_at_and_changes.ts';
/// ```
use crate::applying_rules_to_a_line::what_a_rule_looks_at_and_changes::TextEdit;

/// What:
/// Writes every change into the line,
/// from left to right.
/// Why:
/// A change that reaches into an earlier one is left out:
/// a rule on `echo $(git push)` sees the inner command as a command of its own and again inside the outer one,
/// and it should act on it once.
pub(crate) fn write_changes(
    line: &str,
    changes: &[TextEdit],
) -> String {
    // What:
    // `to_vec` copies the lent changes,
    // and a pair is compared by its first value and then by its second.
    // Why:
    // The changes come in the order the commands were found,
    // not in the order of the line.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const sorted = changes.toSorted((a, b) => a.start - b.start || a.end - b.end);
    // ```
    let mut sorted: Vec<TextEdit> = changes.to_vec();
    sorted.sort_by_key(|change| return (change.start, change.end));
    // The same text put in at the same place twice counts once.
    sorted.dedup();
    let mut out: String = String::with_capacity(line.len());
    // Everything in front of this byte is written.
    let mut written: usize = 0;
    for change in sorted {
        if change.start < written {
            continue;
        }
        // What:
        // `push_str` adds a lent text at the end,
        // and `&line[a..b]` lends a part of the line.
        // Why:
        // What stands between two changes stays as it was typed.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // out += line.slice(written, change.start) + change.replacement;
        // ```
        out.push_str(&line[written..change.start]);
        out.push_str(&change.replacement);
        written = change.end;
    }
    out.push_str(&line[written..]);
    return out;
}
