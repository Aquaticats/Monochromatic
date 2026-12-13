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

use super::one_look_at_a_path::the_path_facts;
use super::the_staging_records_read::the_records;
use super::the_route_places::TheRoutePlaces;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::DatasetGuid;
use crate::making_and_mounting_a_worktree_clone::unmounting_a_zfs_clone_folder::staging_claim::CLAIM_FOLDER;
use crate::making_and_mounting_a_worktree_clone::unmounting_a_zfs_clone_folder::staging_claim_file::read_claim;
use crate::making_and_mounting_a_worktree_clone::unmounting_a_zfs_clone_folder::staging_folder_name::guid_of_claim_name;
use crate::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::handler_checks_paths_and_modes::{
    PathFacts,
    PathState,
};
use crate::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::staging_claim_checks::StagingClaimFacts;
use crate::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::staging_claim_observations::{CacheRecordNames,ClaimReading,ClaimStranger,StagedClaimEntry,StagedRecordEvidence};
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::entries_of_one_open_folder::{
    entry_names,
    open_folder,
};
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

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "the_staging_claims_read_tests.rs"]
mod tests;
