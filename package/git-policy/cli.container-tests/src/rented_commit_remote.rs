//! What:
//!  The host's reads of a worktree's remote name,
//!  the branch that holds its commit,
//!  and the push command.
//! Why:
//!  The remote follows Git's own push order:
//!  the branch's `pushRemote`,
//!  then `remote.pushDefault`,
//!  then the branch's `remote`,
//!  and finally `origin` or the only remote the repository holds.
//!  A refusal names a plain `git push` command a person can run.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! await remoteNameOf({ root }); // string | NOT_FOUND
//! ```

/// Import the setting lookup that returns nothing when a key is absent.
use git_policy_rented_try::rented_commit_git_query::GitQueries;
/// Import the record one Git query answers with,
/// its exit status and its printed standard output.
/// What:
///     `GitQueryOutcome` is what a `GitQueries` implementation hands back for one command.
///     Its sibling a bare `String` would lose the status that tells a missing branch from a detached one.
/// Why:
///     the branch name is read only when the symbolic-ref query exited zero,
///     so a detached HEAD starts with an empty branch instead of the command's text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type GitQueryOutcome = { status: number; stdout: string };
/// ```
use git_policy_rented_try::rented_commit_git_query::GitQueryOutcome;
/// Import the Git configuration reader that answers nothing for an absent or empty key.
/// What:
///     `git_setting_of` runs `git config --get` for one key and answers its value,
///     or nothing when the key is absent or empty.
///     Its sibling reading the whole configuration would not tell an absent key from an empty one.
/// Why:
///     the remote name follows Git's push order over four keys,
///     and a key that is set but empty must fall through to the next one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const value = await gitSettingOf({ root, key });
/// ```
use git_policy_rented_try::rented_commit_git_query::git_setting_of;

/// The remote a rented call asks about and later names in the push command.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await remoteNameOf({ root }); // string | NOT_FOUND
/// ```
pub fn remote_name_of<G: GitQueries + ?Sized>(
    git: &G,
    root: &str,
) -> Option<String> {
    // What: `query` reads the short current branch name and fails on a detached HEAD.
    // Why:  a detached HEAD has no branch key in the push order.
    let branch_outcome: GitQueryOutcome =
        git.query(root, &["symbolic-ref", "--quiet", "--short", "HEAD"]);
    // What: `let mut` starts the branch name as empty text for a detached HEAD.
    // Why:  branch-specific keys are added only when a branch name is present.
    let mut branch: String = String::new();
    if branch_outcome.status == 0 {
        // What: `trim` borrows the branch name without its newline and `to_string` allocates it.
        // Why:  the name is inserted into two configuration keys.
        branch = branch_outcome.stdout.trim().to_string();
    }
    // What: `Vec::new` builds the ordered list of configuration keys to ask.
    // Why:  the order is Git's push order and decides which named remote wins.
    let mut keys: Vec<String> = Vec::new();
    if !branch.is_empty() {
        keys.push(format!("branch.{branch}.pushRemote"));
    }
    keys.push(String::from("remote.pushDefault"));
    if !branch.is_empty() {
        keys.push(format!("branch.{branch}.remote"));
    }
    for key in &keys {
        let value: Option<String> = git_setting_of(git, root, key.as_str());
        if let Some(named) = value
            && named != "."
        {
            return Some(named);
        }
    }
    // What: `query` lists every remote name one per line.
    // Why:  the fallback is origin when present, or the first remote as Git sorts them.
    let remotes_outcome: GitQueryOutcome = git.query(root, &["remote"]);
    if remotes_outcome.status != 0 {
        return None;
    }
    // What: `Vec::new` holds the non-empty trimmed remote names.
    // Why:  blank lines and padding are not remote names.
    let mut remotes: Vec<String> = Vec::new();
    for line in remotes_outcome.stdout.split('\n') {
        let trimmed: &str = line.trim();
        if !trimmed.is_empty() {
            remotes.push(trimmed.to_string());
        }
    }
    for remote in &remotes {
        if remote == "origin" {
            return Some(String::from("origin"));
        }
    }
    // What: `first` borrows the first remote name or returns no remote; `clone` owns the answer.
    // Why:  the vector is dropped when this function returns.
    let first: &String = remotes.first()?;
    return Some(first.clone());
}

/// A branch that holds a commit,
/// for the command a refusal gives.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await branchHoldingOf({ root, commit }); // string | NOT_FOUND
/// ```
pub fn branch_holding_of<G: GitQueries + ?Sized>(
    git: &G,
    root: &str,
    commit: &str,
) -> Option<String> {
    let current_outcome: GitQueryOutcome =
        git.query(root, &["symbolic-ref", "--quiet", "--short", "HEAD"]);
    let mut current: String = String::new();
    if current_outcome.status == 0 {
        current = current_outcome.stdout.trim().to_string();
    }
    if !current.is_empty() {
        // What: `format!` builds the full local branch ref path Git compares.
        // Why:  `merge-base --is-ancestor` asks whether the branch tip contains the commit.
        let branch_ref: String = format!("refs/heads/{current}");
        let contains_outcome: GitQueryOutcome = git.query(
            root,
            &["merge-base", "--is-ancestor", commit, branch_ref.as_str()],
        );
        if contains_outcome.status == 0 {
            return Some(current);
        }
    }
    // What: `query` lists every local branch whose history contains the commit.
    // Why:  a detached HEAD still names a local branch holding the commit for its push command.
    let branches_outcome: GitQueryOutcome = git.query(
        root,
        &[
            "for-each-ref",
            "--contains",
            commit,
            "--format=%(refname:short)",
            "refs/heads",
        ],
    );
    if branches_outcome.status != 0 {
        return None;
    }
    for line in branches_outcome.stdout.split('\n') {
        let trimmed: &str = line.trim();
        if !trimmed.is_empty() {
            // What: `to_string` allocates the first branch name into the owned answer.
            // Why:  the outcome buffer is dropped when this function returns.
            return Some(trimmed.to_string());
        }
    }
    return None;
}

/// The command a person runs to push the commit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// pushCommandOf({ remote, commit, branch }); // 'git push origin main'
/// ```
pub fn push_command_of(
    remote: &str,
    commit: &str,
    branch: Option<&str>,
) -> String {
    if let Some(branch_name) = branch {
        // What: `format!` builds the plain branch push command.
        // Why:  an existing local branch is the shortest command a person can run.
        return format!("git push {remote} {branch_name}");
    }
    // What: `format!` builds a detached commit push under a rented branch name.
    // Why:  a detached commit has no local branch to name.
    return format!("git push {remote} {commit}:refs/heads/rented-{commit}");
}
