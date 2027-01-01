//! What:
//!  The nested Git repositories a clean's own dry run says it would delete.
//! Why:
//!  A clean that deletes ignored files is allowed to run by the owner's decision of 2026-11-10,
//!  but a second `-f` also removes a whole nested repository:
//!  its own history,
//!  its uncommitted files and every ignored file inside it.
//!  The outer worktree reports that repository as one ignored directory,
//!  so nothing it or the person can see says the work inside it is about to go.
//!  Git's typed dry run names every path it would remove (`msg_would_remove` in `builtin/clean.c`),
//!  and the repositories are the directories below those paths that hold a `.git` entry:
//!  the path Git names is sometimes the repository itself and sometimes a directory that holds it.
//!  Git writes a trailing slash on a directory it names at the top level and none on one it names from inside
//!  a directory that survives (`remove_dirs` prints both shapes),
//!  so the name alone says nothing and each one is read as a directory:
//!  a name that is a file holds no repository below it.
//!
//!  Git's one-force answer is no list of the same repositories.
//!  At one force the directory walk skips a nested repository itself (`DIR_SKIP_NESTED_GIT`),
//!  without a word,
//!  and `msg_would_skip_git_dir` reaches the answer only for a repository inside a directory that answer
//!  already lists,
//!  so a repository below an untracked directory was deleted unsaved while that reading named nothing.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // nestedRepositoriesTheCleanDeletes(['Would remove cache/'], root)
//! //   === ['cache/nested']  when cache/nested/.git exists
//! ```

// What:
//  Whether one byte of a dry run's answer ends a line.
// Why:
//   The answer names one item per line,
//  and a named function keeps that pass free of a closure that captures nothing.
//
// The answer is the shared one: `is_line_feed_byte`.
use crate::waits_logs_names_and_checksums_used_everywhere::answering_the_byte_questions_a_scan_of_git_output_asks::the_bytes_that_separate_lines_paths_and_words::is_line_feed_byte;

/// `read_plain_file` reads a repository's `HEAD` to this bound.
use crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::plain_file::read_plain_file;
/// The answer Git gave one dry run,
///  and what a failed one means.
use crate::running_the_real_git_program::the_decisions_records_and_answer_of_one_git_step::the_output_a_captured_query_gives::MetadataOutput;
/// `plain_components` reads a Git-printed relative path as the plain names below the worktree it must be.
use crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_names::plain_components;
/// `OsStr`/`OsString` are operating-system text of raw bytes.
use std::ffi::{
    OsStr,
    OsString,
};
/// `OsStrExt` gives `OsStr::from_bytes`,
/// because a path is bytes and not text.
use std::os::unix::ffi::OsStrExt;
/// `Path`/`PathBuf` are borrowed/owned filesystem paths.
use std::path::{
    Path,
    PathBuf,
};

/// How many bytes of a repository's `HEAD` this reads:
/// a ref line,
/// or one object name,
/// and nothing else.
/// Why:
///   The file is read to decide whether a directory is a bare repository,
///  and a bound keeps a `HEAD` that grew past anything Git writes from being read whole
///  (`read_plain_file` opens without blocking and reads to this bound).
const HEAD_LIMIT: u64 = 4096;

/// The words Git writes before a path its dry run would remove (`msg_would_remove` in `builtin/clean.c`).
pub const WOULD_REMOVE: &[u8] = b"Would remove ";

