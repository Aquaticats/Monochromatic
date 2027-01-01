//! Read the lockfiles of the verification base for the roots a comparison needs.
//!
//! A reader that can list the base revision's lockfiles names every crate root it holds.
//! A comparison then trusts versions any lockfile at the base held,
//! even when only one crate folder was named.
//! The reader supplies an answer for each root in order.
//! Both kinds of install and an update use the same distinction between an absent lockfile and an unreadable one.
//! A lockfile the batch answered `missing` for is proved absent by one `git ls-tree` over every such path,
//! so a group of roots the base does not hold costs one child instead of two per root;
//! a path that question did not settle keeps the individual reader's answer.

/// What:
/// `use std::collections::BTreeSet;` imports a set of unique values kept in sorted order:
/// it answers whether a value is in it,
/// and holds no value twice.
/// The siblings are `HashSet`,
/// which is unordered and cheaper for a huge set,
/// and `Vec`,
/// which is a list that may hold one value twice.
/// Why:
/// The names one `git ls-tree` prints are compared with the paths that call was given,
/// and a lookup by value is what that comparison needs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const held = new Set<string>();
/// ```
use std::collections::BTreeSet;
/// Borrow the checkout path at construction and keep an owned path for later Git calls.
use std::path::{
    Path,
    PathBuf,
};
/// Start one Git process for a group of requests.
use std::process::Command;
/// Use the same time limit for a Git call in either reading mode.
use std::time::Duration;

/// Use the same paths and interpretation of lockfile contents as the individual reader.
use super::{
    LockBaseRead,
    crate_root_spelled_for_a_person,
    git_lock_reader_within,
    lockfile_path_for_git,
    lockfile_text,
};
/// Run the batch within its deadline and retain the command for a diagnostic.
use crate::bounded_run::{
    Bound,
    rerun_text,
};
/// What:
/// `use crate::bounded_run_progress::output_within_until_no_sign_of_work;` imports the run that ends a working Git read only on no work or its ceiling.
/// Why:
/// The group lockfile reads use the shared quiet window and ceiling.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { outputWithinUntilNoSignOfWork } from './bounded-run-progress.ts';
/// ```
use crate::bounded_run_progress::output_within_until_no_sign_of_work;
/// Give a failed group read the usual Cargo shadow warning prefix.
use crate::constants::WARNING_LEAD;

/// A comparison can ask for all pending roots once without requiring its caller to own a Git checkout.
/// A callback that reads one root at a time works as before.
pub trait ReadBaseLockfiles {
    /// Return each answer in input order,
    /// including missing and unreadable lockfiles.
    fn read_lockfiles(
        &self,
        roots: &[&str],
    ) -> Vec<LockBaseRead>;

    /// Return every crate root whose lockfile the base revision holds,
    /// or nothing when this reader answers only for the roots its caller names.
    /// Why:
    /// the trusted base is every lockfile at that revision,
    /// so a reader that can list them lets a comparison check named folders without losing versions other locks hold.
    fn all_lockfile_roots(&self) -> Result<Option<Vec<String>>, String> {
        return Ok(None);
    }
}

/// Adapt a callback for one root to the interface for reading a group.
impl<F: Fn(&str) -> LockBaseRead> ReadBaseLockfiles for F {
    /// Call the reader once per root in the order supplied.
    fn read_lockfiles(
        &self,
        roots: &[&str],
    ) -> Vec<LockBaseRead> {
        return roots.iter().copied().map(self).collect();
    }
}

/// Keep the decisions about which roots to verify outside the Git reader.
pub(crate) fn git_lockfiles_at(
    root: &Path,
    commit: &str,
) -> Box<dyn ReadBaseLockfiles> {
    return git_lockfiles_within(
        root,
        commit,
        Duration::from_secs(crate::git_refs::GIT_CALL_SECONDS),
    );
}

/// Share the real deadline path with the stalled-child control.
pub(super) fn git_lockfiles_within(
    root: &Path,
    commit: &str,
    limit: Duration,
) -> Box<dyn ReadBaseLockfiles> {
    return Box::new(GitLockfiles {
        root: root.to_path_buf(),
        commit: commit.to_string(),
        limit,
    });
}

/// One resolved base per comparison.
/// Running Git on this thread keeps the active
/// transaction's process containment and the original rerun command in scope.
struct GitLockfiles {
    /// Run Git here so that paths starting with `./` refer to this checkout.
    root: PathBuf,
    /// Read every path at this resolved revision.
    commit: String,
    /// Quiet window of each Git invocation even when a group needs individual reads.
    limit: Duration,
}

