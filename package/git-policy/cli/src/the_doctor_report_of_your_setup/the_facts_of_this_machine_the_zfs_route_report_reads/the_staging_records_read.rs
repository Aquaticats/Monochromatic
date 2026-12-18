//! What:
//!  Read the account's staging records for a repository's claims.
//! Why:
//!  Each claim selects one derived name.
//!  One directory listing also catches records that no claim names.
//!  The doctor observes identities and does not settle any of them.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const [names, evidence] = theRecords(places, claims);
//! ```

use super::one_look_at_a_path::the_path_state;
use super::the_route_places::TheRoutePlaces;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::DatasetGuid;
use crate::making_and_mounting_a_worktree_clone::unmounting_a_zfs_clone_folder::staged_folder_error::StagedFolderRefusal;
use crate::making_and_mounting_a_worktree_clone::unmounting_a_zfs_clone_folder::staged_folder_record::read_record_text;
use crate::making_and_mounting_a_worktree_clone::unmounting_a_zfs_clone_folder::staged_folder_record_text::record_from_text;
use crate::making_and_mounting_a_worktree_clone::unmounting_a_zfs_clone_folder::staged_folder_identity::StagedFolderIdentity;
use crate::making_and_mounting_a_worktree_clone::unmounting_a_zfs_clone_folder::staging_folder_name::{
    TEMPORARY_SUFFIX,
    guid_of_folder_name,
    guid_of_record_name,
};
use crate::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::handler_checks_paths_and_modes::PathState;
use crate::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::staging_claim_observations::{CacheRecordNames,StagedClaimEntry,StagedRecordEvidence};
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::entries_of_one_open_folder::{
    entry_names,
    open_folder,
};
use std::collections::HashSet;
use std::ffi::OsString;
use std::path::PathBuf;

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
pub(super) fn the_records(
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
    let mut records: Vec<StagedRecordEvidence> = Vec::new();
    for _entry in claims {
        records.push(StagedRecordEvidence::Unreadable {
            said: said.clone(),
        });
    }
    return records;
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
    let mut records: Vec<StagedRecordEvidence> = Vec::new();
    for _entry in claims {
        records.push(StagedRecordEvidence::Absent);
    }
    return records;
}

/// What:
///  Each claim's record read from the cache's descriptor,
///  and every record-shaped name there that no claim names.
/// Why:
///  A temporary record name is a write that stopped before its rename,
///  which is evidence beside the claim even though no claim derives it,
///  and a name that is neither form belongs to no claim and is not this route's evidence.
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
    let mut claimed: HashSet<u64> = HashSet::new();
    for entry in claims {
        claimed.insert(entry.guid.value());
    }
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
    let mut records: Vec<StagedRecordEvidence> = Vec::new();
    for entry in claims {
        records.push(the_claim_record(directory, entry.guid));
    }
    return (orphans, records);
}

/// What:
///  The record beside one claim's folder,
///  or what its read answered instead.
/// Why:
///  A refusal that says the file could not be read leaves the record's state unproved,
///  while a refusal that reads the file and refuses its shape says the record stands and is not one this route reads;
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
