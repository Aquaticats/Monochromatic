//! What:
//!  Whether Git's own record of a remote-tracking reference says a commit has reached it:
//! the remote-tracking reference of the branch's push destination for a held push,
//! and any remote-tracking reference for a failing push's record.
//! Why:
//!  A push record is held until the post-commit gate approves it,
//! and nothing settles it once a later push of the branch has carried its commit.
//! Every command then says the commit is held while `git status` shows it on the remote,
//! so the line and Git disagree for as long as the record exists.
//! The record is settled here,
//! on the proof that Git already holds the commit in the branch's push destination's reference;
//! a failure record is about a commit that may have reached another branch's remote-tracking ref,
//! including one whose branch was deleted,
//! so its question lists every remote-tracking reference,
//! because only the safety of that commit counts.
//!
//! Proof:
//! a command asks no remote.
//! The question is put to the local repository alone:
//! the push settings name the branch the service sends to (under `push.default=simple` a branch tracking
//! another name goes to its own name on its push remote),
//! and the remote-tracking reference of that destination is asked with
//! `git merge-base --is-ancestor <commit> <that ref>`;
//! `git for-each-ref --contains <commit> refs/remotes` asks whether any remote-tracking reference holds it.
//! A remote-tracking ref can lag the remote (a push whose reference update was refused still delivered the commits,
//! and a ref that was never fetched says nothing),
//! so a lagging record leaves the held line standing:
//! that costs a line that is still true of the record and loses nothing,
//! while settling on anything weaker would drop the only word about a commit that is not backed up.
//! No upstream at all,
//! a branch outside `refs/heads`,
//! a Git that cannot be started and a question that fails all answer "nothing is known",
//! and the line stands.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const there = onTheRemote(git, cwd, 'refs/heads/main', commit); // 'there' | 'not-there' | 'unknown'
//! ```

use crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::auto_push_destination_by_push_default::tracking_ref_of_push;
/// Import the settings read from Git's configuration listing for a push's destination.
use crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::auto_push_destination_settings::{
    PushSettings,
    default_branch_of_remote_head,
    names_a_remote,
    push_settings_from_listing_bytes,
};
use crate::running_the_real_git_program::the_word_a_typed_line_names_and_running_git_for_it::transaction_git::run_git;
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::{
    GitContext,
    GitRequest,
};
use std::path::Path;

/// What a command can say about a commit and a remote-tracking reference.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type OnTheRemote = 'there' | 'not-there' | 'unknown';
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum OnTheRemote {
    /// Git's record of the reference contains the commit.
    There,
    /// Git's record of the reference does not contain the commit.
    NotThere,
    /// There is no reference to ask about,
    /// or the question could not be put.
    Unknown,
}

/// What Git's remote-tracking references say about a commit and a branch.
/// Why:
///   A commit on the branch's own destination publishes the branch;
///   only another remote-tracking reference holding it leaves the branch unpublished.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type CommitOnRemotes = { kind: 'on-its-destination' } | { kind: 'on-another-remote-branch'; destination?: string; remoteBranch: string } | { kind: 'on-no-remote-branch' } | { kind: 'unknown' };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum CommitOnRemotes {
    /// The remote-tracking reference of the branch's own push destination contains the commit.
    OnItsDestination,
    /// Another remote-tracking reference contains the commit,
    /// with the branch's own destination when one is known and the other reference's short name.
    OnAnotherRemoteBranch {
        /// The branch's own destination,
        /// as `<remote>/<branch>`.
        destination: Option<String>,
        /// The other remote-tracking reference holding the commit,
        /// as `<remote>/<branch>`.
        remote_branch: String,
    },
    /// No remote-tracking reference of this repository contains the commit.
    OnNoRemoteBranch,
    /// There is no branch to ask about,
    /// or a question could not be put.
    Unknown,
}

/// What:
///  The question a command puts to the repository about a held commit.
/// Why:
///   A record's settlement must not depend on Git being there or on a remote being reachable,
/// and a control must be able to say what Git would have said without a repository.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// interface RemoteRecord { onTheRemote(reference: string, commit: string): OnTheRemote }
/// ```
pub trait RemoteRecord {
    /// Whether the commit is in Git's record of the remote-tracking ref of `reference`'s push destination.
    fn on_the_remote(
        &self,
        reference: &str,
        commit: &str,
    ) -> OnTheRemote;

