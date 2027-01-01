//! The Git questions about a remote and one commit:
//! the configured URL and remote name,
//! the remote's refs,
//! the local branch that holds a commit,
//! and whether the remote proves the commit is published.
//!
//! This file replaces the question parts of
//! `package/mvm/cli/src/backend/run-commit/commit-remote.ts` and all of
//! `package/mvm/cli/src/backend/run-commit/commit-published-at-remote.ts`.

/// Import what one Git answer reads and how a failed one is quoted.
/// What:
///     `AskGit` is the borrowed Git runner,
///     `GitAnswer` owns one answer,
///     `git_failure_words_of` quotes a failed answer,
///     and the two limits bound a question.
///     Their siblings are the text cuts in the same file,
///     which this file needs only through those names.
/// Why:
///     Every question here asks the caller's runner with one of the two limits
///     and reads the answer's streams.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { gitQueryOf, gitFailureWordsOf, GIT_QUERY_TIMEOUT_MS } from './commit-git-query.ts';
/// ```
use crate::the_pushed_commit::git_answer::{
    AskGit,
    GIT_QUERY_TIMEOUT_MS,
    GitAnswer,
    git_failure_words_of,
};
/// Import the JavaScript-style cuts and the hash test.
/// What:
///     `js_trim` cuts JavaScript whitespace and `first_word_of` cuts one line at
///     a space or tab,
///     and `is_full_commit_hash_of` tests a hash's width and digits.
///     Their siblings are the long-output quote and the slash cut,
///     which this file does not need.
/// Why:
///     Git answers are trimmed before their lines,
/// hashes and names are read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // String.prototype.trim, firstWordOf, isFullCommitHashOf
/// ```
use crate::the_pushed_commit::text_and_hashes::{
    first_word_of,
    is_full_commit_hash_of,
    js_trim,
};

/// What the remote listed for its branches and tags.
/// What:
///     `RemoteRefs` is one of two shapes:
///     `Answered` holds the hashes in the order the remote listed them,
///     and `Unanswered` says the listing failed.
///     Its siblings are a plain list with an empty `Unanswered`,
///     which cannot tell a remote with no refs from a remote that did not answer.
/// Why:
///     Today's program answers a set of hashes or its unanswered sentinel,
///     and the order of the hashes is the order the ancestry question names them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RemoteRefs = ReadonlySet<string> | typeof REMOTE_UNANSWERED;
/// ```
pub enum RemoteRefs {
    /// What:
    ///     `Answered` is the arm holding the listed hashes,
    ///     in listing order.
    ///     Its sibling is `Unanswered`,
    ///     which holds no list.
    /// Why:
    ///     The published-commit test reads the hashes as the remote's tips.
    Answered(Vec<String>),
    /// What:
    ///     `Unanswered` is the arm saying the ref listing failed.
    ///     Its sibling is `Answered`,
    ///     which lists what the remote has.
    /// Why:
    ///     A failed listing is a refusal,
    ///     not an empty remote.
    Unanswered,
}

/// Whether one commit is proven published at the remote.
/// What:
///     `PublishedAtRemote` is one of three shapes:
///     `Published`,
/// `NotPublished`,
///     and `Unanswered` when the commit fetch could not ask the remote at all.
///     Its siblings are a boolean,
///     which cannot say the remote did not answer.
/// Why:
///     Today's program answers true,
/// false,
/// or its unanswered sentinel,
///     and the caller words its refusal differently for the third.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Published = boolean | typeof REMOTE_UNANSWERED;
/// ```
#[derive(Debug, Eq, PartialEq)]
pub enum PublishedAtRemote {
    /// What:
    ///     `Published` says the remote holds the commit as a ref or reaches it.
    ///     Its siblings are `NotPublished` and `Unanswered`.
    /// Why:
    ///     The run then takes this commit.
    Published,
    /// What:
    ///     `NotPublished` says the remote answered and does not hold the commit.
    ///     Its siblings are `Published` and `Unanswered`.
    /// Why:
    ///     The caller refuses with the push command.
    NotPublished,
    /// What:
    ///     `Unanswered` says the remote did not answer the commit fetch.
    ///     Its siblings are `Published` and `NotPublished`.
    /// Why:
    ///     The caller refuses naming the remote that did not answer.
    Unanswered,
}

