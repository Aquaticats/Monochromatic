//! Which commit a run works on,
//! from what Git answered about the folder and its remote,
//! and why a folder is refused.
//!
//! This file replaces `package/mvm/cli/src/backend/run-commit/commit-source.ts`.

/// Import the Git answer type,
/// runner type,
/// limits and failure words.
/// What:
///     `AskGit` is the borrowed Git runner,
///     `GitAnswer` owns one answer,
///     `git_failure_words_of` quotes a failed ask,
///     and the two limits bound the status and the other questions.
///     Their siblings are the cuts in the text file,
///     which this file needs only through those names.
/// Why:
///     The status question has its own long limit,
///     and every other question uses the short one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { GIT_STATUS_TIMEOUT_MS, gitFailureWordsOf, gitQueryOf } from './commit-git-query.ts';
/// ```
use crate::the_pushed_commit::git_answer::{
    AskGit,
    GIT_QUERY_TIMEOUT_MS,
    GIT_STATUS_TIMEOUT_MS,
    GitAnswer,
    git_failure_words_of,
};
/// Import the remote's anonymous URL and push command.
/// What:
///     `anonymous_remote_url_of` rewrites a configured URL to one with no credential,
///     and `AnonymousRemoteUrl` is its answer or refusal.
///     Their sibling is the push command,
///     which this file asks from the push-command file.
/// Why:
///     The commit source carries the anonymous URL,
///     and a wrong remote URL is refused before any remote question.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { anonymousRemoteUrlOf } from './commit-remote.ts';
/// ```
use crate::the_pushed_commit::remote_url::{
    AnonymousRemoteUrl,
    anonymous_remote_url_of,
};
/// Import the push command for the unpublished refusal.
/// What:
///     `push_command_of` names the branch push or the commit refspec push.
///     Its sibling is the anonymous URL,
///     which names where the commit is fetched from.
/// Why:
///     An unpublished commit's refusal tells the person the exact command.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { pushCommandOf } from './commit-remote.ts';
/// ```
use crate::the_pushed_commit::remote_url::push_command_of;
/// Import the Git questions about the remote,
/// its refs and the branch.
/// What:
///     `remote_name_of`,
/// `remote_url_of` and `remote_refs_of` ask the remote,
///     `branch_holding_of` names a local branch holding the commit,
///     `is_published_at_remote_of` and `PublishedAtRemote` decide publication,
///     and `RemoteRefs` is the ref-listing answer.
///     Their siblings are the cuts and hash tests in the text file,
///     which this file needs for the status lines and commit hash.
/// Why:
///     The preflight walks exactly these questions in today's order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { branchHoldingOf, NO_BRANCH, remoteNameOf, remoteRefsOf, remoteUrlOf, REMOTE_UNANSWERED } from './commit-remote.ts';
/// import { isPublishedAtRemoteOf } from './commit-published-at-remote.ts';
/// ```
use crate::the_pushed_commit::remote_questions::{
    PublishedAtRemote,
    RemoteRefs,
    branch_holding_of,
    is_published_at_remote_of,
    remote_name_of,
    remote_refs_of,
    remote_url_of,
};
/// Import the JavaScript-style trimming and the full-hash test.
/// What:
///     `js_trim` cuts JavaScript whitespace and `is_full_commit_hash_of` tests a
///     full lowercase hash.
///     Their siblings are the first-word cut and the long-output quote,
///     which this file does not need.
/// Why:
///     The commit hash and branch name are read from trimmed answers,
///     and the hash must be 40 or 64 lowercase hex digits.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // String.prototype.trim and isFullCommitHashOf
/// ```
use crate::the_pushed_commit::text_and_hashes::{
    is_full_commit_hash_of,
    js_trim,
};

