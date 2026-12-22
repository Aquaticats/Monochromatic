//! What:
//!  The branch steps after the worktree is found:
//!  refuse uncommitted changes,
//!  merge main when asked,
//!  read the head commit,
//!  push the branch and wait for publication.
//! Why:
//!  The rented machines fetch the published branch,
//!  so these checks run before any machine exists.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! await assertWorktreeClean({ worktree, environment });
//! await mergeMainIntoBranchIfAsked(...);
//! const head = await headCommitOfWorktree(...);
//! await publishBranchToOrigin(...);
//! ```

/// Import the branch command seam and environment.
use crate::remote_branch_commands::{
    BranchEnvironment,
    RemoteBranchCommands,
};
/// Import the branch refusal type.
use crate::remote_branch_error::RemoteBranchError;
/// Import the shared output tail helper.
use crate::remote_branch_worktree::output_tail;
/// Import the local clock text for printed lines.
use crate::remote_branch_lines::time_text_of_milliseconds;
/// Import JavaScript UTF-16 slicing.
use crate::module_index_text_units::js_slice;
/// Import JavaScript whitespace trimming.
use crate::rented_options_javascript_text::trim_javascript_whitespace;

/// How long the check waits for the pushed branch to appear on GitHub,
/// in milliseconds.
pub const PUBLISH_DEADLINE_MS: i64 = 300_000;
/// How long the check sleeps between two looks at GitHub,
/// in milliseconds.
pub const PUBLISH_INTERVAL_MS: u64 = 3_000;
/// How many characters of a failed command's output one line keeps.
const COMMAND_TAIL_WIDTH: isize = 200;
/// How many characters of the changed worktree's status the refusal shows.
const WORKTREE_CHANGES_WIDTH: isize = 300;
/// How many characters of a commit hash identify one commit.
const COMMIT_HASH_WIDTH: isize = 40;

/// The changed paths one worktree's status lists,
/// ignoring the Pants work folder.
pub fn worktree_changes_of(
    commands: &dyn RemoteBranchCommands,
    worktree: &str,
    environment: &BranchEnvironment,
) -> Result<String, RemoteBranchError> {
    // What: `answer` is `git status --short` in the branch worktree.
    // Why:  the check refuses any uncommitted change before machines run.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const answer = await gitOf({ root: worktree, args: ['--no-optional-locks', 'status', '--short'], environment });
    // ```
    let answer = commands.git(
        worktree,
        &["--no-optional-locks", "status", "--short"],
        environment,
    );
    if answer.status != 0 {
        let tail: String = output_tail(
            answer.stdout.as_str(),
            answer.stderr.as_str(),
            COMMAND_TAIL_WIDTH,
        );
        return Err(RemoteBranchError::rented_machine(format!(
            "git status --short failed in '{worktree}': {tail}"
        )));
    }
    // What: `trimmed` is the whole status text without surrounding JavaScript whitespace.
    // Why:  the lines are filtered without the Pants ignored folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const lines = answer.stdout.trim().split('\n');
    // ```
    let trimmed: &str = trim_javascript_whitespace(answer.stdout.as_str());
    let mut kept: Vec<String> = Vec::new();
    for line in trimmed.split('\n') {
        let plain: &str = trim_javascript_whitespace(line);
        if plain != "?? .pants.d/" {
            kept.push(line.to_owned());
        }
    }
    let joined: String = kept.join("\n");
    return Ok(trim_javascript_whitespace(joined.as_str()).to_owned());
}

/// Refuse a worktree that holds changes nobody committed.
pub fn assert_worktree_clean(
    commands: &dyn RemoteBranchCommands,
    worktree: &str,
    environment: &BranchEnvironment,
) -> Result<(), RemoteBranchError> {
    // What: `changes` is the filtered status text.
    // Why:  any remaining text means an uncommitted change exists.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const changes = await worktreeChangesOf({ worktree, environment });
    // ```
    let changes: String = worktree_changes_of(commands, worktree, environment)?;
    if !changes.is_empty() {
        return Err(RemoteBranchError::rented_machine(format!(
            "the worktree holds changes nobody committed: {}",
            js_slice(changes.as_str(), 0, WORKTREE_CHANGES_WIDTH)
        )));
    }
    return Ok(());
}

/// Merge main into the branch when asked and refuse a conflicted merge.
pub fn merge_main_into_branch_if_asked(
    commands: &dyn RemoteBranchCommands,
    worktree: &str,
    merge_main: bool,
    environment: &BranchEnvironment,
    print: &dyn Fn(String),
    now: &mut dyn FnMut() -> i64,
) -> Result<(), RemoteBranchError> {
    if !merge_main {
        return Ok(());
    }
    // What: `merged` is Git's answer to merging main.
    // Why:  the printed line carries its status and failure tail.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const merged = await gitOf({ root: worktree, args: ['merge', '--no-edit', 'main'], environment });
    // ```
    let merged = commands.git(
        worktree,
        &["merge", "--no-edit", "main"],
        environment,
    );
    // What: `tail` is empty on success and the last output characters otherwise.
    // Why:  the printed line shows Git's reason only for a failed merge.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const tail = merged.status === 0 ? '' : `${merged.stdout}${merged.stderr}`.trim().slice(-200);
    // ```
    let tail: String = if merged.status == 0 {
        String::new()
    } else {
        let combined: String = format!("{}{}", merged.stdout, merged.stderr);
        let trimmed: &str = trim_javascript_whitespace(combined.as_str());
        js_slice(trimmed, -COMMAND_TAIL_WIDTH, isize::MAX)
    };
    // What: `time_text` is the local clock text stamped on the merge line.
    // Why:  every printed line starts with the local time.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // timeTextOf({ date: new Date(now()) });
    // ```
    let time_text: String = time_text_of_milliseconds(now());
    print(format!(
        "{time_text} main into the branch: exit {} {tail}",
        merged.status
    ));
    if merged.status != 0 {
        // What: `conflicts` lists the unmerged paths.
        // Why:  the refusal names files a person must settle by hand.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const conflicts = await gitOf({ root: worktree, args: ['diff', '--name-only', '--diff-filter=U'], environment });
        // ```
        let conflicts = commands.git(
            worktree,
            &["diff", "--name-only", "--diff-filter=U"],
            environment,
        );
        return Err(RemoteBranchError::rented_machine(format!(
            "to settle by hand: {}",
            conflicts.stdout
        )));
    }
    return Ok(());
}