/// One Git question with its words and time limit.
/// What:
///     `fn ask_one(...)` turns the borrowed words into owned `String`s,
///     asks the caller's runner with no standard input and the given limit,
///     and answers its answer or a refusal when no Git could be started.
///     Its sibling is calling the runner directly,
///     which would repeat the word conversion at every question.
/// Why:
///     Every question here names its arguments once and shares the limit rule.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function askOne(askGit, root, args, longestMs): GitAnswer
/// ```
fn ask_one(
    ask_git: AskGit<'_>,
    root: &str,
    args: &[String],
    longest_ms: u64,
) -> Result<GitAnswer, String> {
    // What: `args.to_vec()` copies the borrowed words into owned `String`s.
    // Why:  the runner takes one borrowed list whose lifetime outlives the call.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await gitQueryOf({ root, args, longestMs });
    // ```
    let words: Vec<String> = args.to_vec();
    // What: `ask_git(...)` asks the caller's runner for one Git question.
    // Why:  this folder starts no program itself.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return await gitQueryOf({ root, args: words, longestMs });
    // ```
    return ask_git(root, words.as_slice(), None, longest_ms);
}

/// Reads the configured remote URL of one remote name.
/// What:
///     `fn remote_url_of(root, remote, ask_git)` runs
///     `git config --get remote.<remote>.url`
///     and answers its trimmed output,
/// or empty text when the setting is absent.
///     Its sibling is the anonymous URL,
///     which is derived from this configured one.
/// Why:
///     The remote's configured URL is read before its anonymous form is made.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function remoteUrlOf({ root, remote }): Promise<string> { ... }
/// ```
pub fn remote_url_of(
    root: &str,
    remote: &str,
    ask_git: AskGit<'_>,
) -> Result<String, String> {
    // What: `vec![...]` holds the three words of the config question.
    // Why:  the question names the remote's URL setting.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const args = ['config', '--get', `remote.${remote}.url`];
    // ```
    let args: Vec<String> = vec![
        String::from("config"),
        String::from("--get"),
        format!("remote.{remote}.url"),
    ];
    // What: `ask_one(..., GIT_QUERY_TIMEOUT_MS)` asks the config question.
    // Why:  a failed or absent setting answers empty text today.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const answer = await gitQueryOf({ args, root });
    // ```
    let answer: GitAnswer = ask_one(ask_git, root, args.as_slice(), GIT_QUERY_TIMEOUT_MS)?;
    // What: `answer.status == 0` is true when Git printed the setting.
    // Why:  a failed query stands for an absent setting here.
    if answer.status != 0 {
        // What: `return Ok(String::new())` answers empty text.
        // Why:  the caller treats an absent URL as no URL.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return '';
        // ```
        return Ok(String::new());
    }
    // What: `js_trim(answer.stdout.as_str()).to_owned()` copies the trimmed URL.
    // Why:  the answer owns text that outlives the Git answer.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return answer.stdout.trim();
    // ```
    return Ok(js_trim(answer.stdout.as_str()).to_owned());
}