/// What:
///  The lines of a `git clean --dry-run` answer,
///  each as Git printed it,
///  or why Git gave none.
/// Why:
///  A dry run prints one item per line and nothing at all when it would remove nothing,
///  and a clean Git refuses says nothing either,
///  so a failure is an error and never "nothing to delete".
///  Two failures are told apart:
///  Git ran and refused the clean,
///  which deletes nothing and is Git's own answer to the person,
///  and a read that ended without an exit status,
///  which says nothing about what Git would delete and therefore stops the command.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function dryRunLinesFromAnswer(answer, what: string): Buffer[]; // throws
/// ```
pub fn dry_run_lines_from_answer(
    answer: &MetadataOutput,
    what: &str,
) -> Result<Vec<Vec<u8>>, String> {
    if !answer.success {
        // A child ended by a signal reports no exit status: it never said what it does, so its silence is not an
        //  answer about the clean and nothing may be judged from it.
        if answer.code.is_none() {
            return Err(format!(
                "Git never answered {what}: the read ended without an exit status, so the clean was not judged"
            ));
        }
        let detail: String = String::from_utf8_lossy(&answer.stderr)
            .lines()
            .next()
            .unwrap_or_default()
            .trim()
            .to_string();
        return Err(format!("Git could not read {what}: {detail}"));
    }
    let mut lines: Vec<Vec<u8>> = Vec::<Vec<u8>>::new();
    for line in answer.stdout.split(is_line_feed_byte) {
        // A dry run that would delete nothing prints nothing, and a line of whitespace alone names no path.
        if line.iter().all(is_ascii_whitespace) {
            continue;
        }
        lines.push(line.to_vec());
    }
    return Ok(lines);
}

/// What:
///  The paths a dry run prints for the entries it would remove,
///  each without its prefix and its trailing slash.
/// Why:
///   Git prints `Would remove <path>`,
///  and a path it cannot print as text is C-quoted,
///  so the quoted form is decoded before anything reads the name as a path.
///  Git writes the trailing slash of a directory it names at the top level and leaves it off one it names from
///  inside a directory that survives,
///  so both spellings are read and the caller decides which one is a directory:
///  a name that is a file holds no repository below it.
///  Every other line names nothing:
///  Git also prints `Would refuse to remove current working directory`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function removedPathsFromDryRun(lines: Buffer[]): Buffer[];
/// ```
pub fn removed_paths_from_dry_run(lines: &[Vec<u8>]) -> Vec<Vec<u8>> {
    let mut removed: Vec<Vec<u8>> = Vec::<Vec<u8>>::new();
    for line in lines {
        let Some(printed) = line.strip_prefix(WOULD_REMOVE) else {
            continue;
        };
        let Some(path) = unquoted(printed) else {
            continue;
        };
        let name: &[u8] = path.strip_suffix(b"/").unwrap_or(path.as_slice());
        if name.is_empty() {
            continue;
        }
        removed.push(name.to_vec());
    }
    return removed;
}

/// What:
///  Every nested repository a typed clean would delete,
///  as its path below the worktree root,
///  with no repository that another path already holds.
///  `&Path` borrows the worktree top level and the directory the clean was typed in,
///  which is the directory Git printed those paths from.
/// Why:
///   A second `-f` removes each of these whole,
///  with its history and its uncommitted files,
///  and only a look inside the paths Git names finds them,
///  because Git names the directory it removes and not the repository inside it.
///  A clean typed below the top prints its names from there (`Would remove ./inner`),
///  so a reader that resolved every name from the top found nothing and Git deleted the repository unsaved.
///  A path that leaves the worktree or is not a plain relative path names nothing this policy may look inside,
///  and a path reached through a symbolic link is removed as the link alone,
///  so neither is one a repository is found below.
///  A directory the wrapper cannot read is a failure and never a guess:
///  what it holds was not seen.
///  Only the outermost of two repositories is returned,
///  because moving a repository takes everything inside it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function nestedRepositoriesTheCleanDeletes(deleted: Buffer[], worktreeRoot: string, printedIn: string): Buffer[]; // throws
/// ```
pub fn nested_repositories_the_clean_deletes(
    deleted_lines: &[Vec<u8>],
    worktree_root: &Path,
    printed_in: &Path,
) -> Result<Vec<Vec<u8>>, String> {
    let mut found: Vec<(Vec<u8>, Vec<OsString>)> = Vec::<(Vec<u8>, Vec<OsString>)>::new();
    for path in removed_paths_from_dry_run(deleted_lines) {
        // What: the name as components below the worktree top.
        // Why: Git prints it relative to the directory the clean runs in, which is not the top below the top.
        let Some(names) = names_below_the_top(printed_in, worktree_root, path.as_slice()) else {
            continue;
        };
        // Every component of the removed path must be a directory of its own: a file holds nothing below it, and a
        //  link is removed as a link.
        if directory_beneath(worktree_root, names.as_slice()).is_none() {
            continue;
        }
        for nested in repositories_beneath(worktree_root, names.as_slice())? {
            found.push((joined_names(nested.as_slice()), nested));
        }
    }
    // The shortest path first, so an ancestor is always kept before anything it holds.
    found.sort_by_key(fewest_components_first);
    let mut outermost: Vec<(Vec<u8>, Vec<OsString>)> = Vec::<(Vec<u8>, Vec<OsString>)>::new();
    for (path, names) in found {
        if !is_at_or_below_another(names.as_slice(), outermost.as_slice()) {
            outermost.push((path, names));
        }
    }
    let mut paths: Vec<Vec<u8>> = Vec::<Vec<u8>>::new();
    for (path, _names) in outermost {
        paths.push(path);
    }
    return Ok(paths);
}

