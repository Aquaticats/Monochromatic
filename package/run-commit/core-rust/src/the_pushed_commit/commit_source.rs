//! The commit and anonymous URL a run takes,
//! or the refusal sentence for a dirty folder,
//! an unreadable folder,
//! no remote,
//! an unanswered remote,
//! or an unpublished commit.
//! A remote that is not a plain address answers `NotPlainAddress`
//! here;
//! the caller then hands the whole call to today's program.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // commit-source.ts: commitSourceOf, fullBeamNameOf
//! ```

/// Import one Git answer,
/// its runner,
/// its word copies and its limits.
use crate::the_pushed_commit::git_answer::{
    AskGit,
    GIT_QUERY_TIMEOUT_MS,
    GIT_STATUS_TIMEOUT_MS,
    git_failure_words_of,
    words_of,
};
/// Import the Git questions about the remote and one commit.
use crate::the_pushed_commit::remote_questions::{
    PublishedAtRemote,
    RemoteRefs,
    branch_holding_of,
    is_published_at_remote_of,
    remote_name_of,
    remote_refs_of,
    remote_url_of,
};
/// Import the anonymous URL answer and the push command.
use crate::the_pushed_commit::remote_url::{
    AnonymousRemoteUrl,
    anonymous_remote_url_of,
    push_command_of,
};
/// Import the full-hash test and the trimmed text.
use crate::the_pushed_commit::text_and_hashes::is_full_commit_hash_of;
/// Import the trim that removes what JavaScript `trim` removes.
use monochromatic_javascript_text::trim_javascript;

/// One commit a machine can fetch from its anonymous remote.
#[derive(Debug)]
pub struct CommitSource {
    /// Full hash the machine checks before running anything.
    pub commit: String,
    /// Remote URL without credentials,
    /// query or fragment.
    pub remote_url: String,
}

/// What asking for the commit a run takes comes to.
#[derive(Debug)]
pub enum CommitSourceOutcome {
    /// The commit and anonymous remote URL to take.
    Taken(
        /// Commit and the address a machine fetches it from.
        CommitSource,
    ),
    /// The remote is not a plain address.
    /// The caller hands the whole call to today's program.
    NotPlainAddress,
}

/// The folder a status line lists as untracked,
/// without its closing slash,
/// or empty text when it lists none.
fn untracked_folder_in(line: &str) -> &str {
    return line
        .strip_prefix("?? ")
        .and_then(|rest| return rest.strip_suffix('/'))
        .unwrap_or("");
}

/// Leaves out of a status answer the folders that hold no new file any more.
/// A failed question keeps every line.
fn changes_without_stale_folders(
    lines: &[String],
    root: &str,
    ask_git: AskGit<'_>,
) -> Result<Vec<String>, String> {
    let folders: Vec<String> = lines
        .iter()
        .map(|l| return untracked_folder_in(l.as_str()))
        .filter(|f| return !f.is_empty())
        .map(|f| return f.to_owned())
        .collect();
    if folders.is_empty() {
        return Ok(lines.to_vec());
    }
    let mut args = words_of(&[
        "--no-literal-pathspecs",
        "ls-files",
        "--others",
        "--exclude-standard",
        "-z",
        "--",
    ]);
    for folder in folders.iter() {
        args.push(format!(":(top,literal){folder}"));
    }
    let live = ask_git(root, args.as_slice(), None, GIT_STATUS_TIMEOUT_MS)?;
    if live.status != 0 {
        return Ok(lines.to_vec());
    }
    let files: Vec<&str> = live.stdout.split('\0').collect();
    let kept: Vec<String> = lines
        .iter()
        .filter(|line| {
            let folder = untracked_folder_in(line.as_str());
            return folder.is_empty()
                || files
                    .iter()
                    .any(|p| return p.starts_with(&format!("{folder}/")));
        })
        .cloned()
        .collect();
    return Ok(kept);
}

