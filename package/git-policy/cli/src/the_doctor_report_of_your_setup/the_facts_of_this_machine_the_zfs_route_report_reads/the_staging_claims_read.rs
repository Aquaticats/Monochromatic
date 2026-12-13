//! What:
//!  The repository's staging claims,
//!  read from the folder `<common>/monochromatic-git-policy-cli-worktree-copy/staging`,
//!  and the staged-folder record that stands beside each claim's folder under
//!  the account's cache,
//!  with the record names under the cache that no claim names.
//! Why:
//!  `doctor` reads the claims and prints what it finds and settles none
//!  (`doc/planning/cli-git-zfs-staging-under-cache-design.md`,
//!  "The staging claim";
//!  `doc/decision/cli-git-zfs-staging-under-cache.md`,
//!  "Decision").
//!  Every claim is read through the removal's own reader,
//!  the claim folder is held once and each name is read below that descriptor,
//!  and each record is read through its own bounded no-follow read,
//!  so a name swapped for a link or a pipe cannot redirect or hold the report.
//!  A name no claim derives,
//!  a claim the reader refuses,
//!  a claim that vanished between the listing and its read and a record from
//!  another boot are kept as facts,
//!  because an unreadable claim may name a folder whose state is unproven.
//!  A cache that could not be named,
//!  looked at or listed leaves the record
//!  names unproved rather than empty,
//!  so the check answers unknown instead of a pass it did not read.
//!  The gather hands it the repository's common directory the report already
//!  knows,
//!  so no path is guessed here.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const facts = theStagingClaims(common, places); // { folder, claims, strangers, cacheRecords }
//! ```

use super::one_look_at_a_path::{
    the_path_facts,
    the_path_state,
};
use super::the_route_places::TheRoutePlaces;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::DatasetGuid;
use crate::making_and_mounting_a_worktree_clone::unmounting_a_zfs_clone_folder::staged_folder_error::StagedFolderRefusal;
use crate::making_and_mounting_a_worktree_clone::unmounting_a_zfs_clone_folder::staged_folder_record::read_record_text;
use crate::making_and_mounting_a_worktree_clone::unmounting_a_zfs_clone_folder::staged_folder_record_text::record_from_text;
use crate::making_and_mounting_a_worktree_clone::unmounting_a_zfs_clone_folder::staging_claim::CLAIM_FOLDER;
use crate::making_and_mounting_a_worktree_clone::unmounting_a_zfs_clone_folder::staged_folder_identity::StagedFolderIdentity;
use crate::making_and_mounting_a_worktree_clone::unmounting_a_zfs_clone_folder::staging_claim_file::read_claim;
use crate::making_and_mounting_a_worktree_clone::unmounting_a_zfs_clone_folder::staging_folder_name::{
    TEMPORARY_SUFFIX,
    guid_of_claim_name,
    guid_of_folder_name,
    guid_of_record_name,
};
use crate::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::handler_checks_paths_and_modes::{
    PathFacts,
    PathState,
};
use crate::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::staging_claim_checks::{
    CacheRecordNames,
    ClaimReading,
    ClaimStranger,
    StagedClaimEntry,
    StagedRecordEvidence,
    StagingClaimFacts,
};
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::entries_of_one_open_folder::{
    entry_names,
    open_folder,
};
use std::collections::HashSet;
use std::ffi::OsString;
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  The repository's claim folder,
///  every claim under it and the record beside each claim's folder,
///  the names no claim derives,
///  and the record names under the account's cache that no claim names.
/// Why:
///  The check answers from one value,
///  so the repository's common directory comes from the caller that holds the
///  repository,
///  and no path here is guessed:
///  the claim folder is the design's own place under that directory and the
///  cache is the account's own,
///  which the places value names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const facts = theStagingClaims(common, places);
/// ```
pub(crate) fn the_staging_claims(
    common: &Path,
    places: &TheRoutePlaces,
) -> StagingClaimFacts {
    let folder_path: PathBuf = common.join(CLAIM_FOLDER);
    let looked: PathFacts = the_path_facts(folder_path.as_path());
    if !matches!(&looked.state, PathState::Directory { .. }) {
        let cache_records: CacheRecordNames = the_record_names(places, &[]);
        return StagingClaimFacts {
            folder: looked,
            claims: Vec::new(),
            strangers: Vec::new(),
            cache_records,
        };
    }
    let directory: std::fs::File = match open_folder(folder_path.as_path()) {
        Ok(directory) => directory,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            let cache_records: CacheRecordNames = the_record_names(places, &[]);
            return StagingClaimFacts {
                folder: PathFacts {
                    path: folder_path,
                    state: PathState::Absent,
                },
                claims: Vec::new(),
                strangers: Vec::new(),
                cache_records,
            };
        }
        Err(error) => {
            let cache_records: CacheRecordNames = the_record_names(places, &[]);
            return StagingClaimFacts {
                folder: PathFacts {
                    path: folder_path,
                    state: PathState::Unreadable {
                        why: format!("the claim folder could not be held open ({error})"),
                    },
                },
                claims: Vec::new(),
                strangers: Vec::new(),
                cache_records,
            };
        }
    };
    let names: Vec<OsString> = match entry_names(&directory) {
        Ok(names) => names,
        Err(error) => {
            let cache_records: CacheRecordNames = the_record_names(places, &[]);
            return StagingClaimFacts {
                folder: PathFacts {
                    path: folder_path,
                    state: PathState::Unreadable {
                        why: format!("the claim folder could not be listed ({error})"),
                    },
                },
                claims: Vec::new(),
                strangers: Vec::new(),
                cache_records,
            };
        }
    };
    let (mut claims, strangers): (Vec<StagedClaimEntry>, Vec<ClaimStranger>) =
        the_claim_entries(&directory, names);
    let (cache_records, records): (CacheRecordNames, Vec<StagedRecordEvidence>) =
        the_records(places, claims.as_slice());
    for (entry, record) in claims.iter_mut().zip(records) {
        entry.record = record;
    }
    return StagingClaimFacts {
        folder: looked,
        claims,
        strangers,
        cache_records,
    };
}