/// What:
///  Every directory at or below `start` that holds a `.git` entry,
///  as its components below the worktree root.
/// Why:
///  A nested repository is a directory with a `.git` entry of its own,
///  whether that entry is a directory or a file,
///  and moving the outermost one takes every repository inside it,
///  so the walk opens no directory below one.
///  It opens no symbolic link either:
///  a link is removed as the link,
/// so nothing behind it is deleted.
///  A directory that went away between Git's answer and this look holds nothing,
///  and a directory the wrapper cannot open is a failure naming that directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function repositoriesBeneath(root: string, start: string[]): string[][]; // throws
/// ```
///
/// The route's preflight asks it of a main checkout before its first write,
/// to decline a source whose copy the fill's clean would leave unproven
/// (`add_source_the_restore_cannot_prove.rs`).
pub(crate) fn repositories_beneath(
    worktree_root: &Path,
    start: &[OsString],
) -> Result<Vec<Vec<OsString>>, String> {
    let mut found: Vec<Vec<OsString>> = Vec::<Vec<OsString>>::new();
    let mut start_path: PathBuf = worktree_root.to_path_buf();
    for name in start {
        start_path.push(name);
    }
    let mut pending: Vec<(PathBuf, Vec<OsString>)> = vec![(start_path, start.to_vec())];
    while let Some((directory, names)) = pending.pop() {
        // `.git` is read as the entry itself, so a file (a worktree's or a submodule's) counts as much as a directory,
        //  and a bare repository, which has no `.git` entry at all, is read by the three entries Git itself asks for.
        if std::fs::symlink_metadata(directory.join(".git")).is_ok()
            || is_bare_repository(&directory)
        {
            found.push(names);
            continue;
        }
        let listing: std::fs::ReadDir = match std::fs::read_dir(directory.as_path()) {
            Ok(listed) => listed,
            // The path went away after Git named it, and a path that is not there holds nothing.
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => continue,
            Err(error) => return Err(cannot_look_inside(names.as_slice(), &error)),
        };
        for listed in listing {
            // A directory entry the system could not read is one that is gone, and a gone entry holds nothing.
            let Ok(entry) = listed else {
                continue;
            };
            // The entry's own type, never the target of a link: a link to a directory is not walked.
            let Ok(kind) = entry.file_type() else {
                continue;
            };
            if !kind.is_dir() {
                continue;
            }
            let mut child: Vec<OsString> = names.clone();
            child.push(entry.file_name());
            pending.push((directory.join(entry.file_name()), child));
        }
    }
    return Ok(found);
}

/// What:
///  Whether a directory is a bare repository:
///  a `HEAD` that names a ref or an object,
///  and `objects` and `refs` directories beside it.
/// Why:
///  A bare repository has no `.git` entry of its own,
///  so the one shape the walk knew found none,
///  and `git clean -ffdX` deletes every object and ref it holds.
///  These are the three entries `is_git_directory` asks about (`setup.c`),
///  and `HEAD` is read as a file whose first bytes are `ref: ` or a hexadecimal object name,
///  which is the test Git makes there (`validate_headref`):
///  a plain directory that happens to hold a file named `HEAD` is no repository
///  and is not named to the person as one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isBareRepository(directory: string): boolean;
/// ```
fn is_bare_repository(directory: &Path) -> bool {
    if !directory.join("objects").is_dir() || !directory.join("refs").is_dir() {
        return false;
    }
    let Ok(head) = read_plain_file(directory.join("HEAD").as_path(), HEAD_LIMIT) else {
        return false;
    };
    if head.starts_with(b"ref: ") {
        return true;
    }
    if !matches!(head.len(), 40 | 64) {
        return false;
    }
    for byte in head {
        if !byte.is_ascii_hexdigit() {
            return false;
        }
    }
    return true;
}

