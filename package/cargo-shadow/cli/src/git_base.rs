//! What:
//! Reads the lockfiles of a base revision with `git`,
//! for the frozen install under `trustLockfile`.
//! Why:
//! The base is the pushed range's previous commit or a pull request's base (`doc/decision/rust-dependency-catalog.md`,
//! amended by the owner on 2026-10-29).
//! CI names it in the environment variable below;
//! without it the base is `HEAD`,
//! so a developer's uncommitted lockfile changes are the ones checked.
//! The old TypeScript `rust:verify` took the same revision as `--base`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // git-base.ts
//! export async function createGitBaseLockReader({ root, base }): Promise<(crateDir: string) => string>
//! ```
//! The choice of the base,
//! and the `git` calls it needs,
//! live in `git_base_resolution.rs`;
//! this file keeps what the choice answers with and the reads of one commit.

/// What:
/// `use crate::bounded_run_progress::ProgressWait;` imports the watcher that says when a Git process tree has shown no sign of work.
/// Why:
/// `git check-ignore` shares the quiet window of the other Git calls (issue 6555).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ProgressWait } from './bounded-run-progress.ts';
/// ```
use crate::bounded_run_progress::ProgressWait;
/// What:
/// `use std::path::Path;` imports `Path`
/// so this file can name them unqualified.
/// Why:
/// `Path` is the borrowed view of a file path (sibling:
/// `PathBuf`,
/// the owned one);
/// the repository root is lent to the functions.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Path } from 'std/path';
/// ```
use std::path::Path;
/// What:
/// `use std::process::Command;` imports the process builder.
/// Why:
/// `Command` describes the Git call that reads one lockfile and the one that answers whether a path is ignored.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawn } from 'node:child_process';
/// ```
use std::process::{
    Command,
    ExitStatus,
    Output,
};
/// Imports the length of time a Git call may take.
use std::time::{
    Duration,
    Instant,
};

/// Imports the bound and the failure kinds of the bounded child run that the Git reads here go through.
use crate::bounded_run::{
    Bound,
    RunError,
};
/// What:
/// `use crate::bounded_run_progress::output_within_until_no_sign_of_work;` imports the run that ends a working Git read only on no work or its ceiling.
/// Why:
/// The lockfile reads use the shared quiet window and ceiling.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { outputWithinUntilNoSignOfWork } from './bounded-run-progress.ts';
/// ```
use crate::bounded_run_progress::output_within_until_no_sign_of_work;
/// What:
/// `use crate::constants::{CATALOG_ROOT_CRATE_DIR, LOCKFILE_NAME, WARNING_LEAD};` imports the crate dir of the catalog
/// root,
/// the lockfile name every crate root carries,
/// and the text every warning this crate prints begins with.
/// Why:
/// The reader looks for that file in each root,
/// the line it prints when Git does not answer begins with that lead,
/// and the catalog root's crate dir names that folder in both of its path answers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { CATALOG_ROOT_CRATE_DIR, LOCKFILE_NAME, WARNING_LEAD } from 'crate/constants';
/// ```
use crate::constants::{
    CATALOG_ROOT_CRATE_DIR,
    LOCKFILE_NAME,
    WARNING_LEAD,
};
/// What:
/// `use crate::git_refs::NativeEnvironment;` imports the description of where the user configuration lives and whether the environment forbids reading the files.
/// Why:
/// Tests pass a disposable one;
/// the shadow passes the process's own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { NativeEnvironment } from 'crate/git_refs';
/// ```
use crate::git_refs::NativeEnvironment;

/// Which system configuration file the selected Git reads (split out of the git base module).
pub(crate) use crate::git_system_config_lookup::system_config_of_git;

/// How the base is chosen,
/// by the repository's files and then by `git` (split out of the git base module).
pub use crate::git_base_resolution::resolve_trust_base_with;

/// The bounded `git` call that the configuration lookup goes through (split out of the git base module).
pub(crate) use crate::git_base_resolution::run_git;

/// The environment variable that names the base revision.
pub const BASE_VARIABLE: &str = "CARGO_SHADOW_TRUST_BASE";

