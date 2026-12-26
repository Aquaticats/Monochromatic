//! What:
//!  The commits a branch's own reflog says it moved between.
//! Why:
//!  A branch's reflog is the only record of how it came to the commit it points at:
//!  every line names the commit the branch held before it and the one it held after,
//!  and its first line names no commit as the value before it,
//!  because no branch pointed anywhere before that line.
//!  The landed sweep asks those two questions to decide whether a branch that a merge brought in holds a commit of its own
//!  (`worktree_landed_removal.rs`),
//!  which is what keeps a worktree a person has not started work in out of the sweep
//!  and what keeps one whose branch a person moved onto another branch's commit.
//!  The reader is its own file because Git's reflog format is:
//!  bytes rather than text,
//!  because a branch name's bytes are the person's,
//!  and only the two commit fields of a line are read at all,
//!  which are hexadecimal whatever they hold.
//!  Every read of a reflog is `plain_file.rs`'s:
//!  the name sits beside a checkout any process may write,
//!  so it may hold a named pipe,
//!  and an open that waited for a writer there would hold the person's `git merge`,
//!  which reads it,
//!  with nothing said and no end
//!  (a cross-vendor review of the landed sweep,
//!  round 208).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! branchMadeAt(commonDir, 'refs/heads/feature'); // 'dfc6c4e...' | undefined
//! branchMovedOnto(commonDir, 'refs/heads/main', 'dfc6c4e...'); // false for a branch created there
//! ```

// Whether the byte separates two fields of a reflog line.
// The answer is the shared one: `is_space_byte`.
use crate::waits_logs_names_and_checksums_used_everywhere::answering_the_byte_questions_a_scan_of_git_output_asks::the_bytes_that_separate_lines_paths_and_words::is_space_byte;

/// What:
///  `read_plain_file` reads a whole plain file under a limit,
///  and `read_plain_file_first_line` stops at its first line break.
/// Why:
///  The sweep reads a branch's oldest entry for its first line
///  and every line of a branch for the witness question.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readPlainFile, readPlainFileFirstLine } from '../plain_file';
/// ```
use crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::plain_file::{
    read_plain_file,
    read_plain_file_first_line,
};
/// What:
///  `RefCell` lets a reader shared by one sweep record what it has learnt through an ordinary borrow.
/// Why:
///  A sweep asks about a branch from several helpers that lend the same reader.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a mutable object captured by the helpers.
/// ```
use std::cell::RefCell;
/// What:
///  `HashMap` maps each branch reference to what this sweep has read of its reflog.
/// Why:
///  A lookup by branch name is what remembers a reflog across one sweep's questions.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const learnt = new Map<string, LearntReflog>();
/// ```
use std::collections::HashMap;
/// What:
///  `Path` is a borrowed filesystem path and `PathBuf` its owned sibling.
/// Why:
///  The common Git directory is lent to the reader and a reflog path is built to read it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a path is a string.
/// ```
use std::path::{
    Path,
    PathBuf,
};
/// What:
///  `SystemTime` is an instant a file's metadata carries as its modification time.
/// Why:
///  A remembered reflog is used again only while its size and modification time are unchanged.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: Date, from stat.mtime.
/// ```
use std::time::SystemTime;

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
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const mergeMove = { from: 'a1b2c3d...', to: 'dfc6c4e...' };
/// ```
#[derive(Clone, Copy, Debug)]
pub(crate) struct MergeMove<'a> {
    /// The commit the branch held before the merge.
    pub(crate) from: &'a str,
    /// The commit it holds now.
    pub(crate) to: &'a str,
}

/// How many bytes of one branch's reflog this reads.
/// Why:
///   A reflog grows with every move of its branch,
///  and the sweep reads one for the candidate and for every landed branch it asks about,
///  so a file that grows without bound would decide how much memory a merge reads.
///  Measured on this repository on 2026-11-11:
///  its `logs/HEAD` holds 8,267 lines in 1,844,737 bytes,
///  which is 224 bytes a line,
///  so this bound is about 75,000 moves of one branch.
///  A reflog past it answers nothing,
///  and the caller then treats the branch as it does one whose reflog Git no longer keeps.
const REFLOG_LIMIT: u64 = 16 << 20;

/// What:
///  The size and modification time of one reflog file when it was read.
/// Why:
///  A sweep remembers what it read about a branch,
///  and a reflog rewritten since then has a new stamp and is read again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type FileStamp = { size: number; modified: Date };
/// ```
#[derive(Clone, Copy, Eq, PartialEq)]
struct FileStamp {
    /// The file's length in bytes.
    size: u64,
    /// The time the file last changed.
    modified: SystemTime,
}

