//! What:
//!  The sentence one refused line of an old index is answered with,
//!  for a reader who meets it in the move's report.
//! Why:
//!  Every finding names the item's first line,
//!  its whole text and one of the three reasons,
//!  so a caller keeps every line no new index can hold and reports why.
//!  Captured from `package/git-policy/cli/bin/native-one-index-per-target-folder-carrying-the-lines-saying-why-a-line-is-refused.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { findingsOf, unsplitLine } from './native-one-index-per-target-folder-carrying-the-lines-saying-why-a-line-is-refused.ts';
//! ```

/// Import the finding and unsplit-line records and their reasons.
use crate::module_index_parts::{
    LineFinding,
    UnsplitLine,
    UnsplitReason,
};

/// The sentence that says why one line cannot be split,
/// for a reader who meets it.
fn reason_clause(reason: UnsplitReason) -> &'static str {
    return match reason {
        UnsplitReason::CodeInTheIndex => "it is code in the index, which an index may not hold",
        UnsplitReason::NamesNoPlacedModule => "it names no placed module",
        UnsplitReason::CannotBeRead => "it is a line this reading cannot read",
    };
}

/// One line this reading refuses,
/// as the caller reads it.
pub fn unsplit_line(
    finding: &LineFinding,
    folder: &str,
) -> UnsplitLine {
    let clause: &str = reason_clause(finding.reason);
    let message: String = format!(
        "The index of '{}' holds the line {} that this reading cannot split, because {}: {}",
        folder, finding.line, clause, finding.text
    );
    return UnsplitLine {
        line: finding.line,
        text: finding.text.clone(),
        block: finding.block.clone(),
        reason: finding.reason,
        message,
    };
}

/// Every finding the reading answered,
/// in the old index's line order.
pub fn findings_of(
    findings: &[LineFinding],
    folder: &str,
) -> Vec<UnsplitLine> {
    let mut lines: Vec<UnsplitLine> = Vec::new();
    for finding in findings {
        lines.push(unsplit_line(finding, folder));
    }
    lines.sort_by_key(|line| return line.line);
    return lines;
}