/// Lists every lockfile path a base revision holds (split out of the git base module).
#[path = "git_base_lockfile_roots.rs"]
mod git_base_lockfile_roots;
/// The group of base lockfiles a comparison needs,
/// after filtering remembered passes.
#[path = "git_base_lockfiles.rs"]
mod git_base_lockfiles;
/// Expose the reader contract to callers that provide their own verification base.
pub use git_base_lockfiles::ReadBaseLockfiles;
/// Share the Git reader and the check for a complete set of answers within Cargo shadow.
pub(crate) use git_base_lockfiles::{
    base_lockfile_texts,
    git_lockfiles_at,
};

/// The base used when the variable is absent or empty.
pub const DEFAULT_BASE: &str = "HEAD";

/// How a trust base was chosen and what it resolved to.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TrustBase {
    /// How the base is spelled (`CARGO_SHADOW_TRUST_BASE`,
    /// `@{upstream}`,
    /// `origin/main`,
    /// `HEAD`).
    pub spelling: String,
    /// The commit it names,
    /// or why it names none.
    pub commit: Result<String, String>,
    /// How many Git processes were started to choose it (none when the files answered).
    pub git_starts: u32,
}

/// What:
/// `pub fn not_a_commit_message(base: &str) -> String` is the text that says a base names no commit.
/// Why:
/// Git and the file reader report the same failure,
/// so they use the same words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const notACommitMessage = (base: string): string => `The verification base ${JSON.stringify(base)} is not a commit...`;
/// ```
pub fn not_a_commit_message(base: &str) -> String {
    // Macro `format!`: builds or prints text (or a list) from a template.
    return format!(
        "The verification base {base:?} is not a commit in this repository.\nSet {BASE_VARIABLE} to a revision that exists locally (in CI, fetch it first), or leave it unset to compare with the upstream branch (HEAD in CI)."
    );
}

/// What:
/// `pub fn resolve_trust_base(root, in_ci, explicit) -> TrustBase` chooses the revision whose lockfiles count as trusted,
/// reading the running process's environment.
/// Why:
/// The shadow calls this;
/// the tests call `resolve_trust_base_with` with a disposable environment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function resolveTrustBase(root: string, inCi: boolean, explicit?: string): TrustBase
/// ```
pub fn resolve_trust_base(
    root: &Path,
    in_ci: bool,
    explicit: Option<&str>,
) -> TrustBase {
    // Borrow `&NativeEnvironment`: lends the value without copying or giving it away.
    return resolve_trust_base_with(root, in_ci, explicit, &NativeEnvironment::from_process());
}

/// What:
/// `fn lockfile_path_for_git(crate_dir: &str) -> String` is how one crate root's lockfile is spelled for `git`:
/// the lockfile's own name when the crate root is the catalog root,
/// and `{crate_dir}/{LOCKFILE_NAME}` when it is a folder below it.
/// Why:
/// Both Git calls run in the catalog root,
/// and each reads the path it is given from that folder (`gitrevisions(7)`,
/// `git-ls-tree(1)`),
/// so a path with a separator in front of the catalog root's own lockfile names a file outside the repository,
/// which `git ls-tree` refuses.
/// Gotcha:
/// Discovery and the shim both pass `.` for the catalog root.
/// An empty relative path also names that folder.
/// Each spelling yields `Cargo.lock` for `git ls-tree`,
/// and the caller adds the working directory prefix once for `git show`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const lockfilePathForGit = (crateDir: string): string => crateDir === '' || crateDir === '.' ? LOCKFILE_NAME : `${crateDir}/${LOCKFILE_NAME}`;
/// ```
fn lockfile_path_for_git(crate_dir: &str) -> String {
    // `.is_empty()`: says whether the text holds no characters at all.
    if crate_dir.is_empty() || crate_dir == CATALOG_ROOT_CRATE_DIR {
        // `.to_string()`: copies the borrowed name into an owned `String`, because the caller gets one.
        return LOCKFILE_NAME.to_string();
    }
    // Macro `format!`: builds a `String` from a template.
    return format!("{crate_dir}/{LOCKFILE_NAME}");
}