/// What:
///  The record names under the account's cache,
///  when no claim was read to match them against.
/// Why:
///  A report whose claim folder is not a folder still says what stands under
///  the cache,
///  so the same read serves both and no second spelling of it exists.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const names = theRecordNames(places, []);
/// ```
fn the_record_names(
    places: &TheRoutePlaces,
    claims: &[StagedClaimEntry],
) -> CacheRecordNames {
    let (names, _records): (CacheRecordNames, Vec<StagedRecordEvidence>) =
        the_records(places, claims);
    return names;
}

/// What:
///  Every claim-shaped name under the claim folder,
///  read through the folder's descriptor,
///  and every name it lists that no claim name derives.
/// Why:
///  A claim's own reader answers absent when the name vanished after the
///  listing,
///  and that answer is kept as `Gone` rather than dropping the entry,
///  so the report says the listing and the read disagree.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const [claims, strangers] = theClaimEntries(directory, names);
/// ```
fn the_claim_entries(
    directory: &std::fs::File,
    names: Vec<OsString>,
) -> (Vec<StagedClaimEntry>, Vec<ClaimStranger>) {
    let mut claims: Vec<StagedClaimEntry> = Vec::new();
    let mut strangers: Vec<ClaimStranger> = Vec::new();
    for name in names {
        let text: String = name.to_string_lossy().into_owned();
        let guid: DatasetGuid = match guid_of_claim_name(text.as_str()) {
            Ok(guid) => guid,
            Err(refusal) => {
                strangers.push(ClaimStranger {
                    name: text,
                    why: refusal.message(),
                });
                continue;
            }
        };
        let reading: ClaimReading = match read_claim(directory, guid) {
            Ok(Some(claim)) => ClaimReading::Claim(claim),
            Ok(None) => ClaimReading::Gone,
            Err(refusal) => ClaimReading::Refused {
                refusal,
            },
        };
        claims.push(StagedClaimEntry {
            name: text,
            guid,
            reading,
            record: StagedRecordEvidence::Absent,
        });
    }
    return (claims, strangers);
}

