//! Read the lockfiles for exactly the roots that still need verification.
//!
//! The reader supplies an answer for each root in order.
//! Both kinds of install and
//! an update use the same distinction between an absent lockfile and an unreadable one.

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
    output_within,
    rerun_text,
};
/// Give a failed group read the usual Cargo shadow warning prefix.
use crate::constants::WARNING_LEAD;

/// A comparison can ask for all pending roots once without requiring its caller to
/// own a Git checkout.
/// A callback that reads one root at a time works as before.
pub trait ReadBaseLockfiles {
    /// Return each answer in input order,
    /// including missing and unreadable lockfiles.
    fn read_lockfiles(
        &self,
        roots: &[&str],
    ) -> Vec<LockBaseRead>;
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
    /// Bound each Git invocation even when a group needs individual reads.
    limit: Duration,
}

/// Read a group with `git cat-file` when the requests fit its NUL-delimited protocol.
impl ReadBaseLockfiles for GitLockfiles {
    /// Keep replies in root order and confirm missing objects with the individual reader.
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
            limit: self.limit,
            what: format!(
                "`git cat-file --batch` (cargo-shadow reads {} lockfiles at the verification base {})",
                roots.len(),
                self.commit
            ),
            rerun: rerun_text(),
        };
        let output = match output_within(&mut command, Some(&input), &bound) {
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
        let mut answers: Vec<LockBaseRead> = Vec::with_capacity(roots.len());
        for (root, reply) in roots.iter().zip(replies) {
            answers.push(match reply {
                Reply::Blob(bytes) => lockfile_text(bytes),
                // A missing object could also be an unavailable commit. Only the
                // single reader's successful empty ls-tree proves absence.
                Reply::Missing => single(root),
            });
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

/// Only headers are delimited.
/// Payloads are counted.
fn is_nul(byte: &u8) -> bool {
    return *byte == 0;
}

/// Collect every failed root before declining the entire comparison.
/// No part of a
/// partial baseline may select registry versions or authorize a lockfile write.
pub(crate) fn base_lockfile_texts(
    reader: &dyn ReadBaseLockfiles,
    roots: &[&str],
) -> Result<Vec<String>, String> {
    let answers: Vec<LockBaseRead> = reader.read_lockfiles(roots);
    if answers.len() != roots.len() {
        return Err(format!(
            "cargo-shadow: the verification base gave {} lockfile answers for {} crate roots, so no versions were checked. Run the command again with a reader that answers every root once in order.",
            answers.len(),
            roots.len()
        ));
    }
    let mut texts: Vec<String> = Vec::with_capacity(roots.len());
    let mut unreadable: Vec<String> = Vec::new();
    for (root, answer) in roots.iter().zip(answers) {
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