/// Preserve the single reader's final newline and treatment of non-UTF-8 bytes.
fn lockfile_text(bytes: &[u8]) -> LockBaseRead {
    return LockBaseRead::Text(format!("{}\n", String::from_utf8_lossy(bytes)));
}

/// What:
/// `pub(crate) fn crate_root_spelled_for_a_person(crate_dir: &str) -> &str` is how one crate root is named in a line a person reads:
/// `.` when the crate root is the catalog root,
/// and the crate dir itself when it is a folder below it.
/// Why:
/// An empty relative path also names the catalog root.
/// Printing it as given would name no folder at all
/// (`AGENTS.md` rule `DGT`).
/// The two lines that print a crate root beside an unreadable base take this one spelling,
/// so they keep one text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const crateRootSpelledForAPerson = (crateDir: string): string => crateDir === '' || crateDir === '.' ? '.' : crateDir;
/// ```
pub(crate) fn crate_root_spelled_for_a_person(crate_dir: &str) -> &str {
    // `.is_empty()`: says whether the text holds no characters at all.
    if crate_dir.is_empty() || crate_dir == CATALOG_ROOT_CRATE_DIR {
        // What: `.` is the folder that holds `.git` and `rust-catalog.toml`, which is the crate root of this layout.
        // Why: a person can open that folder, where an empty place names nothing.
        return CATALOG_ROOT_CRATE_DIR;
    }
    return crate_dir;
}

/// What:
/// `enum LockBaseRead` is what a read of one crate root's lockfile at the verification base answered:
/// the lockfile's own text,
/// no lockfile there,
/// or a read that did not answer.
/// Why:
/// `git show <commit>:<path>` ends with the same status for a path the commit does not hold and for a commit it cannot read,
/// so a bare text cannot tell a lockfile the base does not hold from one the base could not be read for.
/// Checked as an absent lockfile,
/// a read that failed makes every version in the lockfile count as new since the base,
/// which refuses a build whose own package never changed (issue 6555,
/// `doc/troubleshooting/cargo-shadow-base-lockfile-read-times-out.md`).
/// The siblings a reader might expect are `Option<String>`,
/// which has a present case and an absent one and no third,
/// and `Result<String, String>`,
/// which has a text or a failure and no absence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type LockBaseRead = { kind: 'text'; text: string } | { kind: 'absent' } | { kind: 'unreadable' }
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum LockBaseRead {
    /// The base holds this lockfile,
    /// and this is its text as `git` printed it,
    /// with the final newline the read appends.
    Text(
        /// The lockfile's text.
        String,
    ),
    /// The base holds no lockfile for that crate root,
    /// which is what a crate added since the base is.
    /// Two reads establish it,
    /// and nothing else may:
    /// a `git ls-tree` that succeeds and prints no such path,
    /// whether it is asked about one path or,
    /// for a whole group at once,
    /// about every path a `git cat-file --batch` answered `missing` for;
    /// and the group reader asks that one question in one call.
    /// Every version in the lockfile then counts as new since the base and the check widens to all of them.
    Absent,
    /// The read did not answer:
    /// a `git show` that ended any other way,
    /// a `git show` that stopped at its bound,
    /// or the `git ls-tree` asked behind either of those,
    /// which showed the base holds the path and ended any other way itself,
    /// or stopped at its bound.
    /// A `git show` that ended any other way for a path the base does not hold is `Absent`:
    /// the `git ls-tree` behind it succeeds and prints nothing.
    /// So whether the base holds a lockfile there is unknown,
    /// and the line beside the read says what happened to it.
    /// The versions new since the base are then not judged:
    /// a cargo command runs under the shim with `--locked` added,
    /// and `cargo-shadow install` and `cargo-shadow update` end `1`.
    /// The owner chose that answer for a stop in either call on 2026-12-11
    /// (`doc/decision/owner-answers-of-2026-12-11-wrapper-and-shadow-review.md`,
    /// "Read the base lockfile only when Git can answer").
    Unreadable,
}