/// Read a group with `git cat-file` when the requests fit its NUL-delimited protocol.
impl ReadBaseLockfiles for GitLockfiles {
    /// List every `Cargo.lock` path of the base commit with one `git ls-tree -r`.
    /// Why:
    /// the paths are relative to the catalog root,
    /// so one walk names the catalog root's lockfile and every lockfile below it.
    fn all_lockfile_roots(&self) -> Result<Option<Vec<String>>, String> {
        return super::git_base_lockfile_roots::all_lockfile_roots_at(
            &self.root,
            &self.commit,
            self.limit,
        )
        .map(Some);
    }

    /// Keep replies in root order,
    /// and settle every `missing` reply with one `git ls-tree`,
    /// or with the individual reader's own answer when that question did not settle it.
    fn read_lockfiles(
        &self,
        roots: &[&str],
    ) -> Vec<LockBaseRead> {
        if roots.is_empty() {
            return Vec::new();
        }
        let single = git_lock_reader_within(&self.root, &self.commit, self.limit);
        if roots.len() == 1 || roots.iter().any(contains_nul) {
            return single.read_lockfiles(roots);
        }
        let mut requests: Vec<String> = Vec::with_capacity(roots.len());
        let mut input: Vec<u8> = Vec::new();
        for root in roots {
            let object: String = format!("{}:./{}", self.commit, lockfile_path_for_git(root));
            input.extend_from_slice(object.as_bytes());
            input.push(0);
            requests.push(object);
        }
        let mut command = Command::new("git");
        command
            .args([
                "cat-file",
                "--batch=%(objecttype) %(objectsize)",
                "--buffer",
                "-Z",
            ])
            .current_dir(&self.root);
        let bound = Bound {
            limit: Duration::from_secs(crate::git_refs::GIT_CALL_CEILING_SECONDS),
            what: format!(
                "`git cat-file --batch` (cargo-shadow reads {} lockfiles at the verification base {})",
                roots.len(),
                self.commit
            ),
            rerun: rerun_text(),
        };
        let output = match output_within_until_no_sign_of_work(
            &mut command,
            Some(&input),
            &bound,
            self.limit,
        ) {
            Ok(done) if done.status.success() => done,
            // Older Git can reject the NUL protocol. The established reader also
            // handles a process that exited after printing only part of a reply.
            Ok(_) => return single.read_lockfiles(roots),
            Err(error) => {
                eprintln!(
                    "{WARNING_LEAD}the lockfiles of the verification base could not be read together at {}: {error}. No lockfile is treated as absent. The affected crate roots are listed in the comparison.",
                    self.commit
                );
                return vec![LockBaseRead::Unreadable; roots.len()];
            }
        };
        let Some(replies) = parse_replies(&requests, &output.stdout) else {
            // A shifted or partial answer must never stand in for another root.
            return single.read_lockfiles(roots);
        };
        // What:     `missing` collects the positions the batch answered `missing` for: the roots whose lockfile
        //           the commit may hold and may not.
        // Why:      A `missing` reply is proved absent by a `git ls-tree` that prints no such name,
        //           and every one of those questions is asked in a single call below.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const missing: number[] = replies.flatMap((r, i) => (r.kind === 'missing' ? [i] : []));
        // ```
        let mut answers: Vec<LockBaseRead> = Vec::with_capacity(roots.len());
        let mut missing: Vec<usize> = Vec::new();
        for (position, reply) in replies.iter().enumerate() {
            match reply {
                // `*bytes` reads through the borrow this loop takes of each reply, so the reader is handed the
                // lockfile's bytes and not a borrow of a borrow.
                Reply::Blob(bytes) => answers.push(lockfile_text(*bytes)),
                Reply::Missing => {
                    // `LockBaseRead::Unreadable`: the answer a root keeps when the batch proved nothing about it.
                    answers.push(LockBaseRead::Unreadable);
                    // `.push(position)` records which root that was, so the question below can settle it.
                    missing.push(position);
                }
            }
        }
        if !missing.is_empty() {
            // What:     `paths` is each unanswered root's lockfile path, as both readers spell it for Git.
            // Why:      One `git ls-tree` takes them all, so the question costs one child whatever the group's size.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const paths = missing.map((i) => lockfilePathForGit(roots[i]));
            // ```
            let mut paths: Vec<String> = Vec::with_capacity(missing.len());
            for position in &missing {
                paths.push(lockfile_path_for_git(roots[*position]));
            }
            let held: Option<BTreeSet<String>> =
                lockfiles_the_base_holds(&self.root, &self.commit, &paths, self.limit);
            for position in missing {
                // What:     `proven_absent` is true when the call answered and did not list this path, which is the
                //           one proof of absence; a call that did not answer proves nothing.
                // Why:      Only that answer may widen the check to every version of the lockfile.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const provenAbsent = held !== undefined && !held.has(paths[i]);
                // ```
                let path: String = lockfile_path_for_git(roots[position]);
                let proven_absent: bool = match &held {
                    Some(names) => !names.contains(&path),
                    None => false,
                };
                if proven_absent {
                    // `LockBaseRead::Absent`: the base is readable and holds no lockfile for that crate root.
                    answers[position] = LockBaseRead::Absent;
                    continue;
                }
                // Everything the question did not settle keeps the individual reader's own answer and its own
                // line, so an unreadable commit or an object that could not be read is answered as before.
                answers[position] = single(roots[position]);
            }
        }
        return answers;
    }
}