    /// What:
    ///  Where Git's remote-tracking references hold the commit,
    ///  and whether the branch's own destination holds it.
    /// Why:
    ///   A failure record is about one commit whose branch may have been deleted or may track another branch,
    /// so the branch's own destination and every other remote-tracking reference are told apart;
    /// a caller that cannot ask leaves the question unknown,
    /// and the record is shown as before.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// standingOfCommit(reference: string, commit: string): CommitOnRemotes { return { kind: 'unknown' }; }
    /// ```
    fn standing_of_commit(
        &self,
        _reference: &str,
        _commit: &str,
    ) -> CommitOnRemotes {
        return CommitOnRemotes::Unknown;
    }

    /// What:
    ///  Whether the branch `reference` still exists in this repository.
    /// Why:
    ///   A branch deleted after its work landed has nothing left to publish,
    /// and a caller that cannot tell leaves the answer unknown.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// localBranchExists(reference: string): boolean | undefined { return undefined; }
    /// ```
    fn local_branch_exists(
        &self,
        _reference: &str,
    ) -> Option<bool> {
        return None;
    }
}

/// What:
///  The answer of a repository that is not asked:
/// nothing is known,
/// so nothing is settled.
/// Why:
///   A caller with no Git context,
/// and a control of the line itself,
/// need the held records read exactly as they were before this question existed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const nothingAsked = { onTheRemote: () => 'unknown' };
/// ```
pub struct NothingAsked;

impl RemoteRecord for NothingAsked {
    fn on_the_remote(
        &self,
        _reference: &str,
        _commit: &str,
    ) -> OnTheRemote {
        return OnTheRemote::Unknown;
    }
}

/// What:
///  The question put to the repository with real Git.
/// Why:
///   The proof is Git's own answer about its own refs,
/// never the wrapper's bookkeeping of what it pushed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class GitRemoteRecord { onTheRemote(reference, commit) { ... } }
/// ```
pub struct GitRemoteRecord<'a> {
    /// The Git program and the environment every child receives.
    pub context: &'a GitContext,
    /// The directory the questions are asked in.
    pub cwd: &'a Path,
}

/// What:
///  The remote-tracking ref the service's push of the branch updates,
/// as `<remote>/<branch>`,
/// or nothing when the branch has no upstream or Git cannot name it.
/// Why:
///   The push settings name the branch the service sends to,
///  so the answer is the same destination the push plan asks about
///  (`auto_push_awaiting::plan_named_push_awaiting`),
///  also when the branch's own upstream is another branch's name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const pushTrackingRef = (git, cwd, short) => trackingRefOfPush(`refs/heads/${short}`, settingsFromConfigListing(git(['config', '--list', '-z', '--show-scope'])));
/// ```
fn push_tracking_ref(
    record: &GitRemoteRecord<'_>,
    short: &str,
) -> Option<String> {
    let request: GitRequest =
        GitRequest::new(record.cwd, &["config", "--list", "-z", "--show-scope"]);
    let output = run_git(record.context, &request).ok()?;
    if output.code != Some(0) {
        return None;
    }
    let mut settings: PushSettings =
        push_settings_from_listing_bytes(output.stdout.as_slice(), short)?;
    if names_a_remote(settings.push_remote.as_str()) {
        let reference: String = format!("refs/remotes/{}/HEAD", settings.push_remote);
        let asking: GitRequest =
            GitRequest::new(record.cwd, &["symbolic-ref", "--quiet", reference.as_str()]);
        if let Ok(answer) = run_git(record.context, &asking) {
            settings.remote_default_branch = default_branch_of_remote_head(
                answer.code,
                answer.stdout.as_slice(),
                settings.push_remote.as_str(),
            );
        }
    }
    let branch_ref: String = format!("refs/heads/{short}");
    return tracking_ref_of_push(branch_ref.as_str(), &settings);
}

/// What:
///  Whether one line of Git's listing holds text after trimming.
/// Why:
///   A `for-each-ref` listing that answered zero holds no remote-tracking ref when every line is blank,
/// and a named predicate keeps the answer readable at the call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const lineHasText = (line: string): boolean => line.trim() !== '';
/// ```
fn line_has_text(line: &str) -> bool {
    return !line.trim().is_empty();
}

