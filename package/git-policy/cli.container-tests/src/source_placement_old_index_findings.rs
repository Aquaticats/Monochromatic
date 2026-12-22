//! What:
//!  Writing one refused old-index line as the sentence a caller reports.
//! Why:
//!  Every finding names the item's first line,
//!  its whole text and one of three reasons,
//!  and the answer keeps them in old line order.
//!  Captured from `native-one-index-per-target-folder-carrying-the-lines-saying-why-a-line-is-refused.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { findingsOf, unsplitLine } from './native-one-index-per-target-folder-carrying-the-lines-saying-why-a-line-is-refused.ts';
//! ```

/// Import the finding and unsplit records.
use crate::source_placement_old_index_parts::{
    LineFinding,
    UnsplitLine,
    UnsplitReason,
};

/// The sentence clause explaining one reason.
fn reason_clause(reason: UnsplitReason) -> &'static str {
    return match reason {
        UnsplitReason::CodeInTheIndex => {
            "it is code in the index, which an index may not hold"
        }
        UnsplitReason::NamesNoPlacedModule => "it names no placed module",
        UnsplitReason::CannotBeRead => "it is a line this reading cannot read",
    };
}

/// One line this reading refuses,
/// as the caller reads it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function unsplitLine({ finding, folder }: { finding: LineFinding; folder: string }): UnsplitLine
/// ```
pub fn unsplit_line(
    finding: &LineFinding,
    folder: &str,
) -> UnsplitLine {
    // The reason as the clause the sentence reads.
    let clause: &str = reason_clause(finding.reason);
    return UnsplitLine {
        line: finding.line,
        text: finding.text.clone(),
        block: finding.block.clone(),
        reason: finding.reason,
        message: format!(
            "The index of '{folder}' holds the line {} that this reading cannot split, because {clause}: {}",
            finding.line, finding.text
        ),
    };
}

/// Every finding the reading answered,
/// in old line order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function findingsOf({ findings, folder }: { findings: LineFinding[]; folder: string }): UnsplitLine[]
/// ```
pub fn findings_of(
    findings: &[LineFinding],
    folder: &str,
) -> Vec<UnsplitLine> {
    // The findings as the answer holds them.
    let mut lines: Vec<UnsplitLine> = Vec::new();
    for finding in findings {
        lines.push(unsplit_line(finding, folder));
    }
    lines.sort_by(|left, right| return left.line.cmp(&right.line));
    return lines;
}