/// NUL cannot be part of a Git path.
/// Never let one input add another request.
fn contains_nul(root: &&str) -> bool {
    return root.as_bytes().contains(&0);
}

/// A payload can itself contain NUL bytes or a sequence resembling another header.
enum Reply<'a> {
    /// The exact number of bytes promised in a blob header.
    Blob(/** The payload borrows bytes from the complete Git reply. */ &'a [u8]),
    /// Git echoed this particular request followed by the missing marker.
    Missing,
}

/// Validate the entire stream before anyone can use even its first lockfile.
/// Git reports a header terminated by NUL,
/// then the advertised bytes and one NUL
/// for a blob.
/// A missing object has only a header.
/// See git-cat-file(1),
/// batch output.
fn parse_replies<'a>(
    requests: &[String],
    mut remaining: &'a [u8],
) -> Option<Vec<Reply<'a>>> {
    let mut replies: Vec<Reply<'a>> = Vec::with_capacity(requests.len());
    for request in requests {
        let end: usize = remaining.iter().position(is_nul)?;
        let (header, tail) = remaining.split_at(end);
        remaining = tail.strip_prefix(b"\0")?;
        if header.strip_suffix(b" missing") == Some(request.as_bytes()) {
            replies.push(Reply::Missing);
            continue;
        }
        let digits: &[u8] = header.strip_prefix(b"blob ")?;
        if !digits.iter().all(u8::is_ascii_digit) {
            return None;
        }
        let size: usize = std::str::from_utf8(digits).ok()?.parse().ok()?;
        let (bytes, rest) = remaining.split_at_checked(size)?;
        remaining = rest.strip_prefix(b"\0")?;
        replies.push(Reply::Blob(bytes));
    }
    if !remaining.is_empty() {
        return None;
    }
    return Some(replies);
}

/// What:
///     `fn lockfiles_the_base_holds(root, commit, paths, limit) -> Option<BTreeSet<String>>` asks one
///     `git ls-tree` which of these lockfile paths the commit holds,
///     and answers the names it printed;
///     `None` means the question itself did not answer.
///     The sibling a reader might expect is one `git ls-tree` per path,
///     which is the two-child cost per root this call replaces.
/// Why:
///     `git cat-file --batch` answers `missing` both for a path the commit does not hold and for an object it
///     cannot read,
///     and a successful `git ls-tree` that prints no name for a path is the one proof of absence;
///     one call takes every path a batch could not settle,
///     whatever the group's size.
/// Gotcha:
///     A path this call did not print is an absence or an object that could not be read,
///     and this function cannot tell them apart:
///     the caller keeps the individual reader's answer for every such path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function lockfilesTheBaseHolds(root: string, commit: string, paths: string[], limit: number): Set<string> | undefined
/// ```
fn lockfiles_the_base_holds(
    root: &Path,
    commit: &str,
    paths: &[String],
    limit: Duration,
) -> Option<BTreeSet<String>> {
    // `Command::new("git")` is one Git process; `.arg(...)` adds one argument to it.
    let mut command: Command = Command::new("git");
    // Lockfiles are literal repository paths, including paths containing pathspec punctuation.
    command.env("GIT_LITERAL_PATHSPECS", "1");
    command.args(["ls-tree", "--name-only", "-z", commit, "--"]);
    for path in paths {
        command.arg(path);
    }
    command.current_dir(root);
    // What:     `Bound { limit, what, rerun }` is the deadline one call gets, the words a person needs when it
    //           outlives that deadline, and the command that runs it again.
    // Why:      Nothing in this tool may wait forever, and a stop here must answer nothing rather than an absence.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const bound = { limit, what: `git ls-tree ${commit}`, rerun: rerunText() };
    // ```
    let bound: Bound = Bound {
        limit: Duration::from_secs(crate::git_refs::GIT_CALL_CEILING_SECONDS),
        what: format!(
            "`git ls-tree {commit} -- {} lockfiles` (cargo-shadow asks which lockfiles of the verification base a batch could not read)",
            paths.len()
        ),
        rerun: rerun_text(),
    };
    // `output_within_until_no_sign_of_work(...)`: runs the command under that ceiling and quiet window and answers what it wrote, or why it did not end.
    let listed = match output_within_until_no_sign_of_work(&mut command, None, &bound, limit) {
        Ok(done) if done.status.success() => done,
        // A call that ended any other way, or stopped at its bound, proved nothing.
        Ok(_) => return None,
        Err(_) => return None,
    };
    // What:     `listed.stdout.split(|byte| *byte == 0)` walks the output one NUL-terminated name at a time,
    //           which is the shape `-z` prints.
    // Why:      A path may hold a newline, so the NUL is the only separator a name can be read by.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const names = new Set(Buffer.from(out).toString().split('\0').filter((n) => n !== ''));
    // ```
    let mut held: BTreeSet<String> = BTreeSet::new();
    for name in listed.stdout.split(is_nul) {
        if name.is_empty() {
            continue;
        }
        // `String::from_utf8_lossy(...)`: reads the bytes as text, replacing a byte that is not text.
        let name_text: String = String::from_utf8_lossy(name).into_owned();
        // What:     `asked` says whether this printed name is one of the paths this call was given.
        // Why:      A name nobody asked about means this answer is spelled for another folder, so it proves
        //           nothing about any of these paths; answering nothing leaves every one of them to the
        //           individual reader, which is the answer this call must never widen past.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const asked = paths.includes(name);
        // if (!asked) return undefined;
        // ```
        let mut asked: bool = false;
        for path in paths {
            if path == &name_text {
                asked = true;
            }
        }
        if !asked {
            return None;
        }
        held.insert(name_text);
    }
    // `Some(held)` wraps the names in the present case of `Option`; `None` above already means "no answer".
    return Some(held);
}