/// Reads the worktree's or a named revision's commit and its anonymous remote URL.
/// `fresh_bare_folder` is handed in by the caller for the fetch of the commit itself;
/// this folder starts no program and reads no file.
pub fn commit_source_of(
    revision: Option<&str>,
    root: &str,
    fresh_bare_folder: &str,
    ask_git: AskGit<'_>,
) -> Result<CommitSourceOutcome, String> {
    if revision.is_none() {
        let status = ask_git(
            root,
            words_of(&["status", "--porcelain", "--untracked-files=normal"]).as_slice(),
            None,
            GIT_STATUS_TIMEOUT_MS,
        )?;
        if status.status != 0 {
            return Err(format!(
                "the worktree at '{root}' could not be read by git status, so no machine is made: {}",
                git_failure_words_of(&status)
            ));
        }
        let lines: Vec<String> = status
            .stdout
            .split('\n')
            .filter(|l| return !l.is_empty())
            .map(|l| return l.to_owned())
            .collect();
        if !changes_without_stale_folders(lines.as_slice(), root, ask_git)?.is_empty() {
            return Err(format!(
                "the worktree at '{root}' has changes that are not committed, and only a pushed commit is checked out on the machine: commit and push the changes, or clean the worktree, then run this again"
            ));
        }
    }
    let mut head_args = words_of(&["rev-parse", "--verify"]);
    match revision {
        None => head_args.push(String::from("HEAD^{commit}")),
        Some(named) => {
            head_args.push(String::from("--end-of-options"));
            head_args.push(format!("{named}^{{commit}}"));
        }
    }
    let head = ask_git(root, head_args.as_slice(), None, GIT_QUERY_TIMEOUT_MS)?;
    let commit = trim_javascript(head.stdout.as_str()).to_owned();
    if head.status != 0 || !is_full_commit_hash_of(commit.as_str()) {
        return match revision {
            None => Err(format!(
                "the worktree at '{root}' names no full commit at HEAD, so no machine is made"
            )),
            Some(named) => Err(format!(
                "the revision '{named}' names no full commit in the worktree at '{root}', so no machine is made: {}",
                git_failure_words_of(&head)
            )),
        };
    }
    let branch_answer = ask_git(
        root,
        words_of(&["symbolic-ref", "--quiet", "--short", "HEAD"]).as_slice(),
        None,
        GIT_QUERY_TIMEOUT_MS,
    )?;
    let branch = if branch_answer.status == 0 {
        trim_javascript(branch_answer.stdout.as_str()).to_owned()
    } else {
        String::new()
    };
    let remote = remote_name_of(root, branch.as_str(), ask_git)?;
    if remote.is_empty() {
        return Err(format!(
            "the worktree at '{root}' names no remote, so no machine is made: add a remote that holds the pushed commit"
        ));
    }
    let configured_url = remote_url_of(root, remote.as_str(), ask_git)?;
    let anonymous_url = match anonymous_remote_url_of(configured_url.as_str()) {
        AnonymousRemoteUrl::Anonymous {
            url,
        } => url,
        AnonymousRemoteUrl::NotPlainAddress => return Ok(CommitSourceOutcome::NotPlainAddress),
        AnonymousRemoteUrl::Refused => {
            return Err(format!(
                "the remote '{remote}' has no URL that a machine can fetch anonymously, so no machine is made"
            ));
        }
    };
    let shas = match remote_refs_of(root, remote.as_str(), ask_git)? {
        RemoteRefs::Answered(listed) => listed,
        RemoteRefs::Unanswered => {
            return Err(format!(
                "the remote '{remote}' did not answer, so no machine is made: check the remote and run this again"
            ));
        }
    };
    let published = is_published_at_remote_of(
        root,
        commit.as_str(),
        anonymous_url.as_str(),
        shas.as_slice(),
        fresh_bare_folder,
        ask_git,
    )?;
    return match published {
        PublishedAtRemote::Unanswered => Err(format!(
            "the remote '{remote}' did not answer, so no machine is made: check the remote and run this again"
        )),
        PublishedAtRemote::Published => Ok(CommitSourceOutcome::Taken(CommitSource {
            commit,
            remote_url: anonymous_url,
        })),
        PublishedAtRemote::NotPublished => {
            let holding = branch_holding_of(root, commit.as_str(), ask_git)?;
            let push = push_command_of(
                remote.as_str(),
                commit.as_str(),
                holding.unwrap_or(branch).as_str(),
            );
            Err(format!(
                "the commit {commit} is not pushed to '{remote}', so no machine is made: push it with '{push}' and run this again"
            ))
        }
    };
}

/// The full machine name a provider knows one unprefixed name by.
/// `prefix` is handed in by the provider side.
pub fn full_machine_name_of(
    name: &str,
    prefix: &str,
) -> String {
    return format!("{prefix}{name}");
}