/// Reads the remote a plain push of the worktree's branch would use.
/// What:
///     `fn remote_name_of(root, branch, ask_git)` asks the three push-order
///     settings in Git's order,
///     takes the first non-empty value that is not `.`,
///     and otherwise lists the remotes,
/// answering `origin` when present or the first,
///     or empty text when the repository names none.
///     Its sibling is the configured URL,
///     which is read from this remote's name.
/// Why:
///     The refusal and the anonymous URL both name the remote a push would use.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function remoteNameOf({ root, branch }): Promise<string> { ... }
/// ```
pub fn remote_name_of(
    root: &str,
    branch: &str,
    ask_git: AskGit<'_>,
) -> Result<String, String> {
    // What: `Vec::new()` is the owned list of candidate settings holding nothing yet.
    // Why:  the keys stand in Git's push order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const keys = [];
    // ```
    let mut keys: Vec<String> = Vec::new();
    // What: `!branch.is_empty()` is true when a branch is checked out.
    // Why:  the two branch settings name a branch, so they stand only when one does.
    if !branch.is_empty() {
        // What: `format!(...)` names the branch's push remote setting.
        // Why:  Git reads that setting before the repository-wide default.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // keys.push(`branch.${branch}.pushRemote`);
        // ```
        keys.push(format!("branch.{branch}.pushRemote"));
    }
    // What: `String::from("remote.pushDefault")` is the repository-wide push remote setting.
    // Why:  it stands between the two branch settings in Git's order.
    keys.push(String::from("remote.pushDefault"));
    // What: `!branch.is_empty()` adds the branch's own remote setting last.
    // Why:  Git reads it after the repository-wide default.
    if !branch.is_empty() {
        // What: `format!(...)` names the branch's remote setting.
        // Why:  it is the last candidate in Git's push order.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // keys.push(`branch.${branch}.remote`);
        // ```
        keys.push(format!("branch.{branch}.remote"));
    }
    // What: `Vec::new()` holds the value of each key, in key order.
    // Why:  today's program asks every key before choosing one, so all are asked.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const values = await Promise.all(keys.map(readKey));
    // ```
    let mut values: Vec<String> = Vec::new();
    // What: `.iter()` walks each key in order.
    // Why:  each key is one config question.
    for key in keys.iter() {
        // What: `vec![...]` holds the three words of the config question.
        // Why:  the question names this candidate setting.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const args = ['config', '--get', key];
        // ```
        let args: Vec<String> = vec![
            String::from("config"),
            String::from("--get"),
            key.clone(),
        ];
        // What: `ask_one(...)` asks the config question with the query limit.
        // Why:  a setting's absence answers empty text.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const answer = await gitQueryOf({ args, root });
        // ```
        let answer: GitAnswer =
            ask_one(ask_git, root, args.as_slice(), GIT_QUERY_TIMEOUT_MS)?;
        // What: `answer.status == 0` chooses the trimmed value or empty text.
        // Why:  a failed read stands for an absent setting.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // values.push(answer.status === 0 ? answer.stdout.trim() : '');
        // ```
        if answer.status == 0 {
            values.push(js_trim(answer.stdout.as_str()).to_owned());
        } else {
            values.push(String::new());
        }
    }
    // What: `.iter()` walks each value in key order.
    // Why:  the first value naming a remote other than `.` wins.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const named = values.find((value) => value.length > 0 && value !== '.');
    // ```
    for value in values.iter() {
        // What: `!value.is_empty() && value != "."` names a real remote.
        // Why:  empty text is an absent setting and `.` names the local repository.
        if !value.is_empty() && value != "." {
            // What: `.clone()` copies the chosen remote name into the answer.
            // Why:  the answer outlives the value list.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return value;
            // ```
            return Ok(value.clone());
        }
    }
    // What: `vec![String::from("remote")]` holds the one word that lists remotes.
    // Why:  the fallback asks Git for every remote name.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const remotes = await gitQueryOf({ args: ['remote'], root });
    // ```
    let args: Vec<String> = vec![String::from("remote")];
    // What: `ask_one(...)` lists the repository's remote names.
    // Why:  the fallback looks for `origin` among them.
    let remotes: GitAnswer =
        ask_one(ask_git, root, args.as_slice(), GIT_QUERY_TIMEOUT_MS)?;
    // What: `remotes.status != 0` is true when the listing failed.
    // Why:  a failed listing names no remote.
    if remotes.status != 0 {
        // What: `return Ok(String::new())` answers empty text.
        // Why:  the caller then refuses that the worktree names no remote.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return '';
        // ```
        return Ok(String::new());
    }
    // What: `Vec::new()` holds each non-empty remote name.
    // Why:  the names are trimmed, empty lines dropped.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const names = remotes.stdout.split('\n').map((line) => line.trim()).filter((line) => line.length > 0);
    // ```
    let mut names: Vec<String> = Vec::new();
    // What: `.split('\n')` cuts the listing into lines.
    // Why:  Git lists one remote name per line.
    for line in remotes.stdout.split('\n') {
        // What: `js_trim(line)` trims this line's edges.
        // Why:  a line ending in a carriage return or spaces names the same remote.
        let name: &str = js_trim(line);
        // What: `!name.is_empty()` keeps only non-empty lines.
        // Why:  a trailing newline makes one empty line.
        if !name.is_empty() {
            names.push(name.to_owned());
        }
    }
    // What: `.iter().any(|name| name == "origin")` tests for a remote named origin.
    // Why:  today's program prefers origin when the repository has one.
    if names.iter().any(|name| name == "origin") {
        // What: `return Ok(String::from("origin"))` answers that remote.
        // Why:  origin is preferred over the first listed remote.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return 'origin';
        // ```
        return Ok(String::from("origin"));
    }
    // What: `.first()` reads the first listed remote, if any.
    // Why:  today's program falls back to the first remote name.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return names[0] ?? '';
    // ```
    return match names.first() {
        // What: `Some(name)` unwraps the first remote name.
        // Why:  it is the remote the fallback uses.
        Some(name) => Ok(name.clone()),
        // What: `None` is the arm for a repository with no remotes.
        // Why:  the caller then refuses that the worktree names no remote.
        None => Ok(String::new()),
    };
}

