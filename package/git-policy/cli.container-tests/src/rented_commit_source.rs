//! What:
//!  Which commit a rented machine works on,
//!  and how the host decides before any machine is made.
//! Why:
//!  The commit's remote is asked with a promptless query:
//!  a remote that holds the commit answers its full hash and an anonymous URL the machine fetches;
//!  a remote that does not answer answers the old archive push with one reason;
//!  a remote that answers without the commit refuses with the command that pushes it.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! await commitSourceOf({ root });
//! ```

/// Import anonymous URL derivation for the configured remote URL.
use crate::rented_commit_address::AnonymousRemoteUrl;
use crate::rented_commit_address::anonymous_remote_url_of;
/// Import the refusal type raised for an unpushed commit or missing head.
use crate::rented_commit_error::RentedMachineError;
/// Import the Git query seam for setting lookup.
use crate::rented_commit_git_query::GitQueries;
use crate::rented_commit_git_query::git_setting_of;
/// Import head commit reading,
/// remote refs reading and publication check.
use crate::rented_commit_published::RemoteRefsAnswer;
use crate::rented_commit_published::head_commit_of;
use crate::rented_commit_published::is_published_at_remote_of;
use crate::rented_commit_published::remote_refs_of;
/// Import remote name lookup,
/// branch lookup and the plain push command.
use crate::rented_commit_remote::branch_holding_of;
use crate::rented_commit_remote::push_command_of;
use crate::rented_commit_remote::remote_name_of;

/// One commit a machine can fetch from its anonymous remote:
/// its full hash and its URL.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RentedFetchedCommit = { commit: string; remoteUrl: string };
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RentedFetchedCommit {
    /// The full hash the machine checks before building.
    pub commit: String,
    /// The remote URL with every credential and query removed.
    pub remote_url: String,
}

/// How a rented call gets the commit's tree once the host has asked its remote.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RentedCommitSource = ({ kind: 'fetch' } & RentedFetchedCommit) | { kind: 'push'; reason: string };
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RentedCommitSource {
    /// The machine checks out the commit from its remote.
    Fetch {
        /// The full hash and anonymous remote URL the machine fetches.
        fetched: RentedFetchedCommit,
    },
    /// The machine gets this workstation's archive as before.
    Push {
        /// One clause saying why the archive is pushed.
        reason: String,
    },
}

/// Decide whether a rented call fetches the commit from its remote or pushes the archive.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await commitSourceOf({ root });
/// ```
pub fn commit_source_of<G: GitQueries + ?Sized>(
    git: &G,
    root: &str,
) -> Result<RentedCommitSource, RentedMachineError> {
    // What: `?` returns the head refusal if the worktree names no full commit.
    // Why:  every branch below needs the full hash.
    let commit: String = head_commit_of(git, root)?;
    let remote: Option<String> = remote_name_of(git, root);
    let Some(remote_name) = remote else {
        // What: construct the push record with the no-remote reason clause.
        // Why:  without a remote there is no publication to ask about.
        return Ok(RentedCommitSource::Push {
            reason: String::from(
                "the repository names no remote, so this call pushes the worktree snapshot as before",
            ),
        });
    };
    let remote_refs: RemoteRefsAnswer = remote_refs_of(git, root, remote_name.as_str());
    let RemoteRefsAnswer::Read {
        shas,
    } = remote_refs
    else {
        // What: construct the push record naming the unanswered remote.
        // Why:  a remote that did not answer takes the old archive path.
        return Ok(RentedCommitSource::Push {
            reason: format!(
                "the remote '{remote_name}' did not answer, so this call pushes the worktree snapshot as before"
            ),
        });
    };
    let pushed: bool =
        is_published_at_remote_of(git, root, remote_name.as_str(), commit.as_str(), &shas);
    if !pushed {
        let branch: Option<String> = branch_holding_of(git, root, commit.as_str());
        // What: `as_deref` borrows the optional branch name as `Option<&str>`.
        // Why:  push_command_of takes a borrowed branch word without taking ownership.
        let branch_word: Option<&str> = branch.as_deref();
        let push_command: String =
            push_command_of(remote_name.as_str(), commit.as_str(), branch_word);
        return Err(RentedMachineError::new(format!(
            "the commit {commit} is not pushed to '{remote_name}', so no machine is made: push it with '{push_command}' and run this call again"
        )));
    }
    // What: `format!` builds the configuration key naming this remote's URL.
    // Why:  the URL is read as the repository configures it, without asking Git to rewrite it.
    let url_key: String = format!("remote.{remote_name}.url");
    let configured_url: Option<String> = git_setting_of(git, root, url_key.as_str());
    let Some(configured) = configured_url else {
        return Ok(RentedCommitSource::Push {
            reason: format!(
                "the remote '{remote_name}' has no URL, so this call pushes the worktree snapshot as before"
            ),
        });
    };
    let anonymous: AnonymousRemoteUrl = anonymous_remote_url_of(configured.as_str());
    let AnonymousRemoteUrl::Anonymous {
        url,
    } = anonymous
    else {
        return Ok(RentedCommitSource::Push {
            reason: format!(
                "the remote '{remote_name}' cannot be fetched anonymously from the machine, so this call pushes the worktree snapshot as before"
            ),
        });
    };
    return Ok(RentedCommitSource::Fetch {
        fetched: RentedFetchedCommit {
            commit,
            remote_url: url,
        },
    });
}