/// What:
///  What one read of a reflog kept:
///  its first line or its whole text.
/// Why:
///  The oldest-entry questions need only the first line,
///  while the move question needs every entry,
///  so a branch read for the first question need not be read whole until the second asks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ReflogText = { kind: 'firstLine'; bytes: Buffer } | { kind: 'whole'; bytes: Buffer };
/// ```
enum ReflogText {
    /// The bytes through the first line break,
    /// as `read_plain_file_first_line` returned them.
    FirstLine(Vec<u8>),
    /// Every byte of the reflog,
    /// as `read_plain_file` returned them.
    Whole(Vec<u8>),
}

/// What:
///  One branch's remembered reflog and the stamp its file had when it was read.
/// Why:
///  A later question about the same branch during one sweep reuses the text while the stamp still matches.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type LearntReflog = { stamp: FileStamp; text: ReflogText };
/// ```
struct LearntReflog {
    /// The size and modification time the file had when `text` was read.
    stamp: FileStamp,
    /// What was kept of the file's bytes.
    text: ReflogText,
}

/// What:
///  What one sweep has learnt about the branches whose reflogs it read.
/// Why:
///  A sweep asks about the same branch repeatedly,
///  and a reflog of megabytes is read once for the length of that sweep,
///  or read again only when its size or modification time has changed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class BranchReflogs {
///   constructor(private commonDir: string) {}
///   private learnt = new Map<string, LearntReflog>();
///   madeAt(reference: string): string | undefined { ... }
/// }
/// ```
pub(crate) struct BranchReflogs<'a> {
    /// The repository's common Git directory,
    /// which holds every reflog.
    common_dir: &'a Path,
    /// The branches this sweep has read,
    /// keyed by their full reference name.
    learnt: RefCell<HashMap<String, LearntReflog>>,
}