/// Asks the remote for its refs with a promptless `git ls-remote`.
/// What:
///     `fn remote_refs_of(root, remote, ask_git)` runs
///     `git ls-remote --refs <remote> refs/heads/* refs/tags/*`,
///     answers every full hash its lines name in listing order,
///     or `Unanswered` when the command failed.
///     Its sibling is the remote's URL,
///     which the commit-source question reads before this listing.
/// Why:
///     The remote's answered refs prove a published commit without a fetch
///     when the commit is a tip or a tip reaches it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function remoteRefsOf({ root, remote }): Promise<ReadonlySet<string> | typeof REMOTE_UNANSWERED> { ... }
/// ```
pub fn remote_refs_of(
    root: &str,
    remote: &str,
    ask_git: AskGit<'_>,
) -> Result<RemoteRefs, String> {
    // What: `vec![...]` holds the words of the ref listing.
    // Why:  only branch and tag refs are asked for.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const args = ['ls-remote', '--refs', remote, 'refs/heads/*', 'refs/tags/*'];
    // ```
    let args: Vec<String> = vec![
        String::from("ls-remote"),
        String::from("--refs"),
        remote.to_owned(),
        String::from("refs/heads/*"),
        String::from("refs/tags/*"),
    ];
    // What: `ask_one(...)` asks the ref listing with the query limit.
    // Why:  a failed listing is the unanswered sentinel.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const answer = await gitQueryOf({ args, root });
    // ```
    let answer: GitAnswer =
        ask_one(ask_git, root, args.as_slice(), GIT_QUERY_TIMEOUT_MS)?;
    // What: `answer.status != 0` is true when Git failed the listing.
    // Why:  today's program treats it as the remote not answering.
    if answer.status != 0 {
        // What: `return Ok(RemoteRefs::Unanswered)` answers the unanswered arm.
        // Why:  the caller refuses naming the remote that did not answer.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return REMOTE_UNANSWERED;
        // ```
        return Ok(RemoteRefs::Unanswered);
    }
    // What: `Vec::new()` is the list of hashes in listing order.
    // Why:  the ancestry question names the hashes in this order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const shas = new Set();
    // ```
    let mut shas: Vec<String> = Vec::new();
    // What: `.split('\n')` cuts the listing into lines.
    // Why:  Git lists one ref per line.
    for line in answer.stdout.split('\n') {
        // What: `first_word_of(js_trim(line))` reads the hash at the start of the line.
        // Why:  the rest of the line names the ref.
        let word: &str = first_word_of(js_trim(line));
        // What: `is_full_commit_hash_of(word)` keeps only full lowercase hashes.
        // Why:  a malformed line names no commit.
        if is_full_commit_hash_of(word) {
            // What: `!shas.iter().any(...)` deduplicates like today's set.
            // Why:  two refs at one commit name that commit once.
            if !shas.iter().any(|held| held == word) {
                shas.push(word.to_owned());
            }
        }
    }
    // What: `return Ok(RemoteRefs::Answered(shas))` answers the listed hashes.
    // Why:  the published-commit question reads them as its tips.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return shas;
    // ```
    return Ok(RemoteRefs::Answered(shas));
}

