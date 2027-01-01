//! What:
//!     What a scan reports about what it read:
//!     counts of places and of each class.
//! Why:
//!     Every count is a count,
//!     so a report line may be pasted anywhere the branch itself may not carry a name.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // branch-scan-report.ts
//! ```

/// What:
///     The location and scanned-text types of branch additions.
/// Why:
///     Report counts read the kind of each piece's location.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ScanLocation, ScannedText } from './branch-scan-additions.ts';
/// ```
use crate::additions::{
    ScanLocation,
    ScannedText,
};
/// What:
///     The finding type and refusing-class names.
/// Why:
///     Class counts name each class as the findings do.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Finding } from './branch-scan.ts';
/// ```
use crate::scan::{
    Finding,
    RefusingClass,
};

/// What:
///     A number of things with the word the count takes.
/// Why:
///     The report prints `1 line` and `2 lines` from the same count.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// counted({ count: 1, many: 'lines', one: 'line' }); // '1 line'
/// ```
fn counted(
    count: usize,
    many: &str,
    one: &str,
) -> String {
    let word = if count == 1 { one } else { many };
    return format!("{count} {word}");
}

/// What:
///     How many pieces of a branch's text stand at one kind of place.
/// Why:
///     The report counts added lines,
///     new file names and commit message lines.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// countOf({ additions, kind: 'added-line' });
/// ```
fn count_of(
    additions: &[ScannedText],
    matches_kind: fn(&ScanLocation) -> bool,
) -> usize {
    let mut count: usize = 0;
    for addition in additions {
        if matches_kind(&addition.location) {
            count += 1;
        }
    }
    return count;
}

/// What:
///     Whether a location is an added line.
/// Why:
///     The report counts added lines with their own word.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// location.kind === 'added-line';
/// ```
fn is_added_line(location: &ScanLocation) -> bool {
    return matches!(location, ScanLocation::AddedLine { .. });
}

/// What:
///     Whether a location is a new file name.
/// Why:
///     The report counts new file names with their own word.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// location.kind === 'new-file-name';
/// ```
fn is_new_file_name(location: &ScanLocation) -> bool {
    return matches!(location, ScanLocation::NewFileName { .. });
}

/// What:
///     Whether a location is a commit message line.
/// Why:
///     The report counts commit message lines with their own word.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// location.kind === 'commit-message-line';
/// ```
fn is_commit_message_line(location: &ScanLocation) -> bool {
    return matches!(location, ScanLocation::CommitMessageLine { .. });
}

/// What:
///     What the scan reports about the places it read,
///     as one line.
/// Why:
///     A reader sees how many places of each kind the range held.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// readReportOf({ additions, range: { base: 'origin/main', head: 'HEAD' } });
/// ```
pub fn read_report_of(
    additions: &[ScannedText],
    base: &str,
    head: &str,
) -> String {
    let added = count_of(additions, is_added_line);
    let names = count_of(additions, is_new_file_name);
    let messages = count_of(additions, is_commit_message_line);
    return format!(
        "branch-scan: {}, {}, {} of {base}...{head}",
        counted(added, "added lines", "added line"),
        counted(names, "new file names", "new file name"),
        counted(messages, "commit message lines", "commit message line")
    );
}

/// What:
///     How many findings one class holds.
/// Why:
///     A class's count line reports each class the scan found.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// countOfClass({ class: 'address', findings });
/// ```
pub fn count_of_class(
    class: RefusingClass,
    findings: &[Finding],
) -> usize {
    let mut count: usize = 0;
    for finding in findings {
        if finding.class == class {
            count += 1;
        }
    }
    return count;
}

/// What:
///     What the scan reports about one class it found.
/// Why:
///     The class's count line names no place and no matched text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// classReportOf({ class: 'address', findings: [] }); // 'branch-scan: address: 0'
/// ```
pub fn class_report_of(
    class: RefusingClass,
    findings: &[Finding],
) -> String {
    return format!(
        "branch-scan: {}: {}",
        class.as_str(),
        count_of_class(class, findings)
    );
}
