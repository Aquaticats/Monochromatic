//! What:
//!  When one branch reflog first named a commit and the reflog line fields it reads.
//! Why:
//!  Both the reflog reader and the witness parser read line fields,
//!  and keeping them here breaks the module loop.

use crate::waits_logs_names_and_checksums_used_everywhere::answering_the_byte_questions_a_scan_of_git_output_asks::the_bytes_that_separate_lines_paths_and_words::is_space_byte;

/// What:
///  When one branch's reflog first named a commit as its new value from another commit.
/// Why:
///  The earliest such time among the branches naming a tip is the maker of that tip;
///  equal times or a line without a time cannot tell which branch made it.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum TipMove {
    /// No line moved onto the commit.
    NoMove,
    /// The earliest line that moved onto it,
    /// at this Unix second.
    At(i64),
    /// A line moved onto it,
    /// but its time field could not be read.
    Untimed,
}

/// What:
///  The earliest time any line of `text` moved onto `commit`,
///  or that a line did so without a readable time.
/// Why:
///  The sweep compares branches' own reflogs and does not read their messages.
pub(crate) fn moved_onto_when_in_text(
    text: &[u8],
    commit: &str,
    merge_move: Option<MergeMove<'_>>,
) -> TipMove {
    let wanted: &[u8] = commit.as_bytes();
    let mut earliest: Option<i64> = None;
    let mut untimed: bool = false;
    for line in text.split(is_line_end) {
        let Some((old, next)) = moved_between(line) else {
            continue;
        };
        if next != wanted || old == next || is_no_commit(old) {
            continue;
        }
        let the_merges_own_move: bool = match merge_move {
            Some(skipped) => old == skipped.from.as_bytes() && next == skipped.to.as_bytes(),
            None => false,
        };
        if the_merges_own_move {
            continue;
        }
        match reflog_line_second(line) {
            Some(second) => {
                earliest = Some(match earliest {
                    Some(found) => found.min(second),
                    None => second,
                });
            }
            None => untimed = true,
        }
    }
    return match earliest {
        Some(second) => TipMove::At(second),
        None if untimed => TipMove::Untimed,
        None => TipMove::NoMove,
    };
}

/// The Unix second of a reflog line's committer time,
/// or nothing when the line has no such field.
pub(super) fn reflog_line_second(line: &[u8]) -> Option<i64> {
    let before_message: &[u8] = match line.iter().position(is_tab) {
        Some(at) => line.get(..at)?,
        None => line,
    };
    let text: &str = std::str::from_utf8(before_message).ok()?;
    let fields: Vec<&str> = text.split_whitespace().collect();
    let second_field: &&str = fields.get(fields.len().checked_sub(2)?)?;
    return second_field.parse::<i64>().ok();
}

/// What:
///  Whether one reflog field is the name a reference had before it existed,
///  which is the null object name of the repository's own hash.
/// Why:
///  Measured with Git 2.56 on a fixture:
///  `git worktree add -b task-z` writes `0000...0000 <commit> ... branch: Created from HEAD`,
///  and no branch ever pointed anywhere before that line.
///  A reset onto a commit and a commit of its own both record the commit the branch held before them,
///  so a line whose old value is this name is the one line that says nothing about who made a commit.
///  Git writes the name with as many zeros as the repository's hash is wide.
pub(super) fn is_no_commit(field: &[u8]) -> bool {
    return !field.is_empty() && field.iter().all(is_zero);
}

/// Whether the byte is the tab that ends a reflog line's fields.
pub(super) fn is_tab(byte: &u8) -> bool {
    return *byte == b'\t';
}

/// Whether the byte is the zero a null object name is made of.
/// Why:
///  Named apart from the test that uses it,
///  because a closure that captures nothing is what this codebase keeps out of its calls.
fn is_zero(byte: &u8) -> bool {
    return *byte == b'0';
}

/// Whether the byte ends a line of a reflog.
/// Why:
///  Named apart from the split that uses it,
///  because a closure that captures nothing is what this codebase keeps out of its calls.
pub(super) fn is_line_end(byte: &u8) -> bool {
    return *byte == b'\n';
}

/// The two commits one reflog line moves between,
/// the one it moved from and the one it moved to,
/// or nothing when the line holds no such pair.
/// Why:
///  Every line begins with those two fields as hexadecimal,
///  and the rest of it is the person's name and words,
///  which this reads no part of.
pub(super) fn moved_between(line: &[u8]) -> Option<(&[u8], &[u8])> {
    let after_old: usize = line.iter().position(is_space_byte)?;
    let rest: &[u8] = line.get(after_old + 1..)?;
    let after_next: usize = rest.iter().position(is_space_byte)?;
    return Some((line.get(..after_old)?, rest.get(..after_next)?));
}

/// What:
///  The one move a merge makes in the branch it ran in,
///  which is no witness that the commit it moved onto came from another branch.
/// Why:
///  A fast-forward leaves the branch the merge ran in on the tip the landed branch has,
///  and Git records that move in its reflog exactly as it records one the person made:
///  a merge's own move is therefore skipped by the pair of commits it wrote,
///  while any other move of the same branch,
///  made before or after it,
///  still counts.
///  Measured with Git 2.56 on fixtures on 2026-11-11:
///  a fast-forward,
///  a `--no-ff` merge and an octopus merge each write one line in the branch they ran in,
///  whose old value is the head before the merge and whose new value is the head after it.
#[derive(Clone, Copy, Debug)]
pub(crate) struct MergeMove<'a> {
    /// The commit the branch held before the merge.
    pub(crate) from: &'a str,
    /// The commit it holds now.
    pub(crate) to: &'a str,
}
