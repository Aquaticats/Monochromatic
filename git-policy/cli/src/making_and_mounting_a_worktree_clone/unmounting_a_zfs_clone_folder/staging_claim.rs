//! What:
//!  The staging claim one repository keeps for each folder the wrapper made,
//!  its own place beside the copy journal,
//!  and its record of the folder's identity and the intent's nonce.
//! Why:
//!  The claim is what proves the wrapper made a folder,
//!  and its own suffix keeps every reader of the copy journal's `.stage` and `.json` names away from it
//!  (`doc/planning/cli-git-zfs-staging-under-cache-design.md`,
//!  "The staging claim").
//!  It lives beside `v1` rather than inside it,
//!  because the copy recovery counts every entry inside `v1` as pending work.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const path = stagingClaimPath(common, guid); // <common>/monochromatic-git-policy-cli-worktree-copy/staging/<guid>.staged
//! const text = claim.encode(); // the one JSON object the file holds
//! ```

use super::staged_folder_identity::StagedFolderIdentity;
use super::staging_folder_name::staging_claim_name;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::DatasetGuid;
use std::path::{
    Path,
    PathBuf,
};

/// The claim folder's path below a repository's Git common directory.
pub const CLAIM_FOLDER: &str = "monochromatic-git-policy-cli-worktree-copy/staging";

/// The claim's format version.
pub const CLAIM_VERSION: &str = "v1";

/// The claim's kind.
pub const CLAIM_KIND: &str = "staging-claim";

/// The largest claim this reader accepts.
pub const MAXIMUM_CLAIM_BYTES: u64 = 4096;

/// What:
///  One staging claim.
/// Why:
///  It carries the nonce of the intent the folder waits for,
///  the owner that made it,
///  and the folder's identity,
///  which is every proof the wrapper's removal needs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type StagingClaim = { guid; nonce; owner; identity };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct StagingClaim {
    /// The clone's GUID.
    pub guid: DatasetGuid,
    /// The intent's nonce.
    pub nonce: String,
    /// The owner process's token.
    pub owner: String,
    /// What:
    ///  The unique token of the removal attempt that made this claim,
    ///  or nothing for a claim an earlier release wrote with no attempt token.
    /// Why:
    ///  One long-lived commit service runs successive removal attempts,
    ///  and two attempts in one process must not be mistaken for one owner:
    ///  the token tells one attempt from another while the process lives on.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// attempt?: string; // 32 lowercase hex digits, or absent for an earlier release's claim
    /// ```
    pub attempt: Option<String>,
    /// What:
    ///  Whether the attempt that made this claim has ended.
    /// Why:
    ///  A claim whose attempt ended without removing the clone is kept as evidence,
    ///  and the next command takes it over even while the process that ran the attempt still lives.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// attemptEnded: boolean;
    /// ```
    pub attempt_ended: bool,
    /// The folder's recorded identity.
    pub identity: StagedFolderIdentity,
}

/// Why a claim could not be read or written.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ClaimRefusal {
    /// The file could not be read or written.
    Unreadable {
        /// What was read.
        path: String,
        /// What the read answered.
        reason: String,
    },
    /// The file is larger than its bound.
    TooLarge {
        /// The bytes it holds.
        bytes: u64,
        /// The bound.
        bound: u64,
    },
    /// The file is not one claim of this shape.
    Malformed {
        /// What about it is wrong.
        said: String,
    },
    /// The claim names another clone's folder.
    WrongGuid {
        /// The GUID the name derives.
        wanted: DatasetGuid,
        /// The GUID the claim carries.
        recorded: String,
    },
}

impl ClaimRefusal {
    /// The refusal's sentence,
    /// consuming the refusal.
    pub(super) fn into_message(self) -> String {
        return self.message();
    }

    /// The refusal in words.
    pub fn message(&self) -> String {
        return match self {
            ClaimRefusal::Unreadable {
                path,
                reason,
            } => format!(
                "the staging claim at {path} could not be read: {reason}. Nothing was removed on a claim that could not be read."
            ),
            ClaimRefusal::TooLarge {
                bytes,
                bound,
            } => format!(
                "the staging claim is {bytes} bytes long, and the longest claim this route reads is {bound}. It is kept and reported rather than acted on."
            ),
            ClaimRefusal::Malformed {
                said,
            } => format!(
                "the staging claim is not one this route reads: {said}. It is kept and reported rather than moved aside, because an unreadable claim may name a folder whose state is unproven."
            ),
            ClaimRefusal::WrongGuid {
                wanted,
                recorded,
            } => format!(
                "the staging claim beside GUID {} carries GUID `{recorded}`. It is kept and reported.",
                wanted.file_name()
            ),
        };
    }
}

/// The claim's path for one clone below a Git common directory.
pub fn staging_claim_path(
    common: &Path,
    guid: DatasetGuid,
) -> PathBuf {
    return common.join(CLAIM_FOLDER).join(staging_claim_name(guid));
}

/// The claim as JSON text.
impl StagingClaim {
    /// The text the file holds.
    pub fn encode(&self) -> String {
        #[allow(
            clippy::disallowed_methods,
            reason = "the JSON macro builds one object of every field; no fallible read is made here"
        )]
        let object: serde_json::Value = serde_json::json!({
            "version": CLAIM_VERSION,
            "kind": CLAIM_KIND,
            "guid": self.guid.file_name(),
            "nonce": self.nonce,
            "owner": self.owner,
            "attempt": match &self.attempt {
                Some(attempt) => attempt.clone(),
                None => String::from("none"),
            },
            "attempt-ended": if self.attempt_ended { "true" } else { "false" },
            "device": self.identity.device.to_string(),
            // What: the filesystem's own identifier as decimal text, or `none` when unrecorded.
            // Why:  a claim of an earlier release lacks the field and reads as unrecorded,
            //       while a new claim keeps a folder on another filesystem refused after a device renumbering.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // 'filesystem-id': self.identity.filesystemId?.toString() ?? 'none',
            // ```
            "filesystem-id": match self.identity.filesystem_id {
                Some(number) => number.to_string(),
                None => String::from("none"),
            },
            "inode": self.identity.inode.to_string(),
            "birth": match self.identity.birth {
                Some((seconds, nanos)) => format!("{seconds}:{nanos}"),
                None => String::from("none"),
            },
            "owner-uid": self.identity.owner.to_string(),
            "mode": format!("{:04o}", self.identity.mode),
        });
        return format!("{object}\n");
    }
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "staging_claim_tests.rs"]
mod tests;
