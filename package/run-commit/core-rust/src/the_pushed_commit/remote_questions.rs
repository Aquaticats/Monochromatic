//! The Git questions about the remote and one commit.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // commit-remote.ts: remoteUrlOf, remoteNameOf, remoteRefsOf, branchHoldingOf
//! // commit-published-at-remote.ts: isPublishedAtRemoteOf
//! ```

/// Import one Git answer,
/// its runner,
/// its word copies and its limit.
use crate::the_pushed_commit::git_answer::{
    AskGit,
    GIT_QUERY_TIMEOUT_MS,
    git_failure_words_of,
    words_of,
};
/// Import the text cuts these answers are read through.
use crate::the_pushed_commit::text_and_hashes::{
    first_word_of,
    is_full_commit_hash_of,
};
/// Import the trim that removes what JavaScript `trim` removes.
use monochromatic_javascript_text::trim_javascript;

/// What the remote listed for its branches and tags,
/// or that it did not answer.
pub enum RemoteRefs {
    /// Every full hash the remote listed,
    /// in listed order.
    Answered(
        /// Full hashes the remote listed,
        /// each once.
        Vec<String>,
    ),
    /// The remote did not answer its ref list.
    Unanswered,
}

/// Whether one commit is proven published at the remote.
#[derive(Debug, Eq, PartialEq)]
pub enum PublishedAtRemote {
    /// The remote proves it holds the commit.
    Published,
    /// The remote does not hold the commit.
    NotPublished,
    /// The remote did not answer the fetch of the commit.
    Unanswered,
}

/// Reads the configured remote URL of one remote name,
/// or empty text when absent.
pub fn remote_url_of(
    root: &str,
    remote: &str,
    ask_git: AskGit<'_>,
) -> Result<String, String> {
    let args = words_of(&["config", "--get", &format!("remote.{remote}.url")]);
    let answer = ask_git(root, &args, None, GIT_QUERY_TIMEOUT_MS)?;
    if answer.status != 0 {
        return Ok(String::new());
    }
    return Ok(trim_javascript(answer.stdout.as_str()).to_owned());
}

/// Reads the remote a plain push of the branch would use.
/// Every candidate setting is asked before one is chosen,
/// as today asks them.
pub fn remote_name_of(
    root: &str,
    branch: &str,
    ask_git: AskGit<'_>,
) -> Result<String, String> {
    let mut keys: Vec<String> = Vec::new();
    if !branch.is_empty() {
        keys.push(format!("branch.{branch}.pushRemote"));
    }
    keys.push(String::from("remote.pushDefault"));
    if !branch.is_empty() {
        keys.push(format!("branch.{branch}.remote"));
    }
    let mut values: Vec<String> = Vec::new();
    for key in keys.iter() {
        let args = words_of(&["config", "--get", key.as_str()]);
        let answer = ask_git(root, &args, None, GIT_QUERY_TIMEOUT_MS)?;
        values.push(if answer.status == 0 {
            trim_javascript(answer.stdout.as_str()).to_owned()
        } else {
            String::new()
        });
    }
    if let Some(named) = values
        .iter()
        .find(|v| return !v.is_empty() && v.as_str() != ".")
    {
        return Ok(named.clone());
    }
    let answer = ask_git(root, &words_of(&["remote"]), None, GIT_QUERY_TIMEOUT_MS)?;
    if answer.status != 0 {
        return Ok(String::new());
    }
    let names: Vec<String> = answer
        .stdout
        .split('\n')
        .map(trim_javascript)
        .filter(|name| return !name.is_empty())
        .map(str::to_owned)
        .collect();
    if names.iter().any(|name| return name == "origin") {
        return Ok(String::from("origin"));
    }
    return Ok(names.first().cloned().unwrap_or_default());
}

