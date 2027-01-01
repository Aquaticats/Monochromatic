//! What:
//!  The lines of a reflog as Git reads them:
//!  the two object names one line holds,
//!  the message beside them,
//!  and whether a file of a name below `logs` is one Git reads as a reflog at all.
//! Why:
//!  A removal deletes every log of a worktree with its own Git directory,
//!  so the names those lines hold are what a removal would strand,
//!  and both readers of a log in this folder ask these questions the same way:
//!  the one that reads a worktree's own logs and the one that reads the repository's.
//!  Git skips a line it cannot read and a file whose name is no ref name,
//!  so this reading skips them too rather than refusing the whole proof over a torn last line.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const names: [string, string] | undefined = reflogLineNames(line);
//! const message: string = theMessageOfAReflogLine(line);
//! isAReflogFileName(name) // true for 'HEAD', false for 'HEAD.lock'
//! ```

// What:     `use super::worktree_removal_what_a_record_holds::{SHA1_DIGITS, SHA256_DIGITS,
//           as_git_prints_an_object_name};` imports the two lengths an object name has and the case Git prints one in.
// Why:      A reflog line holds two object names of the repository's own kind, and the comparison of them with a name Git
//           printed is the comparison this folder's other readers already make.
//
// In TS you'd write (pseudocode):
// ```ts
// import { SHA1_DIGITS, SHA256_DIGITS, asGitPrintsAnObjectName } from './worktree_removal_what_a_record_holds';
// ```
use super::worktree_removal_what_a_record_holds::{
    SHA1_DIGITS,
    SHA256_DIGITS,
    as_git_prints_an_object_name,
};

/// What:
///  The message Git reads in a reflog line:
///  every byte after its first tab,
///  without the line's newline.
/// Why:
///  Git prints the message of the entry it judged beside its answer,
///  so the message is what proves which entry an answer belongs to;
///  a line of the older shape holds no tab and so no message.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// theMessageOfAReflogLine('aaa bbb Fixture <f@e> 1 +0000\tcommit: c1\n') // 'commit: c1'
/// ```
pub(super) fn the_message_of_a_reflog_line(line: &[u8]) -> String {
    let body: &[u8] = line.strip_suffix(b"\n").unwrap_or(line);
    let mut tab: Option<usize> = None;
    for (at, byte) in body.iter().enumerate() {
        if *byte == b'\t' {
            tab = Some(at);
            break;
        }
    }
    let Some(tab_at) = tab else {
        return String::new();
    };
    return String::from_utf8_lossy(&body[tab_at + 1..]).into_owned();
}

/// What:
///  Whether Git reads a file of this name as a reflog.
/// Why:
///  Git's reflog iterator walks the files below `logs` and skips every one whose name is not a ref name
///  (`files_reflog_iterator_advance` in Git's `refs/files-backend.c` asks `check_refname_format(basename,
///  REFNAME_ALLOW_ONELEVEL)`),
///  so a lock file a killed Git left behind names nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// isAReflogFileName('HEAD') // true; isAReflogFileName('HEAD.lock') // false
/// ```
pub(super) fn is_a_reflog_file_name(name: &[u8]) -> bool {
    if name.is_empty()
        || name[0] == b'.'
        || name.ends_with(b".")
        || name.ends_with(b".lock")
        || name == b"@"
    {
        return false;
    }
    let mut previous: u8 = 0;
    for byte in name {
        if byte.is_ascii_control() || *byte == b' ' || b"~^:?*[\\".contains(byte) {
            return false;
        }
        if (previous == b'.' && *byte == b'.') || (previous == b'@' && *byte == b'{') {
            return false;
        }
        previous = *byte;
    }
    return true;
}

/// What:
///  The lines of a text that end in a newline,
///  which are the ones Git reads.
/// Why:
///  Git's reflog reader skips a last line that has no newline
///  (`show_one_reflog_ent` in Git's `refs/files-backend.c`),
///  so a file writing its last line names nothing yet.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// completeLines('a\nb') // ['a\n']
/// ```
pub(super) fn complete_lines(text: &[u8]) -> Vec<&[u8]> {
    let mut lines: Vec<&[u8]> = Vec::new();
    let mut rest: &[u8] = text;
    while let Some(end) = rest.iter().position(
        crate::waits_logs_names_and_checksums_used_everywhere::answering_the_byte_questions_a_scan_of_git_output_asks::the_bytes_that_separate_lines_paths_and_words::is_line_feed_byte,
    ) {
        lines.push(&rest[..=end]);
        rest = &rest[end + 1..];
    }
    return lines;
}