/// What:
///  The record beside each claim's folder,
///  and the record-shaped names under the account's cache that no claim names.
/// Why:
///  The record's name is derived from the claim's own GUID,
///  so a claimed record is read without trusting a listed name,
///  and an orphan is found from the cache's listing because no claim names it.
///  A cache that is not there holds no record,
///  while one nobody could name or list proves nothing either way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const [names, records] = theRecords(places, claims);
/// ```
fn the_records(
    places: &TheRoutePlaces,
    claims: &[StagedClaimEntry],
) -> (CacheRecordNames, Vec<StagedRecordEvidence>) {
    let cache: PathBuf = match places.the_cache_or_why() {
        Ok(cache) => cache,
        Err(why) => {
            return (
                CacheRecordNames::Unproved {
                    said: why.clone(),
                },
                unproved_records(claims, why),
            );
        }
    };
    let cache_state: PathState = the_path_state(cache.as_path());
    if let PathState::Absent = &cache_state {
        return (CacheRecordNames::Absent, absent_records(claims));
    }
    let unproved: Option<String> = match &cache_state {
        PathState::Unreadable {
            why,
        } => Some(format!("{} could not be read ({why})", cache.display())),
        PathState::WrongKind {
            found,
        } => Some(format!(
            "{} is {found} rather than the account's cache folder",
            cache.display()
        )),
        PathState::File {
            ..
        } => Some(format!(
            "{} is a file rather than the account's cache folder",
            cache.display()
        )),
        PathState::Absent
        | PathState::Directory {
            ..
        } => None,
    };
    if let Some(said) = unproved {
        return (
            CacheRecordNames::Unproved {
                said: said.clone(),
            },
            unproved_records(claims, said),
        );
    }
    let directory: std::fs::File = match open_folder(cache.as_path()) {
        Ok(directory) => directory,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            return (CacheRecordNames::Absent, absent_records(claims));
        }
        Err(error) => {
            let said: String = format!("{} could not be held open ({error})", cache.display());
            return (
                CacheRecordNames::Unproved {
                    said: said.clone(),
                },
                unproved_records(claims, said),
            );
        }
    };
    let names: Vec<OsString> = match entry_names(&directory) {
        Ok(names) => names,
        Err(error) => {
            let said: String = format!("{} could not be listed ({error})", cache.display());
            return (
                CacheRecordNames::Unproved {
                    said: said.clone(),
                },
                unproved_records(claims, said),
            );
        }
    };
    let (orphans, records): (Vec<String>, Vec<StagedRecordEvidence>) =
        the_cache_names(&directory, names, claims);
    return (
        CacheRecordNames::Listed {
            orphans,
        },
        records,
    );
}

/// What:
///  One record read answered as unproved for every claim.
/// Why:
///  A cache nobody could read leaves each claim's record unproved,
///  and the report says why through the one refusal the cache answered.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const records = claims.map(() => ({ kind: 'unreadable', said }));
/// ```
fn unproved_records(
    claims: &[StagedClaimEntry],
    said: String,
) -> Vec<StagedRecordEvidence> {
    return claims
        .iter()
        .map(|_entry| {
            return StagedRecordEvidence::Unreadable {
                said: said.clone(),
            };
        })
        .collect();
}

/// What:
///  No record read stands for any claim,
///  because the account's cache is not there.
/// Why:
///  A cache nobody set up holds no record,
///  which is different from a record nobody could read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const records = claims.map(() => ({ kind: 'absent' }));
/// ```
fn absent_records(claims: &[StagedClaimEntry]) -> Vec<StagedRecordEvidence> {
    return claims
        .iter()
        .map(|_entry| return StagedRecordEvidence::Absent)
        .collect();
}

