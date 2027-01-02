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
use git_policy_rented_try::rented_commit_address::AnonymousRemoteUrl;
/// What:
///  `anonymous_remote_url_of` turns one configured remote URL into the credential-free URL a rented machine may fetch.
///  Its sibling sending the configured URL unchanged would carry userinfo and query to the machine.
/// Why:
///  the fetch answer hands the machine only the URL this function accepted.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const anonymous = anonymousRemoteUrlOf(configured);
/// ```
use git_policy_rented_try::rented_commit_address::anonymous_remote_url_of;
/// Import the refusal type raised for an unpushed commit or missing head.
use git_policy_rented_try::rented_commit_error::RentedMachineError;
/// Import the Git query seam for setting lookup.
use git_policy_rented_try::rented_commit_git_query::GitQueries;
/// What:
///  `git_setting_of` reads one Git configuration key and answers nothing when it is absent or empty.
///  Its sibling listing the whole configuration would not tell an absent key from an empty one.
/// Why:
///  the remote's URL is read by its own key,
///  and a remote without a URL takes the archive path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const configured = await gitSettingOf({ root, key: `remote.${remote}.url` });
/// ```
use git_policy_rented_try::rented_commit_git_query::git_setting_of;
/// Import head commit reading,
/// remote refs reading and publication check.
use git_policy_rented_try::rented_commit_published::RemoteRefsAnswer;
/// What:
///  `head_commit_of` asks Git for the full hash HEAD names and refuses anything that is not one.
///  Its sibling reading the ref file would miss a packed or detached HEAD.
/// Why:
///  every answer this module gives names the full hash the machine checks before building.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const commit = await headCommitOf({ root });
/// ```
use git_policy_rented_try::rented_commit_published::head_commit_of;
/// What:
///  `is_published_at_remote_of` answers whether the refs the remote listed prove the commit reached it.
///  Its sibling comparing local branches would call an unpushed commit pushed.
/// Why:
///  an unpushed commit is refused with the push command instead of renting a machine that cannot fetch it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const pushed = await isPublishedAtRemoteOf({ root, remote, commit, shas });
/// ```
use git_policy_rented_try::rented_commit_published::is_published_at_remote_of;
/// What:
///  `remote_refs_of` asks the remote for its refs with a promptless `git ls-remote`.
///  Its sibling running it with a credential prompt could hang a call with no terminal.
/// Why:
///  its answer separates a remote that did not answer from one that answered without the commit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const refs = await remoteRefsOf({ root, remote });
/// ```
use git_policy_rented_try::rented_commit_published::remote_refs_of;
/// Import remote name lookup,
/// branch lookup and the plain push command.
use crate::rented_commit_remote::branch_holding_of;
/// What:
///  `push_command_of` builds the plain `git push` sentence a refusal hands a person.
///  Its sibling naming a bare remote without a branch would push the wrong ref.
/// Why:
///  the refusal names a command that pushes the very commit the machine was waiting for.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const command = pushCommandOf({ remote, commit, branch });
/// ```
use crate::rented_commit_remote::push_command_of;
/// What:
///  `remote_name_of` follows Git's push order to name the remote a repository pushes to.
///  Its sibling reading only `origin` would miss a branch's own `pushRemote`.
/// Why:
///  the publication question is asked of the remote Git would push the commit to.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const remote = await remoteNameOf({ root });
/// ```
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

/// The commit a call with this source fetches.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const fetchedCommitOf = (source: RentedCommitSource) => source.kind === 'fetch' ? source : undefined;
/// ```
impl RentedCommitSource {
    /// What:
    ///  `&self` borrows the source;
    ///  the answer is `None` or a borrow of the commit inside it.
    /// Why:
    ///  The preparation and the scripts each ask whether there is a commit to fetch.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function fetchedCommit(this: RentedCommitSource): RentedFetchedCommit | undefined
    /// ```
    pub fn fetched_commit(&self) -> Option<&RentedFetchedCommit> {
        // `match` picks by the kind of source.
        match self {
            Self::Fetch {
                fetched,
            } => return Some(fetched),
            Self::Push {
                ..
            } => return None,
        }
    }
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