/// Only headers are delimited.
/// Payloads are counted.
fn is_nul(byte: &u8) -> bool {
    return *byte == 0;
}

/// Collect every failed root before declining the entire comparison.
/// Uses every root the reader lists for the base revision,
/// or the named roots when a callback reader cannot list the base.
/// No part of a partial baseline may select registry versions or authorize a lockfile write.
pub(crate) fn base_lockfile_texts(
    reader: &dyn ReadBaseLockfiles,
    roots: &[&str],
) -> Result<Vec<String>, String> {
    let listed: Vec<String> = match reader.all_lockfile_roots()? {
        Some(found) => found,
        None => roots.iter().copied().map(str::to_string).collect(),
    };
    let selected: Vec<&str> = listed.iter().map(String::as_str).collect();
    let answers: Vec<LockBaseRead> = reader.read_lockfiles(&selected);
    if answers.len() != selected.len() {
        return Err(format!(
            "cargo-shadow: the verification base gave {} lockfile answers for {} crate roots, so no versions were checked. Run the command again with a reader that answers every root once in order.",
            answers.len(),
            selected.len()
        ));
    }
    let mut texts: Vec<String> = Vec::with_capacity(selected.len());
    let mut unreadable: Vec<String> = Vec::new();
    for (root, answer) in selected.iter().zip(answers) {
        match answer {
            LockBaseRead::Text(text) => texts.push(text),
            LockBaseRead::Absent => texts.push(String::new()),
            LockBaseRead::Unreadable => unreadable.push(format!(
                "cargo-shadow: the lockfile of the verification base could not be read for the crate root {}, so no version new since the base was checked against the release-age and trust policy; the warning above says what happened to that read",
                crate_root_spelled_for_a_person(root)
            )),
        }
    }
    if !unreadable.is_empty() {
        return Err(unreadable.join("\n"));
    }
    return Ok(texts);
}

/// Check framing and reject partial replies or an unexpected answer count.
#[cfg(test)]
#[path = "git_base_lockfiles_tests.rs"]
mod git_base_lockfiles_tests;

/// What:
///     `#[cfg(test)] #[path = "git_base_lockfiles_absent_roots_tests.rs"] mod
///     git_base_lockfiles_absent_roots_tests;` declares the controls of a group whose crate roots the base
///     commit does not hold:
///     every one of them is an absence,
///     and the whole group costs one Git process.
/// Why:
///     The absence of a lockfile at the base is the state a crate added since the base is in,
///     and it is the only answer the group could not prove without a read per root.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // git-base-lockfiles-absent-roots.unit.test.ts, beside the group reader
/// ```
#[cfg(test)]
#[path = "git_base_lockfiles_absent_roots_tests.rs"]
mod git_base_lockfiles_absent_roots_tests;