/// A local branch that holds one commit,
/// for the push command a refusal names.
/// What:
///     `fn branch_holding_of(root, commit, ask_git)` runs
///     `git for-each-ref --contains <commit> --format=%(refname:short) refs/heads`
///     and answers the first non-empty branch name,
///     or nothing when none holds the commit or the question failed.
///     Its sibling is the detached branch name,
///     which main's refusal falls back to.
/// Why:
///     A refusal names the branch a push would let the person push.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function branchHoldingOf({ root, commit }): Promise<string | typeof NO_BRANCH> { ... }
/// ```
pub fn branch_holding_of(
    root: &str,
    commit: &str,
    ask_git: AskGit<'_>,
) -> Result<Option<String>, String> {
    // What: `vec![...]` holds the words of the branch listing.
    // Why:  only local branches holding the commit are asked for.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const args = ['for-each-ref', '--contains', commit, '--format=%(refname:short)', 'refs/heads'];
    // ```
    let args: Vec<String> = vec![
        String::from("for-each-ref"),
        String::from("--contains"),
        commit.to_owned(),
        String::from("--format=%(refname:short)"),
        String::from("refs/heads"),
    ];
    // What: `ask_one(...)` asks the branch listing with the query limit.
    // Why:  a failed listing holds no branch.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const answer = await gitQueryOf({ args, root });
    // ```
    let answer: GitAnswer =
        ask_one(ask_git, root, args.as_slice(), GIT_QUERY_TIMEOUT_MS)?;
    // What: `answer.status != 0` is true when Git failed the listing.
    // Why:  today's program answers its no-branch sentinel then.
    if answer.status != 0 {
        // What: `return Ok(None)` answers that no branch holds the commit.
        // Why:  the refusal falls back to the main's branch name.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return NO_BRANCH;
        // ```
        return Ok(None);
    }
    // What: `.split('\n')` cuts the listing into lines.
    // Why:  Git prints one branch name per line.
    for line in answer.stdout.split('\n') {
        // What: `js_trim(line)` trims this line's edges.
        // Why:  a branch name stands without surrounding whitespace.
        let name: &str = js_trim(line);
        // What: `!name.is_empty()` keeps only a named branch.
        // Why:  an empty line names no branch.
        if !name.is_empty() {
            // What: `return Ok(Some(name.to_owned()))` answers the first branch name.
            // Why:  today's program takes the first one.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return first ?? NO_BRANCH;
            // ```
            return Ok(Some(name.to_owned()));
        }
    }
    // What: `return Ok(None)` answers that no line named a branch.
    // Why:  the refusal falls back to main's branch name.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return NO_BRANCH;
    // ```
    return Ok(None);
}

/// Whether any remote tip reaches the commit,
/// from objects this checkout holds.
/// What:
///     `fn any_tip_reaches_commit_of(root, commit, tips, ask_git)` runs one
///     `git rev-list --max-count=1 --ancestry-path` over one range per tip
///     and answers whether it printed anything.
///     Its sibling is the commit itself being a tip,
///     which needs no ancestry question.
/// Why:
///     A branch or tag tip that is a descendant of the commit proves it is pushed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function anyTipReachesCommitOf({ root, commit, tips }): Promise<boolean> { ... }
/// ```
fn any_tip_reaches_commit_of(
    root: &str,
    commit: &str,
    tips: &[String],
    ask_git: AskGit<'_>,
) -> Result<bool, String> {
    // What: `vec![...]` starts the words of the ancestry question.
    // Why:  the ranges of each tip follow them.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const args = ['rev-list', '--max-count=1', '--ancestry-path'];
    // ```
    let mut args: Vec<String> = vec![
        String::from("rev-list"),
        String::from("--max-count=1"),
        String::from("--ancestry-path"),
    ];
    // What: `.iter()` walks each tip in the remote's listing order.
    // Why:  today's program names one range per tip in that order.
    for tip in tips.iter() {
        // What: `format!("{commit}..{tip}")` names the ancestry range to that tip.
        // Why:  a printed commit in that range proves the tip reaches the commit.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // args.push(`${commit}..${tip}`);
        // ```
        args.push(format!("{commit}..{tip}"));
    }
    // What: `ask_one(...)` asks the ancestry question with the query limit.
    // Why:  a failed question answers no ancestry.
    let answer: GitAnswer =
        ask_one(ask_git, root, args.as_slice(), GIT_QUERY_TIMEOUT_MS)?;
    // What: `answer.status != 0` is true when Git could not read the ancestry.
    // Why:  today's program treats a failed question as no tip reaching.
    if answer.status != 0 {
        // What: `return Ok(false)` answers that no tip was shown to reach.
        // Why:  the caller then asks the remote for the commit itself.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return false;
        // ```
        return Ok(false);
    }
    // What: `!js_trim(answer.stdout.as_str()).is_empty()` tests for a printed commit.
    // Why:  one printed commit is the proof that a tip reaches.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return answer.stdout.trim().length > 0;
    // ```
    return Ok(!js_trim(answer.stdout.as_str()).is_empty());
}