/// What:
/// `pub fn git_lock_reader_at(root, commit) -> LockReader` reads one crate root's lockfile at a commit,
/// and answers which of the three states it found (see `LockBaseRead`).
/// Both Git calls it makes read the lockfile's path from the folder they run in:
/// the catalog root.
/// So a catalog root below the top of the worktree still reads a lockfile the base holds,
/// and both `.` and an empty crate dir name the root's own lockfile without a directory prefix
/// (see `lockfile_path_for_git`).
/// Why:
/// The base is resolved once,
/// so every read names the same commit.
/// Both Git calls it makes wait for work under the shipped quiet window and ceiling,
/// and `git_lock_reader_within` is the same reader with that quiet window named by its caller.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function gitLockReaderAt(root: string, commit: string): (crateDir: string) => LockBaseRead
/// ```
pub fn git_lock_reader_at(
    root: &Path,
    commit: &str,
) -> Box<dyn Fn(&str) -> LockBaseRead> {
    // What: `Duration::from_secs(GIT_CALL_SECONDS)` is the bound of one Git call, as a length of time.
    // Why: production keeps the one number every Git call of this tool may take.
    let limit: Duration = Duration::from_secs(crate::git_refs::GIT_CALL_SECONDS);
    return git_lock_reader_within(root, commit, limit);
}

/// What:
/// `pub(crate) fn git_lock_reader_within(root, commit, limit) -> LockReader` is the reader of `git_lock_reader_at` with the quiet window of both of
/// its Git calls named by its caller,
/// and the shipped ceiling above it.
/// Why:
/// A stop in either of the two calls makes the whole read `Unreadable`,
/// and this reader can establish an absence only through the `git ls-tree` behind a `git show` that did not answer:
/// it does so by succeeding and printing nothing.
/// A control of either answer has to reach that bound,
/// and the shipped bound is a minute no test may wait,
/// so the bound travels as an argument while production passes the shipped number and keeps its behaviour.
/// This is the shape `is_git_ignored` and `is_git_ignored_with` already have for the bound of a `git check-ignore`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function gitLockReaderWithin(root: string, commit: string, limit: number): (crateDir: string) => LockBaseRead
/// ```
#[cfg_attr(
    dylint_lib = "monochromatic_lint_closure",
    expect(
        avoidable_closure,
        reason = "the returned reader keeps the repository root and the commit after this function returns"
    )
)]
pub(crate) fn git_lock_reader_within(
    root: &Path,
    commit: &str,
    limit: Duration,
) -> Box<dyn Fn(&str) -> LockBaseRead> {
    let root_path = root.to_path_buf();
    // `.to_string()`/`.to_owned()`: copies the text into a new owned `String`.
    // Typed binding: `commit_text: String`.
    let commit_text: String = commit.to_string();
    // Constructor `Box::new(`: an empty owned collection or a boxed value.
    return Box::new(move |crate_dir: &str| -> LockBaseRead {
        // Typed binding: `path: String`.
        let path: String = lockfile_path_for_git(crate_dir);
        // Typed binding: `object: String`.
        // Macro `format!`: builds or prints text (or a list) from a template.
        // What:     `./` before the path makes `git show` read that path from the folder the call runs in, which is the catalog root, instead of from the top of the tree.
        // Why:      The `git ls-tree` behind a read that did not answer is given this same path and reads it from that folder, so both calls must name one lockfile.
        let object: String = format!("{commit_text}:./{path}");
        // `let mut`: a binding that may change.
        // Typed binding: `command: Command`.
        let mut command: Command = Command::new("git");
        // Borrow `&object`: lends the value without copying or giving it away.
        command.args(["show", &object]).current_dir(&root_path);
        // Typed binding: `bound: Bound`.
        let bound: Bound = Bound {
            // What:     `limit` is the ceiling duration, and the reader's `limit` is the quiet window.
            // Why:      a working read is waited for until its ceiling, and only a read showing no work for the quiet window ends.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // // TS has one type for this: T[] / Set / Map / number
            // ```
            limit: Duration::from_secs(crate::git_refs::GIT_CALL_CEILING_SECONDS),
            // Macro `format!`: builds or prints text (or a list) from a template.
            what: format!(
                "`git show {object}` (cargo-shadow reads the lockfile of the verification base)"
            ),
            // `.to_string()`/`.to_owned()`: copies the text into a new owned `String`.
            rerun: crate::bounded_run::rerun_text(),
        };
        // `None`: the present or the absent value of an `Option`.
        // `match`: picks the arm whose pattern fits the value.
        // Borrow `&mut command`: lends the value without copying or giving it away.
        return match output_within_until_no_sign_of_work(&mut command, None, &bound, limit) {
            Ok(shown) if shown.status.success() => {
                // `LockBaseRead::Text(...)`: the variant that carries the lockfile's own text.
                lockfile_text(&shown.stdout)
            }
            Ok(shown) => {
                // Typed binding: `what_the_read_did: String`.
                // Macro `format!`: builds or prints text (or a list) from a template.
                let what_the_read_did: String = format!(
                    "`git show {object}` (cargo-shadow reads the lockfile of the verification base) ended with {} and said `{}`",
                    how_it_ended(&shown.status),
                    last_line_of(&shown.stderr)
                );
                // Borrow `&root_path`: lends the value without copying or giving it away.
                base_lock_without_an_answer(
                    &root_path,
                    &commit_text,
                    &path,
                    &object,
                    &what_the_read_did,
                    limit,
                )
            }
            // Every other failure of the read, a stop at its bound included,
            // asks the question below before it answers:
            // a stop is not an absence unless the base is shown to hold no such lockfile.
            Err(error) => {
                // `.to_string()`/`.to_owned()`: copies the text into a new owned `String`.
                // Typed binding: `what_the_read_did: String`.
                let what_the_read_did: String = error.to_string();
                // Borrow `&root_path`: lends the value without copying or giving it away.
                base_lock_without_an_answer(
                    &root_path,
                    &commit_text,
                    &path,
                    &object,
                    &what_the_read_did,
                    limit,
                )
            }
        };
    });
}

