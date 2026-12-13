//! What:
//!  The repository's staging claims,
//!  each judged against the staged folder and the staged-folder record its name
//!  derives,
//!  and the staged forms under the account's cache that no claim describes,
//!  reported without settling or removing any of them.
//! Why:
//!  A claim is what proves a removal made a folder,
//!  so `doctor` reads the claims and prints what it finds,
//!  and it settles none because it changes nothing
//!  (`doc/planning/cli-git-zfs-staging-under-cache-design.md`,
//!  "The staging claim";
//!  `doc/decision/cli-git-zfs-staging-under-cache.md`,
//!  "Decision").
//!  Only a removal's own sweep holds the receipt and the recorded identity a
//!  settlement needs,
//!  and a name under the account's cache is untrusted,
//!  so no sentence here calls one a folder a person may delete.
//!  A claim the reader refuses,
//!  a record from another boot and a name no claim derives are reported as they
//!  stand,
//!  so old evidence keeps the handling it had and a person reads what the
//!  route could not prove.
//!  Every fact is handed in,
//!  so a control reads no repository and no cache,
//!  and the gather reads the claims once into the value this check answers from.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const outcome = checkStagingClaims(facts, staging, liveBoot); // pass | finding('claim-folder'|'claim-name'|'claim'|'folder'|'record') | unknown
//! ```

use super::check_outcome::{
    CheckOutcome,
    finding,
    pass,
    unknown,
};
use super::handler_checks_paths_and_modes::{
    PathFacts,
    PathState,
};
use super::staging_folder_checks::StagingFolderFacts;
use std::collections::HashSet;
use super::staging_claim_observations::{CacheRecordNames,ClaimReading,ClaimStranger,StagedClaimEntry,StagedRecordEvidence};
use crate::making_and_mounting_a_worktree_clone::unmounting_a_zfs_clone_folder::staging_claim::{
    ClaimRefusal,
    StagingClaim,
};
use crate::making_and_mounting_a_worktree_clone::unmounting_a_zfs_clone_folder::staging_folder_name::staging_folder_name;

/// What:
///  The repository's claim folder,
///  the claims under it with their records,
///  the entries no claim name derives,
///  and the record names under the cache that no claim names.
/// Why:
///  The check answers from this one value and the staging folders the report
///  already holds,
///  so it settles no claim and reads no path itself,
///  and a control states every piece of evidence a report could print.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type StagingClaimFacts = { folder: PathFacts; claims: StagedClaimEntry[]; strangers: ClaimStranger[]; cacheRecords: CacheRecordNames };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct StagingClaimFacts {
    /// The claim folder the repository's common Git directory names.
    pub(crate) folder: PathFacts,
    /// One entry per claim-shaped name under it.
    pub(crate) claims: Vec<StagedClaimEntry>,
    /// Every entry under it that no claim name derives.
    pub(crate) strangers: Vec<ClaimStranger>,
    /// The record-shaped names under the account's cache.
    pub(crate) cache_records: CacheRecordNames,
}