/// Whether the remote answers a fetch of exactly this commit from an empty bare repository.
/// What:
///     `fn remote_fetches_commit_of(commit, remote_url, fresh_bare_folder, ask_git)`
///     makes the empty bare repository in the caller's folder,
///     fetches the one commit alone at the anonymous URL,
///     and answers published,
/// not published,
/// or unanswered when the fetch
///     passed the limit or a following ref listing failed.
///     Its sibling is the checkout's own ancestry question,
///     which reads objects this checkout already holds.
/// Why:
///     An object this checkout holds cannot answer for the remote,
///     so the commit itself is fetched into an empty repository.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function remoteFetchesCommitOf({ commit, remoteUrl }): Promise<boolean | typeof REMOTE_UNANSWERED> { ... }
/// ```
fn remote_fetches_commit_of(
    commit: &str,
    remote_url: &str,
    fresh_bare_folder: &str,
    ask_git: AskGit<'_>,
) -> Result<PublishedAtRemote, String> {
    // What: `vec![...]` holds the words that make an empty bare repository.
    // Why:  the fetch must run where no object of this checkout stands.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const made = await gitQueryOf({ args: ['init', '--bare', '--quiet'], root: folder });
    // ```
    let init_args: Vec<String> = vec![
        String::from("init"),
        String::from("--bare"),
        String::from("--quiet"),
    ];
    // What: `ask_one(..., fresh_bare_folder, ...)` asks Git to make the empty repository.
    // Why:  a failed init is an error rather than a published answer.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const made = await gitQueryOf({ args: initArgs, root: folder });
    // ```
    let made: GitAnswer = ask_one(
        ask_git,
        fresh_bare_folder,
        init_args.as_slice(),
        GIT_QUERY_TIMEOUT_MS,
    )?;
    // What: `made.status != 0` is true when the empty repository could not be made.
    // Why:  today's program throws a refusal naming the commit and Git's words.
    if made.status != 0 {
        // What: `return Err(format!(...))` builds the refusal text.
        // Why:  the caller reports the same sentence today's program reports.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // throw new Error(`an empty repository to ask the remote for commit ${commit} could not be made: ${gitFailureWordsOf(made)}`);
        // ```
        return Err(format!(
            "an empty repository to ask the remote for commit {commit} could not be made: {}",
            git_failure_words_of(&made)
        ));
    }
    // What: `vec![...]` holds the words of the fetch of one commit alone.
    // Why:  depth one, no tags, no folder listings and no file contents.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const fetched = await gitQueryOf({ args: ['fetch', '--quiet', '--depth=1', '--filter=tree:0', '--no-tags', remoteUrl, commit], root: folder });
    // ```
    let fetch_args: Vec<String> = vec![
        String::from("fetch"),
        String::from("--quiet"),
        String::from("--depth=1"),
        String::from("--filter=tree:0"),
        String::from("--no-tags"),
        remote_url.to_owned(),
        commit.to_owned(),
    ];
    // What: `ask_one(..., fresh_bare_folder, ...)` fetches the commit from the remote.
    // Why:  the remote's answer proves whether it serves this commit.
    let fetched: GitAnswer = ask_one(
        ask_git,
        fresh_bare_folder,
        fetch_args.as_slice(),
        GIT_QUERY_TIMEOUT_MS,
    )?;
    // What: `fetched.status == 0` is true when the fetch succeeded.
    // Why:  a successful fetch proves the remote holds the commit.
    if fetched.status == 0 {
        // What: `return Ok(PublishedAtRemote::Published)` answers that the remote holds it.
        // Why:  the commit is pushed.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return true;
        // ```
        return Ok(PublishedAtRemote::Published);
    }
    // What: `fetched.ended_after_ms.is_some()` is true when the fetch passed its limit.
    // Why:  today's program then treats the remote as not answering.
    if fetched.ended_after_ms.is_some() {
        // What: `return Ok(PublishedAtRemote::Unanswered)` answers that the remote did not answer.
        // Why:  the caller refuses naming the remote.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return REMOTE_UNANSWERED;
        // ```
        return Ok(PublishedAtRemote::Unanswered);
    }
    // What: `remote_refs_of(fresh_bare_folder, remote_url, ask_git)` asks the remote's refs after a failed fetch.
    // Why:  a failed listing is unanswered, while an answered one proves the commit not published.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return (await remoteRefsOf({ remote: remoteUrl, root: folder })) === REMOTE_UNANSWERED ? REMOTE_UNANSWERED : false;
    // ```
    return match remote_refs_of(fresh_bare_folder, remote_url, ask_git)? {
        // What: `RemoteRefs::Unanswered` is the arm where the listing failed.
        // Why:  the remote then did not answer at all.
        RemoteRefs::Unanswered => Ok(PublishedAtRemote::Unanswered),
        // What: `RemoteRefs::Answered(_)` is the arm where the remote answered.
        // Why:  its answer does not hold the commit.
        RemoteRefs::Answered(_shas) => Ok(PublishedAtRemote::NotPublished),
    };
}