/// What:
///  Each claim's record read from the cache's descriptor,
///  and every record-shaped name there that no claim names.
/// Why:
///  A temporary record name is a write that stopped before its rename,
///  which is evidence beside the claim even though no claim derives it,
///  and a name that is neither form belongs to no claim and is not this
///  route's evidence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const [orphans, records] = theCacheNames(directory, names, claims);
/// ```
fn the_cache_names(
    directory: &std::fs::File,
    names: Vec<OsString>,
    claims: &[StagedClaimEntry],
) -> (Vec<String>, Vec<StagedRecordEvidence>) {
    // All valid staged names are ASCII. Ignore unrelated cache names
    // before allocating their text and match each numeric GUID only once.
    let claimed: HashSet<u64> = claims
        .iter()
        .map(|entry| return entry.guid.value())
        .collect();
    let mut orphans: Vec<String> = Vec::new();
    for name in names {
        let Some(text) = name.to_str() else {
            continue;
        };
        let Some(guid) = record_name_guid(text) else {
            continue;
        };
        if !claimed.contains(&guid.value()) {
            orphans.push(String::from(text));
        }
    }
    let records: Vec<StagedRecordEvidence> = claims
        .iter()
        .map(|entry| return the_claim_record(directory, entry.guid))
        .collect();
    return (orphans, records);
}

/// What:
///  The record beside one claim's folder,
///  or what its read answered instead.
/// Why:
///  A refusal that says the file could not be read leaves the record's state
///  unproved,
///  while a refusal that reads the file and refuses its shape says the record
///  stands and is not one this route reads;
///  only the first earns an unknown and only the second a finding.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const record = theClaimRecord(cache, guid); // absent | record | refused | unreadable
/// ```
fn the_claim_record(
    cache: &std::fs::File,
    guid: DatasetGuid,
) -> StagedRecordEvidence {
    let text: String = match read_record_text(cache, guid) {
        Ok(Some(text)) => text,
        Ok(None) => return StagedRecordEvidence::Absent,
        Err(StagedFolderRefusal::Unreadable {
            path,
            reason,
        }) => {
            return StagedRecordEvidence::Unreadable {
                said: format!("{path} could not be read: {reason}"),
            };
        }
        Err(refusal) => {
            return StagedRecordEvidence::Refused {
                refusal,
            };
        }
    };
    return match record_from_text(text.as_str(), guid) {
        Ok(record) => {
            let live = match StagedFolderIdentity::observed(cache, guid) {
                Ok(identity) => identity,
                Err(said) => {
                    return StagedRecordEvidence::Unreadable {
                        said,
                    };
                }
            };
            let changes = live.differences(&record.identity);
            if !changes.is_empty() {
                return StagedRecordEvidence::ChangedFolder {
                    detail: format!(
                        "The live folder differs in {}. The record says {}. The live folder has {}",
                        StagedFolderIdentity::field_names(&changes),
                        record.identity.describe(),
                        live.describe()
                    ),
                };
            }
            StagedRecordEvidence::Record(record)
        }
        Err(refusal) => StagedRecordEvidence::Refused {
            refusal,
        },
    };
}

/// What:
///  The GUID a record or temporary record name under the cache derives.
/// Why:
///  A record's name is the folder's component with the record's suffix,
///  and the temporary name carries the same component before the rename,
///  so both are the same staged form a claim could name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const guid = recordNameGuid('monochromatic-git-policy-cli-staging-123.json.tmp'); // 123
/// ```
fn record_name_guid(name: &str) -> Option<DatasetGuid> {
    if let Ok(guid) = guid_of_record_name(name) {
        return Some(guid);
    }
    let component: &str = name.strip_suffix(TEMPORARY_SUFFIX)?;
    return guid_of_folder_name(component).ok();
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "the_staging_claims_read_tests.rs"]
mod tests;