/// What:
///  The sentence for a removed directory the wrapper could not open,
///  naming it and what the system said.
/// Why:
///  What the directory holds was not seen,
///  so a repository inside it may be about to be deleted unsaved,
///  and the person is told which path stopped the clean.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const cannotLookInside = (names: string[], error: Error) => `... ${names.join('/')} ... (${error}) ...`;
/// ```
fn cannot_look_inside(
    names: &[OsString],
    error: &std::io::Error,
) -> String {
    return format!(
        "Git named `{}` among what the clean would delete, and the wrapper could not look inside it for the Git \
         repositories it holds ({error}), so the clean was not judged.",
        String::from_utf8_lossy(joined_names(names).as_slice())
    );
}

/// What:
///  One printed or walked path's components as the bytes Git prints for that path.
/// Why:
///  A path below a worktree is its components separated by `/`,
///  which is exactly what every answer and every notice names,
///  and the components themselves may hold bytes that are not UTF-8.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// (names: string[]) => Buffer.concat(names.map((n, i) => Buffer.concat([i ? Buffer.from('/') : Buffer.alloc(0), n])));
/// ```
fn joined_names(names: &[OsString]) -> Vec<u8> {
    let mut bytes: Vec<u8> = Vec::<u8>::new();
    for (index, name) in names.iter().enumerate() {
        if index > 0 {
            bytes.push(b'/');
        }
        bytes.extend_from_slice(name.as_bytes());
    }
    return bytes;
}

/// What:
///  How many components a path has,
///  which orders a list by how deep each path is.
///  `&(Vec<u8>, Vec<OsString>)` borrows one candidate and its components.
/// Why:
///   The deepest path is the one inside another,
///  so the shortest first is what makes one pass of the list enough.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// (entry: [Buffer, string[]]) => entry[1].length;
/// ```
fn fewest_components_first(entry: &(Vec<u8>, Vec<OsString>)) -> usize {
    return entry.1.len();
}

/// What:
///  Whether one list of components names a path at or below a path already kept.
/// Why:
///   A path already kept holds everything below it,
///  so a second move of a path inside it would fail on a directory that is no longer there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// (names: string[], kept: [Buffer, string[]][]) => kept.some(([, known]) => names.startsWith(known));
/// ```
fn is_at_or_below_another(
    names: &[OsString],
    kept: &[(Vec<u8>, Vec<OsString>)],
) -> bool {
    for (_path, known) in kept {
        if names.starts_with(known.as_slice()) {
            return true;
        }
    }
    return false;
}

/// What:
///  The directory `names` reaches below `root`,
///  or nothing when one component is not a directory or is reached through a link.
/// Why:
///   A symbolic link is removed as the link itself and never descended into,
///  so a repository behind one is not deleted with it;
///  checking each component as it is walked answers that without following any of them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function directoryBeneath(root: string, names: string[]): string | undefined;
/// ```
fn directory_beneath(
    root: &Path,
    names: &[OsString],
) -> Option<PathBuf> {
    let mut current: PathBuf = root.to_path_buf();
    for name in names {
        current.push(name);
        let metadata: std::fs::Metadata = std::fs::symlink_metadata(current.as_path()).ok()?;
        if !metadata.is_dir() {
            return None;
        }
    }
    return Some(current);
}