/// One commit a machine can fetch from its anonymous remote.
/// What:
///     `CommitSource` holds the full commit hash and the anonymous remote URL.
///     Its siblings are the configured URL and a bare hash,
///     which lacks the other part.
/// Why:
///     The plan hands both to the machine's checkout script.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type CommitSource = { readonly commit: string; readonly remoteUrl: string };
/// ```
pub struct CommitSource {
    /// What:
    ///     `commit` owns the full hash the machine checks before running anything.
    /// Why:
    ///     The checkout script verifies this exact commit.
    pub commit: String,
    /// What:
    ///     `remote_url` owns the remote URL without credentials,
    ///     query or fragment.
    /// Why:
    ///     The machine fetches the commit from this URL with no sign-in.
    pub remote_url: String,
}

/// What `git status --porcelain` writes before the name of something nobody tracks.
/// What:
///     This is today's `UNTRACKED_MARK` value from
///     `package/mvm/cli/src/backend/run-commit/commit-source.ts:54`.
///     Its sibling is a tracked change's mark,
///     which is not this text.
/// Why:
///     Only an untracked folder line can be stale in Git's cache.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const UNTRACKED_MARK = '?? ';
/// ```
const UNTRACKED_MARK: &str = "?? ";

/// Reads the folder a status line lists as untracked.
/// What:
///     `fn untracked_folder_in(line: &str) -> &str` borrows the folder text
///     between the untracked mark and the closing slash,
///     or empty text when the line names no folder.
///     Its siblings are a tracked change line and an untracked file line,
///     neither of which ends in a slash.
/// Why:
///     Only a folder entry of Git's status answer can be stale.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function untrackedFolderIn(line: string): string { ... }
/// ```
fn untracked_folder_in(line: &str) -> &str {
    // What: `line.starts_with(UNTRACKED_MARK)` tests the untracked mark.
    // Why:  only an untracked line names a folder this way.
    if !line.starts_with(UNTRACKED_MARK) {
        // What: `return ""` answers that the line names no untracked folder.
        // Why:  the caller filters those empty answers out.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return '';
        // ```
        return "";
    }
    // What: `line.ends_with('/')` tests for Git's folder slash.
    // Why:  an untracked file line has no closing slash.
    if !line.ends_with('/') {
        // What: `return ""` answers that the line names no untracked folder.
        // Why:  the caller filters those empty answers out.
        return "";
    }
    // What: `&line[UNTRACKED_MARK.len()..line.len() - 1]` borrows the folder without
    //       its mark or closing slash.
    // Why:  both ends are ASCII, so the byte cut lands on whole characters.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return line.slice(UNTRACKED_MARK.length, -1);
    // ```
    return &line[UNTRACKED_MARK.len()..line.len() - 1];
}