/// Whether the remote's answered refs or its answer to a fetch of the commit prove the commit is published.
/// What:
///     `fn is_published_at_remote_of(root, commit, remote_url, shas, fresh_bare_folder, ask_git)`
///     answers published when the commit is an answered tip or an answered tip
///     reaches it in this checkout's objects,
///     and otherwise fetches the commit itself at the anonymous URL
///     inside the caller's fresh empty bare folder.
///     Its sibling is the ref listing,
///     which only answers the remote's tips.
/// Why:
///     The run may only check out a commit the remote can serve.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function isPublishedAtRemoteOf({ root, commit, remoteUrl, shas }): Promise<boolean | typeof REMOTE_UNANSWERED> { ... }
/// ```
pub fn is_published_at_remote_of(
    root: &str,
    commit: &str,
    remote_url: &str,
    shas: &[String],
    fresh_bare_folder: &str,
    ask_git: AskGit<'_>,
) -> Result<PublishedAtRemote, String> {
    // What: `.iter().any(|sha| sha == commit)` tests whether the commit is a listed tip.
    // Why:  a remote ref at the commit proves it is published with no more questions.
    if shas.iter().any(|sha| sha == commit) {
        // What: `return Ok(PublishedAtRemote::Published)` answers that the commit is published.
        // Why:  the caller takes this commit.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (shas.has(commit)) return true;
        // ```
        return Ok(PublishedAtRemote::Published);
    }
    // What: `shas.is_empty()` is true when the remote listed no refs.
    // Why:  no tip can reach the commit and the fetch is not asked.
    if shas.is_empty() {
        // What: `return Ok(PublishedAtRemote::NotPublished)` answers that the commit is not published.
        // Why:  the caller refuses with the push command.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (tips.length === 0) return false;
        // ```
        return Ok(PublishedAtRemote::NotPublished);
    }
    // What: `any_tip_reaches_commit_of(root, commit, shas, ask_git)` asks the ancestry of every tip.
    // Why:  a tip this checkout shows reaching the commit proves it is published.
    if any_tip_reaches_commit_of(root, commit, shas, ask_git)? {
        // What: `return Ok(PublishedAtRemote::Published)` answers that the commit is published.
        // Why:  the caller takes this commit.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (await anyTipReachesCommitOf({ commit, root, tips })) return true;
        // ```
        return Ok(PublishedAtRemote::Published);
    }
    // What: `remote_fetches_commit_of(...)` asks the remote for the commit itself.
    // Why:  the remote may hold the commit without a local tip reaching it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return remoteFetchesCommitOf({ commit, remoteUrl });
    // ```
    return remote_fetches_commit_of(commit, remote_url, fresh_bare_folder, ask_git);
}
