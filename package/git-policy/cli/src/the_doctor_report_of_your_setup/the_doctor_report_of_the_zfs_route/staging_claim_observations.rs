//! What:
//!  The claims and matching records read by the ZFS doctor.
//! Why:
//!  A missing file and one that could not be read carry different evidence.
//!  Each reader keeps that distinction for the check that formats the report.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type Entry = { guid, name, reading, record };
//! ```

use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::DatasetGuid;
use crate::making_and_mounting_a_worktree_clone::unmounting_a_zfs_clone_folder::staged_folder_error::StagedFolderRefusal;
use crate::making_and_mounting_a_worktree_clone::unmounting_a_zfs_clone_folder::staged_folder_record_text::StagedFolderRecord;
use crate::making_and_mounting_a_worktree_clone::unmounting_a_zfs_clone_folder::staging_claim::{
    ClaimRefusal,
    StagingClaim,
};

/// What:
///  One claim-shaped name under the repository's claim folder,
///  and what the read of the claim and of the record beside its folder answered.
/// Why:
///  The name carries the GUID every other staged form is matched by,
///  so the claim and its record travel together even where the claim itself
///  could not be read,
///  and a claim that was listed and then vanished keeps its own answer rather
///  than disappearing from the report.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type StagedClaimEntry = { name: string; guid: DatasetGuid; reading: ClaimReading; record: StagedRecordEvidence };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct StagedClaimEntry {
    /// The claim file's name in the repository's claim folder.
    pub(crate) name: String,
    /// The GUID the name derives.
    pub(crate) guid: DatasetGuid,
    /// What the read of the claim answered.
    pub(crate) reading: ClaimReading,
    /// What the read of the record beside the claim's folder answered.
    pub(crate) record: StagedRecordEvidence,
}

/// What:
///  What one read of a claim file answered.
/// Why:
///  A claim this route reads,
///  a claim its reader refuses and a claim the listing found and the read did
///  not are three answers a person acts on differently,
///  and the refusal is kept whole so its own words reach the report.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ClaimReading = { kind: 'claim'; claim: StagingClaim } | { kind: 'refused'; refusal: ClaimRefusal } | { kind: 'gone' };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) enum ClaimReading {
    /// The claim this route reads.
    Claim(StagingClaim),
    /// The file is there and its reader refused it.
    Refused {
        /// What the reader refused,
        /// and why.
        refusal: ClaimRefusal,
    },
    /// The folder listed the name and the read found nothing there.
    Gone,
}

/// What:
///  What one read of the staged-folder record beside a claim's folder answered.
/// Why:
///  A record this route reads,
///  a record it refuses,
///  no record at all and a record the account's cache itself kept from the read
///  are four answers,
///  and only the last two leave the folder's binding unproved without saying
///  the record is wrong.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type StagedRecordEvidence = { kind: 'absent' } | { kind: 'record'; record: StagedFolderRecord } | { kind: 'refused'; refusal: StagedFolderRefusal } | { kind: 'unreadable'; said: string };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) enum StagedRecordEvidence {
    /// No record file stands beside the folder.
    Absent,
    /// The record this route reads.
    Record(StagedFolderRecord),
    /// The record parses,
    /// but its saved folder identity no longer matches.
    ChangedFolder {
        /// The differing fields and both identities,
        /// suitable for a finding.
        detail: String,
    },
    /// The file is there and is not one this route reads.
    Refused {
        /// What the reader refused,
        /// and why.
        refusal: StagedFolderRefusal,
    },
    /// The record or the cache it stands in could not be read.
    Unreadable {
        /// What the read answered.
        said: String,
    },
}

/// What:
///  An entry under the claim folder that no claim name derives.
/// Why:
///  A name that is not `<guid>.staged` is untrusted,
///  so the report names it and its refusal instead of reading it as a claim,
///  and nothing under it is read or removed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ClaimStranger = { name: string; why: string };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct ClaimStranger {
    /// The name as the claim folder listed it.
    pub(crate) name: String,
    /// Why the name is not one this route derives,
    /// in its reader's words.
    pub(crate) why: String,
}

/// What:
///  The record-shaped names under the account's cache,
///  and what the listing of the cache proved about them.
/// Why:
///  A record no claim names is the one staged form a report can match only
///  from the cache's own listing,
///  and a cache that could not be named,
///  looked at or listed proves no record
///  absent,
///  which is a state the check reports as unknown rather than as a pass.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type CacheRecordNames = { kind: 'absent' } | { kind: 'listed'; orphans: string[] } | { kind: 'unproved'; said: string };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) enum CacheRecordNames {
    /// The account's cache is not there,
    /// so no record stands.
    Absent,
    /// The cache's record-shaped names that no claim names.
    Listed {
        /// Every record or temporary record name no claim's GUID derives.
        orphans: Vec<String>,
    },
    /// The cache could not be named,
    /// looked at or listed.
    Unproved {
        /// What the read answered.
        said: String,
    },
}