/// The full commit the worktree stands at.
pub fn head_commit_of_worktree(
    commands: &dyn RemoteBranchCommands,
    worktree: &str,
    environment: &BranchEnvironment,
) -> Result<String, RemoteBranchError> {
    // What: `answer` is `git rev-parse HEAD`.
    // Why:  the full commit the machines fetch is this answer.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const answer = await gitOf({ root: worktree, args: ['rev-parse', 'HEAD'], environment });
    // ```
    let answer = commands.git(worktree, &["rev-parse", "HEAD"], environment);
    if answer.status != 0 {
        let tail: String = output_tail(
            answer.stdout.as_str(),
            answer.stderr.as_str(),
            COMMAND_TAIL_WIDTH,
        );
        return Err(RemoteBranchError::rented_machine(format!(
            "git rev-parse HEAD failed in '{worktree}': {tail}"
        )));
    }
    return Ok(trim_javascript_whitespace(answer.stdout.as_str()).to_owned());
}

/// Wait until the remote's branch carries one full commit.
pub fn wait_for_published_of(
    head: &str,
    read_remote: &mut dyn FnMut() -> String,
    sleep: &mut dyn FnMut(u64),
    now: &mut dyn FnMut() -> i64,
) -> Result<(), RemoteBranchError> {
    // What: `end` is the moment the wait gives up.
    // Why:  the scratch script gave the publication wait five minutes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const end = now() + PUBLISH_DEADLINE_MS;
    // ```
    let end: i64 = now() + PUBLISH_DEADLINE_MS;
    loop {
        // What: `remote` is the remote's branch head answer.
        // Why:  equality with head ends the wait.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // while ((await readRemote()) !== head) { ... }
        // ```
        let remote: String = read_remote();
        if remote == head {
            return Ok(());
        }
        if now() > end {
            return Err(RemoteBranchError::rented_machine(
                "the branch has not reached GitHub",
            ));
        }
        sleep(PUBLISH_INTERVAL_MS);
    }
}

/// Push the branch to origin when origin lacks its head,
/// then wait for publication.
pub fn publish_branch_to_origin(
    commands: &dyn RemoteBranchCommands,
    worktree: &str,
    branch: &str,
    head: &str,
    environment: &BranchEnvironment,
    print: &dyn Fn(String),
    now: &mut dyn FnMut() -> i64,
    sleep: &mut dyn FnMut(u64),
) -> Result<(), RemoteBranchError> {
    // What: `read_remote` asks origin for the branch ref's first forty characters.
    // Why:  Git prints the hash and ref on one `ls-remote` line.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // async function remoteHeadOf() {
    //   const listed = await gitOf({ root: worktree, args: ['ls-remote', 'origin', `refs/heads/${branch}`], environment });
    //   return listed.stdout.slice(0, 40);
    // }
    // ```
    let mut read_remote = || -> String {
        let ref_word: String = format!("refs/heads/{branch}");
        let listed = commands.git(
            worktree,
            &["ls-remote", "origin", ref_word.as_str()],
            environment,
        );
        return js_slice(listed.stdout.as_str(), 0, COMMIT_HASH_WIDTH);
    };
    // What: `remote_before` is origin's current branch answer.
    // Why:  a matching hash needs no push.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if ((await remoteHeadOf()) !== head) { ... }
    // ```
    let remote_before: String = read_remote();
    if remote_before != head {
        // What: `refspec` pushes this local branch to the same remote branch.
        // Why:  the branch is named explicitly rather than through push defaults.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // `refs/heads/${branch}:refs/heads/${branch}`
        // ```
        let refspec: String = format!(
            "refs/heads/{branch}:refs/heads/{branch}"
        );
        let pushed = commands.git(
            worktree,
            &["push", "origin", refspec.as_str()],
            environment,
        );
        // What: `tail` is empty on success and the failed push's last output.
        // Why:  the pushed line names Git's refusal when the push failed.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const tail = pushed.status === 0 ? '' : `${pushed.stdout}${pushed.stderr}`.trim().slice(-200);
        // ```
        let tail: String = if pushed.status == 0 {
            String::new()
        } else {
            let combined: String = format!("{}{}", pushed.stdout, pushed.stderr);
            let trimmed: &str = trim_javascript_whitespace(combined.as_str());
            js_slice(trimmed, -COMMAND_TAIL_WIDTH, isize::MAX)
        };
        let time_text: String = time_text_of_milliseconds(now());
        print(format!(
            "{time_text} pushed the branch: exit {} {tail}",
            pushed.status
        ));
    }
    // What: `wait_for_published_of` waits until origin answers with the full head.
    // Why:  a rented machine fetches the published commit.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await waitForPublishedOf({ head, readRemote: remoteHeadOf, sleep, now });
    // ```
    wait_for_published_of(head, &mut read_remote, sleep, now)?;
    let time_text: String = time_text_of_milliseconds(now());
    print(format!("{time_text} the branch is on GitHub"));
    return Ok(());
}