/// What:
/// `fn base_lock_without_an_answer(root, commit, path, object, what_the_read_did, limit) -> LockBaseRead` decides what a `git show` that did
/// not answer means for one lockfile,
/// by asking `git ls-tree` whether the base holds that path at all.
/// Why:
/// A `git show` that stopped at its bound arrives here as surely as one that ended nonzero:
/// neither can say whether the base holds the path,
/// and the owner chose this same answer for both stops on 2026-12-11
/// (`doc/decision/owner-answers-of-2026-12-11-wrapper-and-shadow-review.md`,
/// "Read the base lockfile only when Git can answer").
/// The bound of that question is the caller's,
/// so a control can stop it without waiting out the minute the shipped bound is.
/// A stopped question is answered here as `Unreadable`,
/// and never as an absence.
/// The `git show` this question stands behind names the lockfile as `<commit>:./<path>`,
/// which Git reads from the folder the call runs in:
/// the catalog root.
/// `git ls-tree <commit> -- <path>` reads the path from that same folder,
/// so both calls name one lockfile.
/// `git show <commit>:<path>` ends with status 128 both for a path the commit does not hold and for a commit it cannot read,
/// so its own ending cannot say which of the two happened (measured on this host with git 2.56.1,
/// 2026-12-07).
/// `git ls-tree <commit> -- <path>` can:
/// it ends with status 0 and prints nothing when the commit is readable and holds no such path,
/// prints one line when it holds one,
/// and ends with status 128 when the commit cannot be read.
/// A path the commit does not hold is an absent lockfile and leaves no line,
/// because a crate root added since the base is not a failure;
/// anything else is a read that did not answer,
/// and saying so is the whole point:
/// it must never pass for an absence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function baseLockWithoutAnAnswer(root: string, commit: string, path: string, object: string, whatTheReadDid: string, limit: Duration): LockBaseRead
/// ```
fn base_lock_without_an_answer(
    root: &Path,
    commit: &str,
    path: &str,
    object: &str,
    what_the_read_did: &str,
    limit: Duration,
) -> LockBaseRead {
    // `let mut`: a binding that may change.
    // Typed binding: `command: Command`.
    let mut command: Command = Command::new("git");
    // Borrow `&path`: lends the value without copying or giving it away.
    command
        .args(["ls-tree", commit, "--", path])
        .current_dir(root);
    // Typed binding: `bound: Bound`.
    let bound: Bound = Bound {
        // What: `limit` is the ceiling duration, and the caller's `limit` is the quiet window.
        // Why: the follow-up question is judged as the first call was: a working read waits, a silent one ends.
        limit: Duration::from_secs(crate::git_refs::GIT_CALL_CEILING_SECONDS),
        // Macro `format!`: builds or prints text (or a list) from a template.
        what: format!(
            "`git ls-tree {commit} -- {path}` (cargo-shadow asks whether the verification base holds that lockfile)"
        ),
        rerun: crate::bounded_run::rerun_text(),
    };
    // Typed binding: `asked: Result<Output, RunError>`.
    let asked: Result<Output, RunError> =
        output_within_until_no_sign_of_work(&mut command, None, &bound, limit);
    // Typed binding: `holds_it: String`.
    let holds_it: String = match asked {
        // `Ok(...)`: builds the success or the failure variant of a `Result`.
        Ok(listed) if listed.status.success() && listed.stdout.is_empty() => {
            // `LockBaseRead::Absent`: the commit is readable and holds no lockfile for that crate root.
            return LockBaseRead::Absent;
        }
        // Borrow `&listed`: lends the value without copying or giving it away.
        Ok(listed) if listed.status.success() => "the base holds that lockfile".to_string(),
        Ok(listed) => {
            // Macro `format!`: builds or prints text (or a list) from a template.
            format!(
                "`git ls-tree {commit} -- {path}` ended with {} and said `{}`, so whether the base holds that lockfile is unknown",
                how_it_ended(&listed.status),
                last_line_of(&listed.stderr)
            )
        }
        Err(error) => {
            // Macro `format!`: builds or prints text (or a list) from a template.
            format!("{error}, so whether the base holds that lockfile is unknown")
        }
    };
    // Macro `eprintln!`: builds or prints text (or a list) from a template.
    eprintln!(
        "{WARNING_LEAD}the lockfile of the verification base could not be read for `{object}`: {what_the_read_did}; {holds_it}; the lockfile is not treated as absent at the base, so the versions new since the base cannot be told"
    );
    // `LockBaseRead::Unreadable`: the variant that says the base's answer is unknown and that a line beside the read said why.
    return LockBaseRead::Unreadable;
}

