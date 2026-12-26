//! What:
//!  The Git questions the linked-worktree note asks in the typed worktree.
//! Why:
//!  Resolving the typed worktree's branch and local commit-ish names keeps the note's suggested
//!  command on the same commit as the typed add.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const commit = commitOf(invocation, linkedRoot, word);
//! ```

use crate::running_the_real_git_program::the_word_a_typed_line_names_and_running_git_for_it::transaction_git::run_git;
use crate::running_the_real_git_program::what_one_ignored_file_copy_is_handed_and_answers::worktree_copy::Invocation;
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitRequest;
use std::ffi::{
    OsStr,
    OsString,
};
use std::os::unix::ffi::{
    OsStrExt,
    OsStringExt,
};
use std::path::Path;

#[cfg(unix)]
fn is_hex_digit_byte(byte: &u8) -> bool {
    return byte.is_ascii_hexdigit();
}

#[cfg(unix)]
fn is_uppercase_byte(byte: &u8) -> bool {
    return byte.is_ascii_uppercase();
}

#[cfg(unix)]
fn is_pseudo_ref_byte(byte: &u8) -> bool {
    return byte.is_ascii_uppercase() || byte.is_ascii_digit() || *byte == b'_';
}

/// What:
///  Run real Git in the typed worktree and answer its standard output without the final line ending.
/// Why:
///  Resolving a commit-ish or the worktree's branch needs the typed worktree's own Git answers,
///  and no answer means no command can be written.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const out = gitOutput(invocation, cwd, args);
/// ```
#[cfg(unix)]
fn git_output(
    invocation: &Invocation,
    cwd: &Path,
    arguments: &[OsString],
) -> Option<Vec<u8>> {
    let request: GitRequest = GitRequest::new(cwd, arguments);
    let output = run_git(&invocation.context, &request).ok()?;
    if !output.succeeded() {
        return None;
    }
    let mut bytes: Vec<u8> = output.stdout;
    while matches!(bytes.last().copied(), Some(b'\n' | b'\r')) {
        bytes.pop();
    }
    if bytes.is_empty() {
        return None;
    }
    return Some(bytes);
}

/// What:
///  Resolve one local commit-ish in the typed worktree to the commit it names.
/// Why:
///  HEAD-based and worktree-only names would otherwise resolve against the main checkout.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const commit = commitOf(invocation, linkedRoot, word);
/// ```
#[cfg(unix)]
pub(super) fn commit_of(
    invocation: &Invocation,
    linked_root: &Path,
    word: &OsStr,
) -> Option<Vec<u8>> {
    let mut spec: Vec<u8> = word.as_encoded_bytes().to_vec();
    spec.extend_from_slice(b"^{commit}");
    return git_output(
        invocation,
        linked_root,
        &[
            OsString::from("rev-parse"),
            OsString::from("--verify"),
            OsString::from("--quiet"),
            OsString::from_vec(spec),
        ],
    );
}

/// What:
///  Whether the repository has a local branch of this name.
/// Why:
///  An add that names only a folder checks out the branch named like it,
///  and Git refuses to make a branch that exists.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const exists = isABranch(invocation, linkedRoot, name);
/// ```
#[cfg(unix)]
pub(super) fn is_a_branch(
    invocation: &Invocation,
    linked_root: &Path,
    name: &OsStr,
) -> bool {
    let mut full: Vec<u8> = b"refs/heads/".to_vec();
    full.extend_from_slice(name.as_encoded_bytes());
    return commit_of(invocation, linked_root, OsStr::from_bytes(&full)).is_some();
}

/// What:
///  Whether a word is a branch,
///  tag,
///  remote or commit id that names the same commit everywhere.
/// Why:
///  Such words stay as written;
///  other names are resolved in the typed worktree before the command moves to the main checkout.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const shared = namesSameEverywhere(invocation, linkedRoot, word);
/// ```
#[cfg(unix)]
fn names_same_everywhere(
    invocation: &Invocation,
    linked_root: &Path,
    word: &[u8],
) -> bool {
    if word.len() >= 4 && word.len() <= 64 && word.iter().all(is_hex_digit_byte) {
        return true;
    }
    if word.starts_with(b"refs/heads/")
        || word.starts_with(b"refs/tags/")
        || word.starts_with(b"refs/remotes/")
    {
        return true;
    }
    for prefix in ["refs/heads/", "refs/tags/", "refs/remotes/"] {
        let mut full: Vec<u8> = prefix.as_bytes().to_vec();
        full.extend_from_slice(word);
        let found = git_output(
            invocation,
            linked_root,
            &[
                OsString::from("rev-parse"),
                OsString::from("--verify"),
                OsString::from("--quiet"),
                OsString::from_vec(full),
            ],
        );
        if found.is_some() {
            return true;
        }
    }
    return false;
}

/// What:
///  Whether a word names something only this worktree's Git state can resolve.
/// Why:
///  HEAD, @, -,
///  worktree-only pseudo refs and Git-folder files name different commits in the main checkout.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const local = namesLinkedWorktreeOnly(invocation, identity, word);
/// ```
#[cfg(unix)]
pub(super) fn names_only_this_worktree(
    invocation: &Invocation,
    linked_root: &Path,
    git_dir: &Path,
    common_dir: &Path,
    word: &[u8],
) -> bool {
    if names_same_everywhere(invocation, linked_root, word) {
        return false;
    }
    if word == b"-"
        || word == b"@"
        || word.starts_with(b"@")
        || word == b"HEAD"
        || (word.starts_with(b"HEAD")
            && matches!(word.get(4).copied(), Some(b'^' | b'~' | b':' | b'@')))
        || word.starts_with(b"refs/worktree/")
        || word.starts_with(b"refs/bisect/")
    {
        return true;
    }
    if !word.contains(&b'/')
        && word.iter().any(is_uppercase_byte)
        && word.iter().all(is_pseudo_ref_byte)
    {
        return true;
    }
    let relative = Path::new(OsStr::from_bytes(word));
    return !relative.is_absolute()
        && (git_dir.join(relative).exists() || common_dir.join(relative).exists());
}

/// What:
///  The branch the typed worktree is on,
///  or its commit when detached.
/// Why:
///  An add without a commit-ish starts at this worktree's HEAD,
///  which the main checkout does not share.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const start = linkedHeadStart(invocation, linkedRoot);
/// ```
#[cfg(unix)]
pub(super) fn linked_head_start(
    invocation: &Invocation,
    linked_root: &Path,
) -> Option<Vec<u8>> {
    if let Some(branch) = git_output(
        invocation,
        linked_root,
        &[
            OsString::from("symbolic-ref"),
            OsString::from("--short"),
            OsString::from("--quiet"),
            OsString::from("HEAD"),
        ],
    ) {
        return Some(branch);
    }
    return commit_of(invocation, linked_root, OsStr::new("HEAD"));
}