/// What:
///  Whether every staging claim this repository keeps names a staged folder and
///  a record this route reads,
///  and which staged forms under the cache no claim describes.
/// Why:
///  A claim whose folder or record is missing,
///  a claim a reader refuses and an entry whose name no claim derives are
///  findings,
///  a record from another boot is reported in the pass because the design says
///  it proves no bind of this boot and is kept,
///  and a cache or a claim nobody could read leaves the answer unknown.
///  A staged form no claim describes is reported with the pass:
///  older releases left staging names without a claim.
///  An administrator can inspect those names.
///  The report never removes them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const outcome = checkStagingClaims(facts, staging, liveBoot); // pass | finding | unknown
/// ```
pub(crate) fn check_staging_claims(
    facts: &StagingClaimFacts,
    staging: &StagingFolderFacts,
    live_boot: &str,
) -> CheckOutcome {
    let folder: String = facts.folder.path.display().to_string();
    match &facts.folder.state {
        PathState::Absent => {}
        PathState::Unreadable {
            why,
        } => {
            return unknown(format!(
                "{folder} could not be read ({why}), so this repository's staging claims are proved by nothing"
            ));
        }
        PathState::WrongKind {
            found,
        } => {
            return finding(
                "claim-folder",
                format!(
                    "{folder} is {found} rather than the folder a removal writes its claims in; nothing under it is read and it is left in place"
                ),
            );
        }
        PathState::File {
            ..
        } => {
            return finding(
                "claim-folder",
                format!(
                    "{folder} is a file rather than the folder a removal writes its claims in; nothing under it is read and it is left in place"
                ),
            );
        }
        PathState::Directory {
            ..
        } => {}
    }
    let cache: String = staging.cache.path.display().to_string();
    match &staging.cache.state {
        PathState::Absent
        | PathState::Directory {
            ..
        } => {}
        PathState::Unreadable {
            why,
        } => {
            return unknown(format!(
                "{cache} could not be listed ({why}), so whether a claim's staged folder stands is unproved"
            ));
        }
        PathState::WrongKind {
            found,
        } => {
            return unknown(format!(
                "{cache} is {found} rather than the account's cache folder, so no claim's staged folder is matched"
            ));
        }
        PathState::File {
            ..
        } => {
            return unknown(format!(
                "{cache} is a file rather than the account's cache folder, so no claim's staged folder is matched"
            ));
        }
    }
    if let Some(stranger) = facts.strangers.first() {
        return finding(
            "claim-name",
            format!(
                "{folder}/{} is not a staging claim name this route derives: {} It is reported and left in place",
                stranger.name, stranger.why
            ),
        );
    }
    let mut unproved: Vec<String> = Vec::new();
    let mut matched: usize = 0;
    let mut datasets: Vec<String> = Vec::new();
    let mut boots: Vec<String> = Vec::new();
    let mut other_boots: Vec<String> = Vec::new();
    // Compare the two listings without walking every folder for every claim.
    let folders: HashSet<&str> = staging
        .folders
        .iter()
        .map(|listed| return listed.name.as_str())
        .collect();
    for entry in &facts.claims {
        let claim_path: String = format!("{folder}/{}", entry.name);
        let claim: &StagingClaim = match &entry.reading {
            ClaimReading::Claim(claim) => claim,
            ClaimReading::Refused {
                refusal,
            } => {
                let said: String = refusal.message();
                if matches!(refusal, ClaimRefusal::Unreadable { .. }) {
                    unproved.push(format!(
                        "{claim_path} could not be read, so its claim is unproved: {said}"
                    ));
                    continue;
                }
                return finding(
                    "claim",
                    format!("{claim_path} stands and is not one this route reads: {said}"),
                );
            }
            ClaimReading::Gone => {
                return finding(
                    "claim",
                    format!(
                        "{claim_path} was listed under {folder} and is not there when it was read, so the listing and the read disagree about it; nothing is read or removed under it"
                    ),
                );
            }
        };
        let expected: String = staging_folder_name(claim.guid);
        let expected_path: String = staging
            .cache
            .path
            .join(expected.as_str())
            .display()
            .to_string();
        if matches!(&staging.cache.state, PathState::Absent) {
            return finding(
                "folder",
                format!(
                    "{claim_path} names the staged folder {expected_path}, and {cache} is not there, so no folder stands for the claim; the claim is kept and no folder is removed"
                ),
            );
        }
        if !folders.contains(expected.as_str()) {
            return finding(
                "folder",
                format!(
                    "{claim_path} names the staged folder {expected_path}, and the listing of {cache} holds no such folder; the claim is kept and no folder is removed"
                ),
            );
        }
        match &entry.record {
            StagedRecordEvidence::Absent => {
                return finding(
                    "record",
                    format!(
                        "{claim_path} names the staged folder {expected_path}, and no staged-folder record stands beside it, so what bound the folder on this boot is unproved; the claim and its folder are kept and reported"
                    ),
                );
            }
            StagedRecordEvidence::Unreadable {
                said,
            } => {
                unproved.push(format!(
                    "the staged-folder record beside {claim_path} could not be read, so its folder's binding is unproved: {said}"
                ));
                continue;
            }
            StagedRecordEvidence::Refused {
                refusal,
            } => {
                return finding(
                    "record",
                    format!(
                        "the staged-folder record beside {claim_path} stands and is not one this route reads: {}; the claim and its folder are kept and reported",
                        refusal.message()
                    ),
                );
            }
            StagedRecordEvidence::ChangedFolder {
                detail,
            } => {
                return finding(
                    "identity",
                    format!(
                        "{claim_path} cannot authorize cleanup of {expected_path}. {detail}. Keep the folder, record and claim for administrator inspection"
                    ),
                );
            }
            StagedRecordEvidence::Record(record) => {
                if claim.nonce != record.nonce
                    || claim.identity != record.identity
                    || claim.guid != record.guid
                {
                    return finding(
                        "record",
                        format!(
                            "{claim_path} and the handler record beside {expected_path} describe different removal attempts or folders. Keep both records. Check for an active removal and retry only after it finishes"
                        ),
                    );
                }
                matched += 1;
                datasets.push(record.dataset.clone());
                boots.push(record.boot.clone());
                if record.boot != live_boot {
                    other_boots.push(format!(
                        "the record beside {claim_path} names boot `{}`, and this boot is `{live_boot}`, so it proves no bind of this boot and it is reported unchanged",
                        record.boot
                    ));
                }
            }
        }
    }
    if let CacheRecordNames::Unproved {
        said,
    } = &facts.cache_records
    {
        return unknown(format!(
            "the account's cache could not be read ({said}), so no staged-folder record is proved absent"
        ));
    }
    if let Some(why) = unproved.first() {
        return unknown(why.clone());
    }
    let claimed: HashSet<String> = facts
        .claims
        .iter()
        .map(|entry| return staging_folder_name(entry.guid))
        .collect();
    let mut orphan_folders: Vec<String> = Vec::new();
    for listed in &staging.folders {
        if listed.derived && !claimed.contains(&listed.name) {
            orphan_folders.push(listed.name.clone());
        }
    }
    let mut orphan_records: Vec<String> = Vec::new();
    if let CacheRecordNames::Listed {
        orphans,
    } = &facts.cache_records
    {
        orphan_records = orphans.clone();
    }
    let mut parts: Vec<String> = Vec::new();
    if facts.claims.is_empty() {
        parts.push(format!("no staging claim stands under {folder}"));
    } else {
        let names: Vec<String> = facts
            .claims
            .iter()
            .map(|entry| return entry.name.clone())
            .collect();
        parts.push(format!(
            "{matched} staging claim(s) under {folder} ({}) each name a staged folder under {cache} with a staged-folder record this route reads, and nothing here settles one",
            names.join(", ")
        ));
        if !datasets.is_empty() {
            parts.push(format!(
                "the record(s) name the dataset(s) {}",
                datasets.join(", ")
            ));
            parts.push(format!("the record(s) name boot(s) {}", boots.join(", ")));
        }
    }
    parts.append(&mut other_boots);
    if !orphan_folders.is_empty() {
        parts.push(format!(
            "{} staged folder(s) under {cache} stand with no claim beside them ({}); nothing here proves a removal made one, only a removal's own sweep settles a folder with the claim that proves it, and nothing here removes one",
            orphan_folders.len(),
            orphan_folders.join(", ")
        ));
    }
    if !orphan_records.is_empty() {
        parts.push(format!(
            "{} staged-folder record name(s) under {cache} stand with no claim beside them ({}); a removal reads the record beside its own claim, and nothing here removes one",
            orphan_records.len(),
            orphan_records.join(", ")
        ));
    }
    return pass(parts.join("; "));
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "staging_claim_checks_tests.rs"]
mod tests;