/// What:
/// `fn how_it_ended(status) -> String` spells a child's ending as `status 128`,
/// or as the signal that ended it when it has no status.
/// Why:
/// The line a person reads names the number Git ended with,
/// and the standard library's own spelling of that is two sentences with a colon.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const howItEnded = (status: ExitStatus): string => status.code === undefined ? 'no status, because a signal ended it' : `status ${status.code}`
/// ```
fn how_it_ended(status: &ExitStatus) -> String {
    // `match`: picks the arm whose pattern fits the value.
    return match status.code() {
        // `Some(...)`: the present variant of an `Option`, here the number a program exited with.
        Some(number) => format!("status {number}"),
        // `None`: the present or the absent value of an `Option`.
        None => "no status, because a signal ended it".to_string(),
    };
}

/// What:
/// `fn last_line_of(bytes) -> String` is the last line of a child's standard error that is not blank,
/// trimmed,
/// or `nothing` when it wrote none.
/// Why:
/// Git prints its own reason last,
/// and the lines before it are its own progress or advice,
/// so the last one is what the warning must carry.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const lastLineOf = (bytes: Uint8Array): string => { const lines = new TextDecoder().decode(bytes).split('\n').map((line) => line.trim()).filter((line) => line !== ''); return lines.length === 0 ? 'nothing' : lines[lines.length - 1]; }
/// ```
fn last_line_of(bytes: &[u8]) -> String {
    // `.into_owned()`: turns the borrowed-or-owned text of a lossy conversion into an owned `String`.
    let text: String = String::from_utf8_lossy(bytes).into_owned();
    // `let mut`: a binding that may change.
    // Typed binding: `last: Option<&str>`.
    let mut last: Option<&str> = None;
    for line in text.lines() {
        // `.trim()`: drops the spaces and newlines at both ends of the line.
        let trimmed: &str = line.trim();
        if !trimmed.is_empty() {
            last = Some(trimmed);
        }
    }
    // `match`: picks the arm whose pattern fits the value.
    return match last {
        Some(found) => found.to_string(),
        None => "nothing".to_string(),
    };
}

