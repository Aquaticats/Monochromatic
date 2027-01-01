//! The commit a try tests,
//! asked before a machine is rented:
//! whether the request can be taken,
//! which commit a named revision is,
//! and whether origin has it,
//! because the machine fetches it from there.

/// Import the two refusals of a request and the names of uncommitted files.
use crate::remote_try_reds::{
    name_refusal,
    uncommitted_names_of,
    uncommitted_refusal,
};
/// Import the check that a text is a full commit hash.
use crate::rented_commit_address::is_full_commit_hash_of;
/// Import the Git questions the rented gate asks too.
use crate::rented_commit_git_query::{
    GitQueries,
    PlainGit,
};
/// Import the check that origin already has the commit.
use crate::rented_commit_published::{
    RemoteRefsAnswer,
    head_commit_of,
    is_published_at_remote_of,
    remote_refs_of,
};
/// Import the clock for the deadline of the wait for origin.
use std::time::{
    Duration,
    Instant,
};

/// Seconds the call waits for the pushed commit to reach origin;
/// the scratch script waited ten minutes for the push.
const ORIGIN_WAIT_SECONDS: u64 = 600;
/// Seconds between two origin questions;
/// the scratch script asked every four seconds.
const ORIGIN_POLL_SECONDS: u64 = 4;

/// Refuse an unclean worktree or a too-long name before any provider is asked.
pub(crate) fn check_request(
    worktree: &str,
    name: &str,
    commit_revision: Option<&str>,
) -> Result<(), String> {
    if let Some(refusal) = name_refusal(name) {
        return Err(refusal);
    }
    if commit_revision.is_some() {
        return Ok(());
    }
    let git: PlainGit = PlainGit::new();
    let status = git.query(
        worktree,
        &["status", "--porcelain=v1", "--untracked-files=normal"],
    );
    if status.status != 0 {
        return Err(format!(
            "could not read the worktree status of {worktree}: git status exited {}",
            status.status
        ));
    }
    let clean_names: Vec<String> = uncommitted_names_of(status.stdout.as_str());
    if let Some(refusal) = uncommitted_refusal(clean_names.as_slice()) {
        return Err(refusal);
    }
    return Ok(());
}

/// Wait until origin lists the worktree's commit,
/// or refuse at the deadline.
pub(crate) fn wait_for_origin(
    worktree: &str,
    revision: Option<&str>,
) -> Result<String, String> {
    let git: PlainGit = PlainGit::new();
    let text: String = worktree.to_owned();
    let commit: String = match revision {
        Some(named) => {
            let spec: String = format!("{named}^{{commit}}");
            let outcome = git.query(
                text.as_str(),
                &["rev-parse", "--verify", "--end-of-options", spec.as_str()],
            );
            if outcome.status != 0 {
                return Err(format!(
                    "the revision '{named}' names no commit in the worktree at '{worktree}': git rev-parse exited {}",
                    outcome.status
                ));
            }
            let resolved: String = outcome.stdout.trim().to_owned();
            if !is_full_commit_hash_of(resolved.as_str()) {
                return Err(format!(
                    "the revision '{named}' answered '{resolved}', which is not a full hash"
                ));
            }
            resolved
        }
        None => head_commit_of(&git, text.as_str())
            .map_err(|error| return error.message().to_owned())?,
    };
    let deadline: Instant = Instant::now() + Duration::from_secs(ORIGIN_WAIT_SECONDS);
    loop {
        let refs: RemoteRefsAnswer = remote_refs_of(&git, text.as_str(), "origin");
        if let RemoteRefsAnswer::Read {
            shas,
        } = &refs
            && is_published_at_remote_of(&git, text.as_str(), "origin", commit.as_str(), shas)
        {
            return Ok(commit);
        }
        if Instant::now() >= deadline {
            return Err(format!(
                "origin did not list the commit {commit} within {ORIGIN_WAIT_SECONDS} seconds; push the branch and run this call again"
            ));
        }
        std::thread::sleep(Duration::from_secs(ORIGIN_POLL_SECONDS));
    }
}