impl<'a> BranchReflogs<'a> {
    /// What:
    ///  A reader for one sweep of `common_dir` with nothing remembered yet.
    /// Why:
    ///  The sweep hands one reader to every question it asks,
    ///  so each branch's reflog is read once while its stamp stays the same.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const reflogs = new BranchReflogs(commonDir);
    /// ```
    pub(crate) fn new(common_dir: &'a Path) -> BranchReflogs<'a> {
        return BranchReflogs {
            common_dir,
            learnt: RefCell::new(HashMap::new()),
        };
    }

    /// The path of a reference's reflog under the common Git directory.
    fn path_of(
        &self,
        reference: &str,
    ) -> PathBuf {
        return self.common_dir.join("logs").join(reference);
    }

    /// What:
    ///  The oldest line of `reference`'s reflog,
    ///  from this sweep's memory or a first-line read of the file.
    /// Why:
    ///  Both oldest-entry questions read one word from that same line,
    ///  so the stamp check and the first-line read stand in one place.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// reflogs.oldestLine('refs/heads/feature')
    /// ```
    fn oldest_line(
        &self,
        reference: &str,
    ) -> Option<Vec<u8>> {
        let path: PathBuf = self.path_of(reference);
        let Some(stamp) = stamp_of(path.as_path()) else {
            self.learnt.borrow_mut().remove(reference);
            return None;
        };
        {
            let learnt = self.learnt.borrow();
            if let Some(knowledge) = learnt.get(reference)
                && knowledge.stamp == stamp
            {
                let oldest: &[u8] = match &knowledge.text {
                    ReflogText::FirstLine(line) => line.split(is_line_end).next()?,
                    ReflogText::Whole(text) => text.split(is_line_end).next()?,
                };
                // What: `to_vec` copies the borrowed line into an owned list of bytes.
                // Why:  the borrow of the remembered reflog ends before the caller reads the word.
                return Some(oldest.to_vec());
            }
        }
        self.learnt.borrow_mut().remove(reference);
        let Ok(bytes) = read_plain_file_first_line(path.as_path(), REFLOG_LIMIT) else {
            return None;
        };
        let oldest: Vec<u8> = bytes.split(is_line_end).next()?.to_vec();
        self.learnt.borrow_mut().insert(
            reference.to_owned(),
            LearntReflog {
                stamp,
                text: ReflogText::FirstLine(bytes),
            },
        );
        return Some(oldest);
    }

    /// What:
    ///  The commit the branch named by `reference` was made at,
    ///  from the oldest line of its remembered reflog.
    /// Why:
    ///  The answer is the second field of the oldest line,
    ///  and a sweep asks it for each branch whose tip it examines.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// reflogs.madeAt('refs/heads/feature')
    /// ```
    pub(crate) fn made_at(
        &self,
        reference: &str,
    ) -> Option<String> {
        let oldest: Vec<u8> = self.oldest_line(reference)?;
        return made_at_in_line(oldest.as_slice());
    }

    /// What:
    ///  The word the branch named by `reference` was made from,
    ///  from the oldest line of its remembered reflog.
    /// Why:
    ///  A chain of start points is walked for each merge judgment,
    ///  and each question needs only the oldest line of one branch.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// reflogs.createdFrom('refs/heads/feature')
    /// ```
    pub(crate) fn created_from(
        &self,
        reference: &str,
    ) -> Option<String> {
        let oldest: Vec<u8> = self.oldest_line(reference)?;
        return created_from_in_line(oldest.as_slice());
    }

    /// What:
    ///  Whether the reflog of `reference` records a fast-forward move onto `commit`,
    ///  from its remembered whole text or a whole read of it.
    /// Why:
    ///  A record an earlier release wrote for a fast-forward onto a branch other than main must be dropped,
    ///  and the destination branch may have moved on since.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// reflogs.movedOntoByFastForward('refs/heads/older', 'dfc6c4e...')
    /// ```
    pub(crate) fn moved_onto_by_fast_forward(
        &self,
        reference: &str,
        commit: &str,
    ) -> bool {
        let path: PathBuf = self.path_of(reference);
        let Some(stamp) = stamp_of(path.as_path()) else {
            self.learnt.borrow_mut().remove(reference);
            return false;
        };
        {
            let learnt = self.learnt.borrow();
            if let Some(knowledge) = learnt.get(reference)
                && knowledge.stamp == stamp
                && let ReflogText::Whole(text) = &knowledge.text
            {
                return moved_onto_fast_forward_in_text(text.as_slice(), commit);
            }
        }
        self.learnt.borrow_mut().remove(reference);
        let Ok(text) = read_plain_file(path.as_path(), REFLOG_LIMIT) else {
            return false;
        };
        let answer: bool = moved_onto_fast_forward_in_text(text.as_slice(), commit);
        self.learnt.borrow_mut().insert(
            reference.to_owned(),
            LearntReflog {
                stamp,
                text: ReflogText::Whole(text),
            },
        );
        return answer;
    }

    /// What:
    ///  Whether the reflog of `reference` records a move onto `commit`,
    ///  from its remembered whole text or a whole read of it.
    /// Why:
    ///  The witness question reads every line,
    ///  and a sweep asks it for each landed branch beside each candidate,
    ///  so a branch already read whole is not read again while its stamp matches.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// reflogs.movedOnto('refs/heads/main', commit, mergeMove)
    /// ```
    pub(crate) fn moved_onto(
        &self,
        reference: &str,
        commit: &str,
        merge_move: Option<MergeMove<'_>>,
    ) -> bool {
        let path: PathBuf = self.path_of(reference);
        let Some(stamp) = stamp_of(path.as_path()) else {
            self.learnt.borrow_mut().remove(reference);
            return false;
        };
        {
            let learnt = self.learnt.borrow();
            if let Some(knowledge) = learnt.get(reference)
                && knowledge.stamp == stamp
                && let ReflogText::Whole(text) = &knowledge.text
            {
                return moved_onto_in_text(text.as_slice(), commit, merge_move);
            }
        }
        self.learnt.borrow_mut().remove(reference);
        let Ok(text) = read_plain_file(path.as_path(), REFLOG_LIMIT) else {
            return false;
        };
        let answer: bool = moved_onto_in_text(text.as_slice(), commit, merge_move);
        self.learnt.borrow_mut().insert(
            reference.to_owned(),
            LearntReflog {
                stamp,
                text: ReflogText::Whole(text),
            },
        );
        return answer;
    }
}

/// What:
///  The size and modification time of the plain file at `path`,
///  or nothing when it is no plain file.
/// Why:
///  A link,
///  a named pipe or a missing file has no remembered bytes,
///  and a plain file's stamp decides whether remembered bytes are still its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function stampOf(path: string): FileStamp | undefined {
///   const stat = lstatSync(path);
///   return stat.isFile() ? { size: stat.size, modified: stat.mtime } : undefined;
/// }
/// ```
fn stamp_of(path: &Path) -> Option<FileStamp> {
    let metadata: std::fs::Metadata = std::fs::symlink_metadata(path).ok()?;
    if !metadata.file_type().is_file() {
        return None;
    }
    let modified: SystemTime = metadata.modified().ok()?;
    return Some(FileStamp {
        size: metadata.len(),
        modified,
    });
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
///  Git writes the name with as many zeros as the repository's hash is wide,
///  and comparing it against the forty zeros of SHA-1 read a branch created in a SHA-256 repository as one
///  that moved onto the commit it was created at:
///  the sweep then kept every landed worktree whose tip another branch was just made at,
///  which is the state the wrapper's own `git worktree add -b` makes on every task
///  (a cross-vendor review of the landed sweep,
///  round 208).
///  Measured with Git 2.56 on a `git init --object-format=sha256` fixture on 2026-11-11:
///  it writes sixty-four zeros before a branch's first reflog line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// isNoCommit('0000000000000000000000000000000000000000000000000000000000000000') // true
/// ```
fn is_no_commit(field: &[u8]) -> bool {
    return !field.is_empty() && field.iter().all(is_zero);
}

/// Whether the byte is the zero a null object name is made of.
/// Why:
///  Named apart from the test that uses it,
///  because a closure that captures nothing is what this codebase keeps out of its calls.
fn is_zero(byte: &u8) -> bool {
    return *byte == b'0';
}

/// What:
///  The commit field of one oldest reflog line,
///  or nothing when the line has no second field.
/// Why:
///  Both oldest-entry questions read the same field from the line their reader kept.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function madeAtInLine(line: Buffer): string | undefined {
///   return line.toString('utf8').split(' ')[1];
/// }
/// ```
fn made_at_in_line(oldest: &[u8]) -> Option<String> {
    let made: &[u8] = oldest.split(is_space_byte).nth(1)?;
    return std::str::from_utf8(made).ok().map(str::to_owned);
}

/// The commit the branch named by `reference` was made at,
/// read from the oldest entry of its own reflog,
/// or nothing when this repository keeps no reflog for it.
/// Why:
///  Every reflog line begins with the commit the reference named before the entry and the one it names after it,
///  and the oldest line of a branch's reflog is the entry the branch was made in:
///  `git worktree add -b` writes it as surely as `git branch` does.
///  The line is read as bytes because a branch name's bytes are the person's,
///  and its two commit fields are hexadecimal whatever they hold.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// branchMadeAt(commonDir, 'refs/heads/feature') // 'dfc6c4e...' | undefined
/// ```
#[cfg(test)]
pub(crate) fn branch_made_at(
    common_dir: &Path,
    reference: &str,
) -> Option<String> {
    return BranchReflogs::new(common_dir).made_at(reference);
}

/// What Git writes in a branch's first reflog line before the name it was made from.
const CREATED_FROM: &[u8] = b"\tbranch: Created from ";

/// What:
///  The word one oldest reflog line names after `CREATED_FROM`,
///  or nothing.
/// Why:
///  A skipped line or a line without those words names no start point,
///  and both the cached and uncached answers search the same line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function createdFromInLine(line: Buffer): string | undefined {
///   const at = line.indexOf(CREATED_FROM);
///   return at < 0 ? undefined : line.subarray(at + CREATED_FROM.length).toString('utf8');
/// }
/// ```
fn created_from_in_line(oldest: &[u8]) -> Option<String> {
    // What: `windows(n)` walks every run of `n` bytes, and `position` finds where the first equal run starts.
    // Why:  the words follow the person's name and time, whose length varies.
    let at: usize = oldest
        .windows(CREATED_FROM.len())
        .position(is_created_from)?;
    let word: &[u8] = oldest.get(at + CREATED_FROM.len()..)?;
    // What: `from_utf8` views bytes as text, `ok` turns a failure into "nothing", `to_owned` copies it.
    // Why:  the caller keeps the name after the reflog's bytes are gone.
    return std::str::from_utf8(word).ok().map(str::to_owned);
}

/// The word the branch named by `reference` was made from,
/// as the first line of its own reflog spells it,
/// or nothing when no line says so.
/// Why:
///  Git records the start point of `git branch`,
/// `git switch -c` and `git worktree add -b` there,
///  as the person typed it:
///  a branch's name,
/// `HEAD` or a commit's name.
///  Only a first line says it,
///  so a reflog whose first line expired answers nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// branchCreatedFrom(commonDir, 'refs/heads/feature') // 'integration' | undefined
/// ```
#[cfg(test)]
pub(crate) fn branch_created_from(
    common_dir: &Path,
    reference: &str,
) -> Option<String> {
    return BranchReflogs::new(common_dir).created_from(reference);
}

/// Whether these bytes are the words before a start point.
/// Why:
///  Named apart from the search that uses it,
///  as `is_line_end` is.
fn is_created_from(window: &[u8]) -> bool {
    return window == CREATED_FROM;
}

/// Whether the byte ends a line of a reflog.
/// Why:
///  Named apart from the split that uses it,
///  because a closure that captures nothing is what this codebase keeps out of its calls.
fn is_line_end(byte: &u8) -> bool {
    return *byte == b'\n';
}

/// The two commits one reflog line moves between,
/// the one it moved from and the one it moved to,
/// or nothing when the line holds no such pair.
/// Why:
///  Every line begins with those two fields as hexadecimal,
///  and the rest of it is the person's name and words,
///  which this reads no part of.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// movedBetween(line) // [old, next] | undefined
/// ```
fn moved_between(line: &[u8]) -> Option<(&[u8], &[u8])> {
    let after_old: usize = line.iter().position(is_space_byte)?;
    let rest: &[u8] = line.get(after_old + 1..)?;
    let after_next: usize = rest.iter().position(is_space_byte)?;
    return Some((line.get(..after_old)?, rest.get(..after_next)?));
}

/// Whether a branch's own reflog records a move onto `commit` from another commit,
/// which is a commit some branch already held when this one took it.
/// Why:
///  A commit a branch creates is the new value of its own reflog line,
///  and a commit it merely moved onto is the new value of a line the same way:
///  Git records what a reference held,
///  never where a commit came from.
///  The one difference it does record is a branch's first line,
///  which names no commit as the value before it,
///  so a branch created at a commit proves nothing about who made that commit,
///  whatever width that repository's null object name has (`is_no_commit`).
///  A repository that keeps no reflog for the branch answers nothing,
///  and the caller then treats the branch as it did before this question existed.
///  The merge's own move is removed from the answer
///  because a fast-forward writes one line in the branch it ran in,
///  which would otherwise read as a witness against the branch it landed
///  (`MergeMove`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// branchMovedOnto(commonDir, 'refs/heads/main', 'dfc6c4e...', undefined) // true when main's own reflog moved there
/// ```
#[cfg(test)]
pub(crate) fn branch_moved_onto(
    common_dir: &Path,
    reference: &str,
    commit: &str,
    merge_move: Option<MergeMove<'_>>,
) -> bool {
    return BranchReflogs::new(common_dir).moved_onto(reference, commit, merge_move);
}

/// What:
///  Whether any line of this reflog text records a move onto `commit` that is not the merge's own move.
/// Why:
///  The witness question reads every line of the text,
///  and both the remembered and freshly read answers scan the same bytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function movedOntoInText(text: Buffer, commit: string, mergeMove?: MergeMove): boolean;
/// ```
/// What:
///  Whether any line of this reflog text records a fast-forward merge onto `commit`.
/// Why:
///  The reflog message says whether the branch was fast-forwarded or took a merge commit of its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function movedOntoFastForwardInText(text: Buffer, commit: string): boolean;
/// ```
fn moved_onto_fast_forward_in_text(
    text: &[u8],
    commit: &str,
) -> bool {
    let wanted: &[u8] = commit.as_bytes();
    for line in text.split(is_line_end) {
        let Some((old, next)) = moved_between(line) else {
            continue;
        };
        if next != wanted || old == next || is_no_commit(old) {
            continue;
        }
        let message: &[u8] = match line.iter().position(|byte| return *byte == b'\t') {
            Some(at) => match line.get(at + 1..) {
                Some(rest) => rest,
                None => continue,
            },
            None => continue,
        };
        let words: &[u8] = b": Fast-forward";
        if message
            .windows(words.len())
            .any(|window| return window == words)
        {
            return true;
        }
    }
    return false;
}

fn moved_onto_in_text(
    text: &[u8],
    commit: &str,
    merge_move: Option<MergeMove<'_>>,
) -> bool {
    let wanted: &[u8] = commit.as_bytes();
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
        return true;
    }
    return false;
}

/// The controls of this reader stay out of the release executable.
#[cfg(test)]
#[path = "worktree_branch_reflog_tests.rs"]
mod tests;