/// What:
/// `pub fn check_ignore_stop(relative: &str, limit: Duration) -> String` words the line a `git check-ignore` that ran past its
/// bound leaves:
/// the call and the path it was asked about,
/// the bound it was given,
/// and what the caller did instead.
/// Why:
/// This stop used to be silent,
/// so a run of the tool could not say that a crate's answer came from a question Git never answered.
/// The words are this call's own rather than `RunError::TimedOut`'s,
/// because that text asks for the command to be run again,
/// and this read leaves nothing half-done and gains nothing by being repeated.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const checkIgnoreStop = (relative: string, limit: number): string =>
///   `\`git check-ignore --quiet -- ${JSON.stringify(relative)}\` (cargo-shadow asks it whether a crate directory is git-ignored) did not finish within ${limit} ms; ` +
///   'it and every process it started were stopped. This read changes no file. The crate is treated as not ignored, so every version locked in it is checked against the catalog policy';
/// ```
pub(crate) fn check_ignore_stop(
    relative: &str,
    limit: Duration,
    detail: &str,
) -> String {
    // Macro `format!`: builds a `String` from a template.
    return format!(
        "`git check-ignore --quiet -- {relative:?}` (cargo-shadow asks it whether a crate directory is git-ignored) did not finish within {limit:?}: {detail}; it and every process it started were stopped. This read changes no file. The crate is treated as not ignored, so every version locked in it is checked against the catalog policy"
    );
}

/// What:
/// `pub fn is_git_ignored(root: &Path, relative: &str) -> bool` says whether git ignores a path of the repository at `root`
/// (`git check-ignore`,
/// exit status 0).
/// Why:
/// A crate in a directory that git ignores (a gate's disposable build context under `node_modules`,
/// a scratch copy) is not a lockfile of the repository:
/// there is no committed lockfile to compare with,
/// so every locked version would count as newly locked and be held to the trust policy of versions that nobody added.
/// Only a clear "ignored" answer counts;
/// any other answer (not ignored,
/// no repository,
/// a failure,
/// a timeout) leaves the crate under the catalog's policy,
/// so a crate that is merely new is still checked.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function isGitIgnored(root: string, relative: string): boolean
/// ```
pub fn is_git_ignored(
    root: &Path,
    relative: &str,
) -> bool {
    // What: `Path::new("git")` is the program Git is started as, taken from `PATH` as every other call here takes it.
    // Why: production starts the `git` the user's shell would, which on this host is the repository's wrapper.
    let program: &Path = Path::new("git");
    // What: `Duration::from_secs(GIT_CALL_SECONDS)` is the quiet window of one Git call, as a length of time.
    // Why: this read is one of the calls that window covers, and one number serves every one of them.
    let limit: Duration = Duration::from_secs(crate::git_refs::GIT_CALL_SECONDS);
    return is_git_ignored_with(root, relative, program, limit);
}