/// What:
///  A name a dry run printed,
///  as its components below the worktree top,
///  or nothing when it names no plain path below that top.
///  `&[u8]` borrows the name exactly as Git printed it.
/// Why:
///   Git prints the paths it removes relative to the directory the clean runs in,
///  so a clean typed in `sub` prints `./inner` for `sub/inner`,
///  and a reader that resolved that name from the top found no directory and no repository inside it.
///  This resolves it the way a shell would,
///  then refuses a name that leaves the worktree,
///  reaches the directory the clean runs in,
///  or holds `.` or `..` on the way.
///  An absolute name replaces the directory it is joined to and so leaves the worktree too,
///  which is why it is joined and stripped rather than read as components of its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function namesBelowTheTop(printedIn: string, top: string, printed: Buffer): string[] | undefined;
/// ```
fn names_below_the_top(
    printed_in: &Path,
    worktree_root: &Path,
    printed: &[u8],
) -> Option<Vec<OsString>> {
    let mut absolute: PathBuf = printed_in.to_path_buf();
    absolute.push(Path::new(OsStr::from_bytes(printed)));
    // `.strip_prefix` is `Ok(rest)` when the name stays below the top.
    let relative: &Path = absolute.strip_prefix(worktree_root).ok()?;
    // `.ok()` turns the refusal of `.` or `..` into nothing, which names no directory to look inside.
    let names: Vec<OsString> = plain_components(relative).ok()?;
    // Git refuses to remove the directory the clean runs in (`Refusing to remove current working directory`),
    //  so a name that reaches it deletes nothing.
    let run_directory: Vec<OsString> =
        plain_components(printed_in.strip_prefix(worktree_root).ok()?).ok()?;
    if names == run_directory {
        return None;
    }
    return Some(names);
}

/// What:
///  A name Git printed,
///  decoded when Git had to quote it.
/// Why:
///   Git wraps a name it cannot print as text in `"` and escapes it (`quote.c`,
/// `quote_c_style`),
///  with `\a`,
///  `\b`,
///  `\f`,
///  `\n`,
///  `\r`,
///  `\t`,
///  `\v`,
///  `\\`,
///  `\"` and `\ooo` for every other byte;
///  reading the quoted form as the name itself would find no repository there,
///  and a repository whose name needs quoting would be deleted unsaved.
///  A quoted form this cannot read is nothing,
///  never a guess.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function unquoted(printed: Buffer): Buffer | undefined;
/// ```
fn unquoted(printed: &[u8]) -> Option<Vec<u8>> {
    if !printed.starts_with(b"\"") {
        return Some(printed.to_vec());
    }
    let inner: &[u8] = printed.get(1..)?;
    let (last, body) = inner.split_last()?;
    if *last != b'"' {
        return None;
    }
    let mut bytes: Vec<u8> = Vec::<u8>::with_capacity(body.len());
    let mut index: usize = 0;
    while index < body.len() {
        let byte: u8 = body[index];
        index += 1;
        if byte != b'\\' {
            bytes.push(byte);
            continue;
        }
        let escape: u8 = *body.get(index)?;
        index += 1;
        let decoded: u8 = match escape {
            b'a' => 0x07,
            b'b' => 0x08,
            b'f' => 0x0c,
            b'n' => b'\n',
            b'r' => b'\r',
            b't' => b'\t',
            b'v' => 0x0b,
            b'\\' => b'\\',
            b'"' => b'"',
            b'0'..=b'3' => {
                let second: u8 = *body.get(index)?;
                let third: u8 = *body.get(index + 1)?;
                index += 2;
                if !second.is_ascii_digit()
                    || !third.is_ascii_digit()
                    || second > b'7'
                    || third > b'7'
                {
                    return None;
                }
                (escape - b'0') * 64 + (second - b'0') * 8 + (third - b'0')
            }
            _ => return None,
        };
        bytes.push(decoded);
    }
    return Some(bytes);
}

/// What:
///  Whether one byte of the answer is whitespace.
/// Why:
///   A dry run that would do nothing prints nothing,
///  and a line of whitespace alone names no path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// (byte: number) => /\s/.test(String.fromCharCode(byte))
/// ```
fn is_ascii_whitespace(byte: &u8) -> bool {
    return byte.is_ascii_whitespace();
}

/// The two readings,
/// their quoting and the shapes Git removes.
#[cfg(test)]
#[path = "command_clean_nested_repositories_tests.rs"]
mod tests;
