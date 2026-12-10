//! What:
//!  A record read back:
//!  the kind its first line names,
//!  the branch,
//!  the commit,
//!  the address a record of a push whose address holds no repository keeps,
//!  and the words the lines after them carry.
//! Why:
//!  A record may have been written by this release or by the one before the data folder's rename,
//!  and a file without a first line is the finished text an earlier release wrote;
//!  one reading serves the step that shows a record and the step that settles it.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function parseRecord(text: string, reportMagic: string): ParsedRecord | undefined;
//! ```

/// Import the first lines,
/// the field names and the kinds a record can carry,
/// with the earlier spelling one of them may be written in.
use super::push_failure_notice_record_text::{
    ADDRESS_FIELD,
    BRANCH_FIELD,
    COMMIT_FIELD,
    LOST_MAGIC,
    NO_REMOTE_AT_THE_ADDRESS_MAGIC,
    RECORD_MAGIC,
    REFUSED_WITH_RETRY_MAGIC,
    RecordKind,
    SKIPPED_MAGIC,
    UNFINISHED_MAGIC,
    UNFINISHED_NO_RETRY_MAGIC,
    earlier_spelling,
};
/// Import the data folder's names,
/// because a record written before the rename carries the earlier spelling of its first line.
use crate::waits_logs_names_and_checksums_used_everywhere::every_name_this_program_answers_to_and_keeps_on_disk::wrapper_names_old_and_new::DATA_FOLDER;

/// What:
///  One record's parts:
///  the branch and the commit it is about,
///  the address it names (empty for every kind but one),
///  and what the push came to with the words below it.
/// Why:
///   A caller needs the branch before the claim and the address only for the kind that has one,
/// and one value keeps the fields together with the reading that proves they belong to each other.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ParsedRecord = { branch: string; commit: string; address: string; kind: RecordKind };
/// ```
pub(crate) struct ParsedRecord<'a> {
    /// The branch whose push the record is about.
    pub(super) branch: &'a str,
    /// The commit whose push the record is about.
    pub(super) commit: &'a str,
    /// The address a record of a push whose address holds no repository names,
    /// and empty for every other kind.
    pub(super) address: &'a str,
    /// What the push came to,
    /// with the words the record carries.
    pub(super) kind: RecordKind<'a>,
}

/// What:
///  The current first line a record's first line stands for:
/// the line itself,
/// or the same line in the spelling an earlier
///  release wrote (`cli-git push notice 1`).
/// Why:
///   The folder of the records is moved to its current name in place,
/// so records written before the rename are still there with
///  their own first lines,
/// and they are records of the same fields.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const currentMagic = (line: string) => MAGICS.find((magic) => line === magic || line === magic.replace(CURRENT, EARLIER))
/// ```
/// The first line a record of a push that succeeded carries is named by the caller,
/// because that line belongs to the reports module,
/// and this file reads a record without reaching for another module's records.
fn current_magic_of(
    line: &str,
    report_magic: &'static str,
) -> Option<&'static str> {
    for current in [
        RECORD_MAGIC,
        REFUSED_WITH_RETRY_MAGIC,
        UNFINISHED_MAGIC,
        UNFINISHED_NO_RETRY_MAGIC,
        SKIPPED_MAGIC,
        NO_REMOTE_AT_THE_ADDRESS_MAGIC,
        report_magic,
        LOST_MAGIC,
    ] {
        let earlier: Option<String> = current
            .strip_prefix(DATA_FOLDER.current)
            .map(earlier_spelling);
        if line == current || earlier.as_deref() == Some(line) {
            return Some(current);
        }
    }
    return None;
}

/// What:
///  The parts of a record written by this release or by the release before the rename.
/// Why:
///   The step that claims a record and the step that words it read the same value,
/// so neither can read a branch and a commit that disagree.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// parseRecord(text, REPORT_MAGIC) // { branch, commit, address, kind } | undefined
/// ```
pub(crate) fn parse_record<'a>(
    text: &'a str,
    report_magic: &'static str,
) -> Option<ParsedRecord<'a>> {
    // What:     The record's header and its words are the two halves of the first blank line.
    // Why:      The words may hold a blank line of Git's own, so the header is bounded by the first one and not by a count
    //           of lines; a record with no blank line at all is one this release never writes, and it is shown as it stands.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const cut = text.indexOf('\n\n'); if (cut === -1) return undefined;
    // ```
    let (header, reason): (&str, &str) = text.split_once("\n\n")?;
    let mut lines = header.split('\n');
    let magic: &str = current_magic_of(lines.next()?, report_magic)?;
    let branch: &str = lines.next()?.strip_prefix(BRANCH_FIELD)?;
    let commit: &str = lines.next()?.strip_prefix(COMMIT_FIELD)?;
    // What:     The address is the header's fourth line in the one kind that keeps one, and no line at all in every other.
    // Why:      A record of a push whose address holds no repository is the only one that needs the address, so its line is
    //           read where it stands and no other record's header changes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const fourth = lines.next(); const address = fourth?.startsWith('address: ') ? fourth.slice(9) : '';
    // ```
    let fourth: Option<&str> = lines.next();
    let (address, rest): (&str, Option<&str>) = match fourth {
        Some(line) => match line.strip_prefix(ADDRESS_FIELD) {
            Some(address) => (address, lines.next()),
            None => ("", Some(line)),
        },
        None => ("", None),
    };
    // What:     Nothing may follow the header's last field.
    // Why:      A record with a line the parser does not know is one this release did not write, and reading it as a known
    //           kind would show a person words from a shape nothing checked.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (rest !== undefined) return undefined;
    // ```
    if rest.is_some() {
        return None;
    }
    let kind: RecordKind<'_> = match magic {
        LOST_MAGIC => RecordKind::Lost,
        SKIPPED_MAGIC => RecordKind::Skipped(reason),
        REFUSED_WITH_RETRY_MAGIC => RecordKind::RefusedWithRetry(reason),
        UNFINISHED_MAGIC => RecordKind::Unfinished(reason),
        UNFINISHED_NO_RETRY_MAGIC => RecordKind::UnfinishedWithNoRetry(reason),
        NO_REMOTE_AT_THE_ADDRESS_MAGIC => RecordKind::NoRemoteAtTheAddress(reason),
        other if other == report_magic => RecordKind::Reported(reason),
        _ => RecordKind::Failed(reason),
    };
    // What:     The four parts travel together as one value.
    // Why:      A caller reads the branch, the commit, the address and the kind from the same record.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { branch, commit, address, kind };
    // ```
    return Some(ParsedRecord {
        branch,
        commit,
        address,
        kind,
    });
}