/// What:
/// `pub(crate) fn is_git_ignored_with(root, relative, program, limit) -> bool` is the same question asked of a named program under a
/// given bound.
/// Why:
/// The program and the bound are arguments so a test can drive a stop without waiting a minute,
/// while production keeps the one spelling `git` and the shipped bound.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isGitIgnoredWith(root: string, relative: string, program: string, limit: Duration): boolean
/// ```
pub(crate) fn is_git_ignored_with(
    root: &Path,
    relative: &str,
    program: &Path,
    limit: Duration,
) -> bool {
    // A plain child with a deadline, not a contained run: the question only reads, it writes nothing that needs a scope to stop, and
    // it must not start a scope (or take a fault meant for the first contained run) on every invocation of the shadow.
    let mut child = match Command::new(program)
        .args(["check-ignore", "--quiet", "--", relative])
        .current_dir(root)
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn()
    {
        Ok(started) => started,
        Err(_) => return false,
    };
    // What: `ceiling_deadline` is the moment the call must be finished by in all, and `progress` judges the quiet window before it.
    // Why: a working call is waited for past `limit` until the ceiling, and only a call showing no work for `limit` ends early.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const ceiling = Date.now() + GIT_CALL_CEILING_SECONDS * 1000;
    // const progress = new ProgressWait(child.pid, limitMs);
    // ```
    let ceiling: Duration = Duration::from_secs(crate::git_refs::GIT_CALL_CEILING_SECONDS);
    let ceiling_deadline: Instant = Instant::now() + ceiling;
    let mut progress: ProgressWait = ProgressWait::start(child.id(), limit);
    loop {
        match child.try_wait() {
            Ok(Some(status)) => return status.code() == Some(0),
            Ok(None) => {}
            Err(_) => return false,
        }
        let now: Instant = Instant::now();
        let stopped: Option<(Duration, String)> = if let Some(detail) = progress.quiet_stop(now) {
            Some((limit, detail))
        } else if now >= ceiling_deadline {
            Some((ceiling, progress.ceiling_detail(now, ceiling)))
        } else {
            None
        };
        if let Some((shown, detail)) = stopped {
            let _ = child.kill();
            let _ = child.wait();
            // Macro `eprintln!`: writes one line to standard error, which is the log this crate already writes.
            // Why: this stop used to leave no trace at all, so nobody reading a run could tell that Git never answered.
            eprintln!(
                "{WARNING_LEAD}{}",
                check_ignore_stop(relative, shown, &detail)
            );
            return false;
        }
        std::thread::sleep(Duration::from_millis(2));
    }
}

/// What:
/// `pub fn explicit_base_from_environment() -> Option<String>` is the base named by `CARGO_SHADOW_TRUST_BASE`,
/// when it is set
/// and not blank.
/// Why:
/// CI sets it to the pushed range's previous commit or the pull request's base;
/// it wins over every default.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const explicitBaseFromEnvironment = (): string | undefined => process.env.CARGO_SHADOW_TRUST_BASE?.trim() || undefined;
/// ```
pub fn explicit_base_from_environment() -> Option<String> {
    // What:     `match value { pattern => result, ... }` runs the arm whose pattern fits the value and binds the parts the pattern names. The compiler checks that every case is covered.
    // Why:      It separates the success and failure (or present and absent) cases explicitly, with no fall-through.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // switch (kind) { case "a": ...; case "b": ...; }  // or a type-narrowing if/else
    // ```
    return match std::env::var(BASE_VARIABLE) {
        // `Ok(...)`: builds the success or the failure variant of a `Result`.
        // `Some`: the present or the absent value of an `Option`.
        // `.to_string()`/`.to_owned()`: copies the text into a new owned `String`.
        Ok(found) if !found.trim().is_empty() => Some(found.trim().to_string()),
        // `None`: the present or the absent value of an `Option`.
        _ => None,
    };
}

/// What:
/// `#[cfg(test)] mod git_base_tests;` declares the tests in `src/git_base_tests.rs`;
/// the attribute compiles it only for test builds (a TS test file that production code never imports).
/// Why:
/// Its header says:
/// "The unit tests of the choice of the trust base,
/// against real throwaway git repositories."
/// so the behavior of `git_base` is pinned where a change shows up as a red test.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // git_base_tests.test.ts, run by the test runner only
/// ```
/// `#[path]` keeps its file beside this one and named for what it holds,
/// so each module declares its own controls and the crate root's list stays a list of subjects.
#[cfg(test)]
#[path = "git_base_tests.rs"]
mod git_base_tests;
