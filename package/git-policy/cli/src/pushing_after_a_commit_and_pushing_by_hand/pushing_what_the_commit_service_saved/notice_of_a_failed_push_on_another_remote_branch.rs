//! What:
//!  What a record of a push that may be on no remote says when a remote-tracking reference
//!  already contains its commit.
//! Why:
//!  A commit on another branch's remote-tracking reference proves the commit is safe
//!  but does not publish the record's branch,
//!  so the notice must say the branch was not pushed where it was going and name that other branch;
//!  a branch that is gone or whose worktree went with its work landed has nothing left to publish
//!  and ends without a word.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const wording = wordingOfFailedPush(record, abbreviate, remote, worktreeWent);
//! ```

use super::held_push_commit_on_the_remote::{
    CommitOnRemotes,
    RemoteRecord,
};
use super::push_failure_notice_record_parsed::ParsedRecord;
use super::push_failure_notice_words::{
    worded_record,
    worded_record_on_another_remote_branch,
};
use super::push_failure_notice_worktrees::CommitNamer;

/// What a failed push record becomes once the remote-tracking references are read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type WordingOfAFailedPush = { kind: 'silent' } | { kind: 'text'; text: string };
/// ```
pub(crate) enum WordingOfAFailedPush {
    /// The record's branch has nothing left to publish,
    /// or the commit is already in the branch's own destination.
    Silent,
    /// The words the person is to be shown.
    Text(String),
}

/// What:
///  The notice a failed push record becomes,
///  from what Git's remote-tracking references say about its commit.
/// Why:
///  Only the branch's own destination holding the commit makes the notice needless;
///  another branch holding it leaves the branch itself unpublished and the notice must say so truthfully.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const wording = wordingOfFailedPush(record, abbreviate, remote, worktreeWent);
/// ```
pub(crate) fn wording_of_failed_push(
    record: &ParsedRecord<'_>,
    abbreviate: &dyn CommitNamer,
    remote: &dyn RemoteRecord,
    worktree_went: bool,
) -> WordingOfAFailedPush {
    let standing: CommitOnRemotes = remote.standing_of_commit(record.branch, record.commit);
    return match standing {
        CommitOnRemotes::Unknown | CommitOnRemotes::OnNoRemoteBranch => {
            let named: String = abbreviate.name_of(record.commit);
            WordingOfAFailedPush::Text(worded_record(
                record.branch,
                record.address,
                named.as_str(),
                record.kind,
            ))
        }
        CommitOnRemotes::OnItsDestination => WordingOfAFailedPush::Silent,
        CommitOnRemotes::OnAnotherRemoteBranch {
            destination,
            remote_branch,
        } => {
            let branch_exists: Option<bool> = remote.local_branch_exists(record.branch);
            if worktree_went || branch_exists == Some(false) {
                WordingOfAFailedPush::Silent
            } else {
                let named: String = abbreviate.name_of(record.commit);
                match (branch_exists, destination) {
                    (Some(true), Some(destination_ref)) => {
                        WordingOfAFailedPush::Text(worded_record_on_another_remote_branch(
                            record.branch,
                            &destination_ref,
                            &remote_branch,
                            named.as_str(),
                            record.kind,
                        ))
                    }
                    _ => WordingOfAFailedPush::Text(worded_record(
                        record.branch,
                        record.address,
                        named.as_str(),
                        record.kind,
                    )),
                }
            }
        }
    };
}