/// What:
///  The two object names of one reflog line,
///  when Git reads that line as a reflog entry.
/// Why:
///  Git writes `old new name <email> time zone<TAB>message` and reads only a line of that shape,
///  so a line of any other shape names nothing and is skipped rather than refused:
///  a torn last line is what a log of a busy worktree ends with.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// reflogLineNames('aaa... bbb... Fixture <f@e> 1700000000 +0000\tx\n') // [old, new]
/// ```
pub(super) fn reflog_line_names(line: &[u8]) -> Option<(String, String)> {
    let body: &[u8] = line.strip_suffix(b"\n")?;
    let (old, after_old) = take_a_reflog_name(body)?;
    let (new, rest) = take_a_reflog_name(after_old)?;
    // The ident ends at its first `>`, which the space before the time follows.
    let mut at: Option<usize> = None;
    for (position, byte) in rest.iter().enumerate() {
        if *byte == b'>' {
            at = Some(position);
            break;
        }
    }
    let ident_end: usize = at?;
    let after_ident: &[u8] = rest.get(ident_end + 1..)?.strip_prefix(b" ")?;
    // The time is a decimal number, and the zone a sign and four digits.
    let mut digits: Option<usize> = None;
    for (position, byte) in after_ident.iter().enumerate() {
        if !byte.is_ascii_digit() {
            digits = Some(position);
            break;
        }
    }
    let digit_count: usize = digits?;
    if digit_count == 0 {
        return None;
    }
    let after_time: &[u8] = after_ident.get(digit_count..)?.strip_prefix(b" ")?;
    let sign: &[u8] = after_time.get(..1)?;
    if sign != b"+" && sign != b"-" {
        return None;
    }
    let zone: &[u8] = after_time.get(1..4 + 1)?;
    if !zone.iter().all(u8::is_ascii_digit) {
        return None;
    }
    return Some((old, new));
}

/// What:
///  The seconds-since-the-epoch time field of one reflog line Git reads as an entry,
///  or nothing when the line is of another shape.
/// Why:
///  Git's expiry compares the entry's own time with the repository's thresholds,
///  so the time this program reads from the same line is what its rule judges.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// theTimeOfAReflogLine('aaa... bbb... Fixture <f@e> 1700000000 +0000\tx\n') // 1700000000
/// ```
pub(super) fn the_time_of_a_reflog_line(line: &[u8]) -> Option<i64> {
    let body: &[u8] = line.strip_suffix(b"\n")?;
    let (_, after_old) = take_a_reflog_name(body)?;
    let (_, rest) = take_a_reflog_name(after_old)?;
    let ident_end: usize = rest.iter().position(|byte| return *byte == b'>')?;
    let after_ident: &[u8] = rest.get(ident_end + 1..)?.strip_prefix(b" ")?;
    let mut digits: usize = 0;
    while digits < after_ident.len() && after_ident[digits].is_ascii_digit() {
        digits += 1;
    }
    if digits == 0 {
        return None;
    }
    let text: &str = std::str::from_utf8(&after_ident[..digits]).ok()?;
    return text.parse::<i64>().ok();
}

/// What:
///  One object name at the start of these bytes and the space after it,
///  or nothing.
/// Why:
///  A reflog line begins with two object names of the repository's kind,
///  each followed by one space,
///  and the longer kind is tried first so a name of the shorter kind is never read as one of the longer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// takeAReflogName(`${'a'.repeat(40)} rest`) // ['aaa...', ' rest']
/// ```
fn take_a_reflog_name(bytes: &[u8]) -> Option<(String, &[u8])> {
    for digits in [SHA256_DIGITS, SHA1_DIGITS] {
        if bytes.len() <= digits || bytes[digits] != b' ' {
            continue;
        }
        let name: &[u8] = &bytes[..digits];
        if !name.iter().all(u8::is_ascii_hexdigit) {
            continue;
        }
        let text: &str = std::str::from_utf8(name).ok()?;
        return Some((as_git_prints_an_object_name(text), &bytes[digits + 1..]));
    }
    return None;
}

/// What:
///  Whether two object names are the same object,
///  whatever case each was written in.
/// Why:
///  This is the comparison Git makes of two names,
///  and it is used wherever a name read from a file meets a name Git printed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// theSameObjectName(one, other) // one.toLowerCase() === other.toLowerCase()
/// ```
pub(super) fn the_same_object_name(
    one: &str,
    other: &str,
) -> bool {
    return one.eq_ignore_ascii_case(other);
}