/// Asks the remote for its refs and answers every full hash it listed.
pub fn remote_refs_of(
    root: &str,
    remote: &str,
    ask_git: AskGit<'_>,
) -> Result<RemoteRefs, String> {
    let args = words_of(&["ls-remote", "--refs", remote, "refs/heads/*", "refs/tags/*"]);
    let answer = ask_git(root, &args, None, GIT_QUERY_TIMEOUT_MS)?;
    if answer.status != 0 {
        return Ok(RemoteRefs::Unanswered);
    }
    let mut shas: Vec<String> = Vec::new();
    for line in answer.stdout.split('\n') {
        let word = first_word_of(trim_javascript(line));
        if is_full_commit_hash_of(word) && !shas.iter().any(|held| return held == word) {
            shas.push(word.to_owned());
        }
    }
    return Ok(RemoteRefs::Answered(shas));
}

/// A local branch that holds one commit,
/// if one does.
pub fn branch_holding_of(
    root: &str,
    commit: &str,
    ask_git: AskGit<'_>,
) -> Result<Option<String>, String> {
    let args = words_of(&[
        "for-each-ref",
        "--contains",
        commit,
        "--format=%(refname:short)",
        "refs/heads",
    ]);
    let answer = ask_git(root, &args, None, GIT_QUERY_TIMEOUT_MS)?;
    if answer.status != 0 {
        return Ok(None);
    }
    let found = answer
        .stdout
        .split('\n')
        .map(trim_javascript)
        .find(|name| return !name.is_empty())
        .map(str::to_owned);
    return Ok(found);
}

/// Whether any remote tip reaches the commit,
/// from objects this checkout holds.
fn any_tip_reaches_commit_of(
    root: &str,
    commit: &str,
    tips: &[String],
    ask_git: AskGit<'_>,
) -> Result<bool, String> {
    let mut args = words_of(&["rev-list", "--max-count=1", "--ancestry-path"]);
    for tip in tips.iter() {
        args.push(format!("{commit}..{tip}"));
    }
    let answer = ask_git(root, &args, None, GIT_QUERY_TIMEOUT_MS)?;
    return Ok(answer.status == 0 && !trim_javascript(answer.stdout.as_str()).is_empty());
}

/// Whether the remote answers a fetch of exactly this commit
/// in the fresh empty bare folder,
/// or does not answer at all afterwards.
fn remote_fetches_commit_of(
    commit: &str,
    remote_url: &str,
    bare: &str,
    ask_git: AskGit<'_>,
) -> Result<PublishedAtRemote, String> {
    let made = ask_git(
        bare,
        &words_of(&["init", "--bare", "--quiet"]),
        None,
        GIT_QUERY_TIMEOUT_MS,
    )?;
    if made.status != 0 {
        return Err(format!(
            "an empty repository to ask the remote for commit {commit} could not be made: {}",
            git_failure_words_of(&made)
        ));
    }
    let fetch_args = words_of(&[
        "fetch",
        "--quiet",
        "--depth=1",
        "--filter=tree:0",
        "--no-tags",
        remote_url,
        commit,
    ]);
    let fetched = ask_git(bare, &fetch_args, None, GIT_QUERY_TIMEOUT_MS)?;
    if fetched.status == 0 {
        return Ok(PublishedAtRemote::Published);
    }
    if fetched.ended_after_ms.is_some() {
        return Ok(PublishedAtRemote::Unanswered);
    }
    return match remote_refs_of(bare, remote_url, ask_git)? {
        RemoteRefs::Unanswered => Ok(PublishedAtRemote::Unanswered),
        RemoteRefs::Answered(_shas) => Ok(PublishedAtRemote::NotPublished),
    };
}

/// Whether the remote proves the commit is published:
/// a listed tip is or reaches it,
/// or the remote answers a fetch of it.
pub fn is_published_at_remote_of(
    root: &str,
    commit: &str,
    remote_url: &str,
    shas: &[String],
    bare: &str,
    ask_git: AskGit<'_>,
) -> Result<PublishedAtRemote, String> {
    if shas.iter().any(|sha| return sha == commit) {
        return Ok(PublishedAtRemote::Published);
    }
    if shas.is_empty() {
        return Ok(PublishedAtRemote::NotPublished);
    }
    if any_tip_reaches_commit_of(root, commit, shas, ask_git)? {
        return Ok(PublishedAtRemote::Published);
    }
    return remote_fetches_commit_of(commit, remote_url, bare, ask_git);
}