/// What:
///  Whether `commit` is an ancestor of the ref `of`,
/// asked of Git.
/// Why:
///   `merge-base --is-ancestor` answers with its exit status alone:
/// `0` is yes,
/// `1` is no,
/// and anything else is a question Git could not answer,
/// which must not read as "no".
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const contains = (git, cwd, of, commit) => { const code = git(['merge-base', '--is-ancestor', commit, of]).status; return code === 0 ? 'there' : code === 1 ? 'not-there' : 'unknown'; };
/// ```
fn contains(
    record: &GitRemoteRecord<'_>,
    of: &str,
    commit: &str,
) -> OnTheRemote {
    let request: GitRequest =
        GitRequest::new(record.cwd, &["merge-base", "--is-ancestor", commit, of]);
    let Ok(output) = run_git(record.context, &request) else {
        return OnTheRemote::Unknown;
    };
    return match output.code {
        Some(0) => OnTheRemote::There,
        Some(1) => OnTheRemote::NotThere,
        _ => OnTheRemote::Unknown,
    };
}

impl RemoteRecord for GitRemoteRecord<'_> {
    fn on_the_remote(
        &self,
        reference: &str,
        commit: &str,
    ) -> OnTheRemote {
        let Some(short) = reference.strip_prefix("refs/heads/") else {
            return OnTheRemote::Unknown;
        };
        let Some(destination) = push_tracking_ref(self, short) else {
            return OnTheRemote::Unknown;
        };
        return contains(self, destination.as_str(), commit);
    }

    fn standing_of_commit(
        &self,
        reference: &str,
        commit: &str,
    ) -> CommitOnRemotes {
        let Some(short) = reference.strip_prefix("refs/heads/") else {
            return CommitOnRemotes::Unknown;
        };
        let destination: Option<String> = push_tracking_ref(self, short);
        // What: The refs under `refs/remotes` whose tip contains `commit`.
        // Why:  Git's own reachability answer over every remote-tracking reference,
        //       so another branch's ref or a deleted branch's leftover ref can answer it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const refs = git(['for-each-ref', '--contains', commit, '--format=%(refname)', 'refs/remotes']);
        // ```
        let request: GitRequest = GitRequest::new(
            self.cwd,
            &[
                "for-each-ref",
                "--contains",
                commit,
                "--format=%(refname)",
                "refs/remotes",
            ],
        );
        let Ok(output) = run_git(self.context, &request) else {
            return CommitOnRemotes::Unknown;
        };
        if output.code != Some(0) {
            return CommitOnRemotes::Unknown;
        }
        let mut listed: Vec<String> = Vec::new();
        for line in String::from_utf8_lossy(output.stdout.as_slice()).lines() {
            if line_has_text(line) {
                listed.push(line.to_owned());
            }
        }
        if let Some(destination_ref) = destination.as_deref() {
            let full: String = format!("refs/remotes/{destination_ref}");
            for refname in &listed {
                if refname == &full {
                    return CommitOnRemotes::OnItsDestination;
                }
            }
        }
        let mut other_reference: Option<&String> = None;
        for refname in &listed {
            if !refname.ends_with("/HEAD") {
                other_reference = Some(refname);
                break;
            }
        }
        let Some(found_reference) = other_reference else {
            return CommitOnRemotes::OnNoRemoteBranch;
        };
        let remote_branch: String = found_reference
            .strip_prefix("refs/remotes/")
            .unwrap_or(found_reference.as_str())
            .to_owned();
        return CommitOnRemotes::OnAnotherRemoteBranch {
            destination,
            remote_branch,
        };
    }

    fn local_branch_exists(
        &self,
        reference: &str,
    ) -> Option<bool> {
        if !reference.starts_with("refs/heads/") {
            return None;
        }
        let request: GitRequest =
            GitRequest::new(self.cwd, &["show-ref", "--verify", "--quiet", reference]);
        let Ok(output) = run_git(self.context, &request) else {
            return None;
        };
        return match output.code {
            Some(0) => Some(true),
            Some(1) => Some(false),
            _ => None,
        };
    }
}

/// The proof's controls stay out of the release executable.
#[cfg(test)]
#[path = "held_push_commit_on_the_remote_tests.rs"]
mod tests;