/// Leaves out of a status answer the folders that hold no new file any more.
/// What:
///     `fn changes_without_stale_folders(lines, root, ask_git)` asks one
///     `git ls-files --others --exclude-standard -z` question over every
///     untracked folder the status named,
///     and keeps only the lines whose folder still holds a listed file.
///     Its sibling is the raw status lines,
///     which may keep a folder Git's stale untracked cache still lists.
/// Why:
///     A deleted folder's stale entry must not refuse a clean worktree.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function changesWithoutStaleFolders({ lines, root }): Promise<readonly string[]> { ... }
/// ```
fn changes_without_stale_folders(
    lines: &[String],
    root: &str,
    ask_git: AskGit<'_>,
) -> Result<Vec<String>, String> {
    // What: `Vec::new()` is the list of folders the status lines name.
    // Why:  one literal pathspec is built for each folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const folders = lines.map(untrackedFolderIn).filter((folder) => folder !== '');
    // ```
    let mut folders: Vec<String> = Vec::new();
    // What: `.iter()` walks each status line.
    // Why:  each line may list an untracked folder.
    for line in lines.iter() {
        // What: `untracked_folder_in(line.as_str())` reads the folder, if any.
        // Why:  a tracked change or a file line names none.
        let folder: &str = untracked_folder_in(line.as_str());
        // What: `!folder.is_empty()` keeps only a named folder.
        // Why:  an empty answer stands for no folder.
        if !folder.is_empty() {
            folders.push(folder.to_owned());
        }
    }
    // What: `folders.is_empty()` is true when no status line names a folder.
    // Why:  then there is no stale cache to check.
    if folders.is_empty() {
        // What: `return Ok(lines.to_vec())` copies every status line as it stands.
        // Why:  the caller sees the changes Git reported.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (folders.length === 0) return lines;
        // ```
        return Ok(lines.to_vec());
    }
    // What: `vec![...]` starts the words of the untracked file question.
    // Why:  each named folder gets one literal pathspec after the separator.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const args = ['--no-literal-pathspecs', 'ls-files', '--others', '--exclude-standard', '-z', '--'];
    // ```
    let mut args: Vec<String> = vec![
        String::from("--no-literal-pathspecs"),
        String::from("ls-files"),
        String::from("--others"),
        String::from("--exclude-standard"),
        String::from("-z"),
        String::from("--"),
    ];
    // What: `.iter()` walks each folder in status line order.
    // Why:  today's program names the pathspecs in that order.
    for folder in folders.iter() {
        // What: `format!(":(top,literal){folder}")` names the folder literally from the top.
        // Why:  a folder name with glob characters is matched as itself.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // args.push(`:(top,literal)${folder}`);
        // ```
        args.push(format!(":(top,literal){folder}"));
    }
    // What: `args.to_vec()` copies the words into one owned list.
    // Why:  the runner takes one borrowed list here.
    let words: Vec<String> = args.to_vec();
    // What: `ask_git(root, words.as_slice(), None, GIT_STATUS_TIMEOUT_MS)` asks the question.
    // Why:  this question walks untracked files and gets the status limit.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const live = await gitQueryOf({ args, longestMs: GIT_STATUS_TIMEOUT_MS, root });
    // ```
    let live: GitAnswer = ask_git(root, words.as_slice(), None, GIT_STATUS_TIMEOUT_MS)?;
    // What: `live.status != 0` is true when the question failed.
    // Why:  today's program keeps every line when it cannot tell what is stale.
    if live.status != 0 {
        // What: `return Ok(lines.to_vec())` copies every status line as it stands.
        // Why:  a failed question keeps every line, as today's program does.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (live.status !== 0) return lines;
        // ```
        return Ok(lines.to_vec());
    }
    // What: `.split('\0')` yields each listed file path.
    // Why:  the `-z` option separates paths with null bytes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const files = live.stdout.split('\0');
    // ```
    let files: Vec<&str> = live.stdout.split('\0').collect();
    // What: `Vec::new()` is the list of status lines that still stand.
    // Why:  a stale folder line is left out of it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return lines.filter((line) => { ... });
    // ```
    let mut kept: Vec<String> = Vec::new();
    // What: `.iter()` walks each status line.
    // Why:  each line is kept or dropped by its folder.
    for line in lines.iter() {
        // What: `untracked_folder_in(line.as_str())` reads the line's folder, if any.
        // Why:  a line naming no folder always stands.
        let folder: &str = untracked_folder_in(line.as_str());
        // What: `folder.is_empty()` names a line that always stands.
        // Why:  only an untracked folder line can be stale.
        if folder.is_empty() {
            kept.push(line.clone());
            continue;
        }
        // What: `format!("{folder}/")` is the prefix of every file below that folder.
        // Why:  a listed file proving the folder alive starts with it.
        let prefix: String = format!("{folder}/");
        // What: `.iter().any(|path| path.starts_with(prefix.as_str()))` tests for a live file.
        // Why:  one listed file below the folder keeps its status line.
        if files.iter().any(|path| path.starts_with(prefix.as_str())) {
            kept.push(line.clone());
        }
    }
    // What: `return Ok(kept)` answers the status lines that still stand.
    // Why:  the caller refuses only when a real change remains.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return kept;
    // ```
    return Ok(kept);
}

/// Reads the worktree's or a named revision's commit and the anonymous remote URL
/// the machine fetches it from.
/// What:
///     `fn commit_source_of(revision, root, fresh_bare_folder, ask_git)` refuses
///     a dirty worktree without a named revision,
///     refuses a revision that names no full commit,
/// a worktree with no remote,
///     a remote URL that cannot be fetched anonymously,
/// a remote that did not answer,
///     and a commit the remote does not hold,
///     with today's exact sentences.
///     Its sibling is the plan,
///     which reads this source and then the other plan fields.
/// Why:
///     Only a pushed commit can be fetched and checked out on the machine.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function commitSourceOf({ commit, root }): Promise<CommitSource> { ... }
/// ```
pub fn commit_source_of(
    revision: Option<&str>,
    root: &str,
    fresh_bare_folder: &str,
    ask_git: AskGit<'_>,
) -> Result<CommitSource, String> {
    // What: `revision.is_none()` is true when the caller named no revision.
    // Why:  only then does the status question run and a dirty worktree refuse.
    if revision.is_none() {
        // What: `vec![...]` holds the words of the worktree status question.
        // Why:  normal untracked listing is what today's program asks for.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const args = ['status', '--porcelain', '--untracked-files=normal'];
        // ```
        let args: Vec<String> = vec![
            String::from("status"),
            String::from("--porcelain"),
            String::from("--untracked-files=normal"),
        ];
        // What: `args.to_vec()` copies the words for the runner.
        // Why:  the runner takes one borrowed list.
        let words: Vec<String> = args.to_vec();
        // What: `ask_git(root, words.as_slice(), None, GIT_STATUS_TIMEOUT_MS)` asks the status.
        // Why:  the status question gets the long worktree limit.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const status = await gitQueryOf({ args, longestMs: GIT_STATUS_TIMEOUT_MS, root });
        // ```
        let status: GitAnswer =
            ask_git(root, words.as_slice(), None, GIT_STATUS_TIMEOUT_MS)?;
        // What: `status.status != 0` is true when Git could not read the worktree.
        // Why:  the refusal names the folder and quotes Git's own words.
        if status.status != 0 {
            // What: `return Err(format!(...))` builds the exact refusal sentence.
            // Why:  the person learns why no machine is made.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // throw new Error(`the worktree at '${root}' could not be read by git status, so no machine is made: ${gitFailureWordsOf(status)}`);
            // ```
            return Err(format!(
                "the worktree at '{root}' could not be read by git status, so no machine is made: {}",
                git_failure_words_of(&status)
            ));
        }
        // What: `Vec::new()` holds each non-empty line of the status answer.
        // Why:  the stale-folder check reads the lines.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const lines = status.stdout.split('\n').filter((line) => line !== '');
        // ```
        let mut lines: Vec<String> = Vec::new();
        // What: `.split('\n')` cuts the status answer into lines.
        // Why:  Git prints one change per line.
        for line in status.stdout.split('\n') {
            // What: `!line.is_empty()` keeps only lines with text.
            // Why:  the trailing newline makes one empty line.
            if !line.is_empty() {
                lines.push(line.to_owned());
            }
        }
        // What: `changes_without_stale_folders(lines.as_slice(), root, ask_git)?` filters stale folders.
        // Why:  only real changes refuse the worktree.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const changes = await changesWithoutStaleFolders({ lines, root });
        // ```
        let changes: Vec<String> =
            changes_without_stale_folders(lines.as_slice(), root, ask_git)?;
        // What: `!changes.is_empty()` is true when a real change stands.
        // Why:  the machine can only check out a pushed commit.
        if !changes.is_empty() {
            // What: `return Err(String::from(...))` builds the exact dirty refusal sentence.
            // Why:  the person is told to commit and push or clean the worktree.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // throw new Error(`the worktree at '${root}' has changes that are not committed, and only a pushed commit is checked out on the machine: commit and push the changes, or clean the worktree, then run this again`);
            // ```
            return Err(format!(
                "the worktree at '{root}' has changes that are not committed, and only a pushed commit is checked out on the machine: commit and push the changes, or clean the worktree, then run this again"
            ));
        }
    }
    // What: `revision.is_none()` chooses the words that read HEAD.
    // Why:  a named revision gets the end-of-options form so a leading dash stays a revision.
    let args: Vec<String> = match revision {
        // What: `None` is the arm for the worktree's own HEAD.
        // Why:  HEAD is verified as a commit without options.
        None => vec![
            String::from("rev-parse"),
            String::from("--verify"),
            String::from("HEAD^{commit}"),
        ],
        // What: `Some(rev)` is the arm for a named revision.
        // Why:  the end-of-options marker keeps a hostile revision from being read as an option.
        Some(rev) => vec![
            String::from("rev-parse"),
            String::from("--verify"),
            String::from("--end-of-options"),
            format!("{rev}^{{commit}}"),
        ],
    };
    // What: `args.to_vec()` copies the words for the runner.
    // Why:  the runner takes one borrowed list.
    let words: Vec<String> = args.to_vec();
    // What: `ask_git(root, words.as_slice(), None, GIT_QUERY_TIMEOUT_MS)` asks the commit query.
    // Why:  every question other than status gets the short limit.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const head = await gitQueryOf({ args, root });
    // ```
    let head: GitAnswer = ask_git(root, words.as_slice(), None, GIT_QUERY_TIMEOUT_MS)?;
    // What: `js_trim(head.stdout.as_str()).to_owned()` copies the trimmed hash Git printed.
    // Why:  the hash is checked and named in refusals.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const commit = head.stdout.trim();
    // ```
    let commit: String = js_trim(head.stdout.as_str()).to_owned();
    // What: `head.status != 0 || !is_full_commit_hash_of(commit.as_str())` names a failed read.
    // Why:  a short hash or a non-hash cannot be checked out safely.
    if head.status != 0 || !is_full_commit_hash_of(commit.as_str()) {
        // What: `revision.is_none()` chooses the refusal for HEAD.
        // Why:  today's program names HEAD or the revision in its sentence.
        if revision.is_none() {
            // What: `return Err(format!(...))` builds the exact HEAD refusal sentence.
            // Why:  the person learns the worktree names no full commit.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // throw new Error(`the worktree at '${root}' names no full commit at HEAD, so no machine is made`);
            // ```
            return Err(format!(
                "the worktree at '{root}' names no full commit at HEAD, so no machine is made"
            ));
        }
        // What: `let revision_text = revision.unwrap_or_default()` reads the named revision for the sentence.
        // Why:  the refusal names the revision the caller gave.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // throw new Error(`the revision '${revision}' names no full commit in the worktree at '${root}', so no machine is made: ${gitFailureWordsOf(head)}`);
        // ```
        let revision_text: &str = revision.unwrap_or_default();
        return Err(format!(
            "the revision '{revision_text}' names no full commit in the worktree at '{root}', so no machine is made: {}",
            git_failure_words_of(&head)
        ));
    }
    // What: `vec![...]` holds the words of the branch query.
    // Why:  the current branch names the remote a push would use.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const branchAnswer = await gitQueryOf({ args: ['symbolic-ref', '--quiet', '--short', 'HEAD'], root });
    // ```
    let branch_args: Vec<String> = vec![
        String::from("symbolic-ref"),
        String::from("--quiet"),
        String::from("--short"),
        String::from("HEAD"),
    ];
    // What: `branch_args.to_vec()` copies the words for the runner.
    // Why:  the runner takes one borrowed list.
    let branch_words: Vec<String> = branch_args.to_vec();
    // What: `ask_git(root, branch_words.as_slice(), None, GIT_QUERY_TIMEOUT_MS)` asks the branch query.
    // Why:  a detached HEAD fails this query and names no branch.
    let branch_answer: GitAnswer =
        ask_git(root, branch_words.as_slice(), None, GIT_QUERY_TIMEOUT_MS)?;
    // What: `branch_answer.status == 0` chooses the trimmed branch name or empty text.
    // Why:  a detached HEAD stands for empty branch text, as today's program reads it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const branch = branchAnswer.status === 0 ? branchAnswer.stdout.trim() : '';
    // ```
    let branch: String = if branch_answer.status == 0 {
        js_trim(branch_answer.stdout.as_str()).to_owned()
    } else {
        String::new()
    };
    // What: `remote_name_of(root, branch.as_str(), ask_git)?` reads the push remote's name.
    // Why:  the remote is named in every later refusal and question.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const remote = await remoteNameOf({ branch, root });
    // ```
    let remote: String = remote_name_of(root, branch.as_str(), ask_git)?;
    // What: `remote.is_empty()` is true when the repository names no remote.
    // Why:  a machine cannot fetch from a repository with no remote.
    if remote.is_empty() {
        // What: `return Err(format!(...))` builds the exact no-remote refusal sentence.
        // Why:  the person learns to add a remote holding the commit.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // throw new Error(`the worktree at '${root}' names no remote, so no machine is made: add a remote that holds the pushed commit`);
        // ```
        return Err(format!(
            "the worktree at '{root}' names no remote, so no machine is made: add a remote that holds the pushed commit"
        ));
    }
    // What: `remote_url_of(root, remote.as_str(), ask_git)?` reads the configured URL.
    // Why:  its anonymous form is what the machine fetches from.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const configuredUrl = await remoteUrlOf({ remote, root });
    // ```
    let configured_url: String = remote_url_of(root, remote.as_str(), ask_git)?;
    // What: `anonymous_remote_url_of(configured_url.as_str())` rewrites or refuses the URL.
    // Why:  a local path or unsupported scheme cannot be fetched by the machine.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const anonymous = anonymousRemoteUrlOf(configuredUrl);
    // ```
    let anonymous_url: String = match anonymous_remote_url_of(configured_url.as_str()) {
        // What: `AnonymousRemoteUrl::Anonymous { url }` unwraps the rewritten URL.
        // Why:  the remote questions and the commit source use it.
        AnonymousRemoteUrl::Anonymous {
            url,
        } => url,
        // What: `AnonymousRemoteUrl::Refused` is the arm for an unfetchable URL.
        // Why:  the refusal names the remote and says no machine is made.
        AnonymousRemoteUrl::Refused => {
            // What: `return Err(format!(...))` builds the exact refusal sentence.
            // Why:  the person learns the remote has no URL a machine can fetch.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // throw new Error(`the remote '${remote}' has no URL that a machine can fetch anonymously, so no machine is made`);
            // ```
            return Err(format!(
                "the remote '{remote}' has no URL that a machine can fetch anonymously, so no machine is made"
            ));
        }
    };
    // What: `remote_refs_of(root, remote.as_str(), ask_git)?` asks the remote's refs.
    // Why:  the refs decide publication without a fetch when they can.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const shas = await remoteRefsOf({ remote, root });
    // ```
    let shas: Vec<String> = match remote_refs_of(root, remote.as_str(), ask_git)? {
        // What: `RemoteRefs::Answered(shas)` unwraps the listed hashes.
        // Why:  the published-commit question reads them as its tips.
        RemoteRefs::Answered(shas) => shas,
        // What: `RemoteRefs::Unanswered` is the arm where the listing failed.
        // Why:  the refusal names the remote that did not answer.
        RemoteRefs::Unanswered => {
            // What: `return Err(format!(...))` builds the exact did-not-answer sentence.
            // Why:  the person learns to check the remote and run again.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // throw new Error(`the remote '${remote}' did not answer, so no machine is made: check the remote and run this again`);
            // ```
            return Err(format!(
                "the remote '{remote}' did not answer, so no machine is made: check the remote and run this again"
            ));
        }
    };
    // What: `is_published_at_remote_of(...)` asks whether the remote proves the commit published.
    // Why:  it may use this checkout's ancestry or fetch the commit itself.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const published = await isPublishedAtRemoteOf({ commit, remoteUrl: anonymous.url, root, shas });
    // ```
    let published: PublishedAtRemote = is_published_at_remote_of(
        root,
        commit.as_str(),
        anonymous_url.as_str(),
        shas.as_slice(),
        fresh_bare_folder,
        ask_git,
    )?;
    // What: `match published` reads the three answers.
    // Why:  unanswered and unpublished get different refusal sentences.
    match published {
        // What: `PublishedAtRemote::Unanswered` is the arm where the fetch did not answer.
        // Why:  today's program names the same did-not-answer refusal.
        PublishedAtRemote::Unanswered => {
            // What: `return Err(format!(...))` builds the exact did-not-answer sentence.
            // Why:  the person learns to check the remote and run again.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (published === REMOTE_UNANSWERED) throw new Error(`the remote '${remote}' did not answer, so no machine is made: check the remote and run this again`);
            // ```
            return Err(format!(
                "the remote '{remote}' did not answer, so no machine is made: check the remote and run this again"
            ));
        }
        // What: `PublishedAtRemote::Published` is the arm where the remote holds the commit.
        // Why:  the preflight succeeds with the commit and its anonymous URL.
        PublishedAtRemote::Published => {
            // What: `return Ok(CommitSource { ... })` answers both owned texts.
            // Why:  the plan reads the commit and remote URL from it.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return { commit, remoteUrl: anonymous.url };
            // ```
            return Ok(CommitSource {
                commit,
                remote_url: anonymous_url,
            });
        }
        // What: `PublishedAtRemote::NotPublished` is the arm where the remote does not hold the commit.
        // Why:  the refusal names the branch or commit push command.
        PublishedAtRemote::NotPublished => {
            // What: `branch_holding_of(root, commit.as_str(), ask_git)?` asks for a local branch holding the commit.
            // Why:  the push command prefers that branch over the current one.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const holding = await branchHoldingOf({ commit, root });
            // ```
            let holding: Option<String> =
                branch_holding_of(root, commit.as_str(), ask_git)?;
            // What: `holding.unwrap_or_else(|| branch.clone())` picks the holding branch or the current branch.
            // Why:  a commit no local branch holds pushes its own refspec only when the branch is empty.
            let push_branch: String = match holding {
                // What: `Some(name)` unwraps the branch that holds the commit.
                // Why:  the push command names that branch.
                Some(name) => name,
                // What: `None` is the arm where no branch holds the commit.
                // Why:  the push command then names main's branch as today's program does.
                None => branch,
            };
            // What: `push_command_of(...)` builds the exact push command.
            // Why:  same branch as today's program, same command.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const push = pushCommandOf({ branch: holding === NO_BRANCH ? branch : holding, commit, remote });
            // ```
            let push: String =
                push_command_of(remote.as_str(), commit.as_str(), push_branch.as_str());
            // What: `return Err(format!(...))` builds the exact unpublished refusal sentence.
            // Why:  the person learns the exact command that pushes the commit.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // throw new Error(`the commit ${commit} is not pushed to '${remote}', so no machine is made: push it with '${push}' and run this again`);
            // ```
            return Err(format!(
                "the commit {commit} is not pushed to '{remote}', so no machine is made: push it with '{push}' and run this again"
            ));
        }
    }
}

/// The full machine name a provider knows one unprefixed name by.
/// What:
///     `fn full_machine_name_of(name: &str, prefix: &str) -> String` answers
///     the prefix followed by the name.
///     Its siblings are the bare name and the prefixed name built by a provider,
///     which this provider-free folder cannot name.
/// Why:
///     Today's `fullBeamNameOf` joins `mvm-` in front of a name;
///     the provider side hands that prefix in as an argument,
///     so no provider name stands in this folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function fullBeamNameOf(name: string): string { return `${VM_PREFIX}${name}`; }
/// ```
pub fn full_machine_name_of(
    name: &str,
    prefix: &str,
) -> String {
    // What: `format!("{prefix}{name}")` builds the owned prefixed name.
    // Why:  the provider validates and creates a machine by this full name.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return `${VM_PREFIX}${name}`;
    // ```
    return format!("{prefix}{name}");
}
