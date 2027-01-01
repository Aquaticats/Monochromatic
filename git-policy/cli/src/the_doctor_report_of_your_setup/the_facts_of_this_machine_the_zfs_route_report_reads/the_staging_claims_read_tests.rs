//! What:
//!  Controls of the repository's staging claims,
//!  of the record beside each claim's folder and of the record names under the account's cache that no claim names.
//! Why:
//!  The claims are read through the removal's own readers,
//!  so a control writes the shape those readers write,
//!  then adds one refused claim,
//!  one stranger name,
//!  one record from another boot,
//!  one record no claim names and one machine whose environment names no home,
//!  and reads what the report's facts answer for each.
//!  Every fixture is a folder this run throws away,
//!  so no control touches a repository's own claims or the account's cache.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const facts = theStagingClaims(common, places); // { folder, claims, strangers, cacheRecords }
//! ```

use super::the_staging_claims;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::DatasetGuid;
use crate::making_and_mounting_a_worktree_clone::unmounting_a_zfs_clone_folder::staged_folder_identity::StagedFolderIdentity;
use crate::making_and_mounting_a_worktree_clone::unmounting_a_zfs_clone_folder::staged_folder_record_text::StagedFolderRecord;
use crate::making_and_mounting_a_worktree_clone::unmounting_a_zfs_clone_folder::staging_claim::{
    CLAIM_FOLDER,
    StagingClaim,
};
use crate::making_and_mounting_a_worktree_clone::unmounting_a_zfs_clone_folder::staging_folder_name::{
    TEMPORARY_SUFFIX,
    staging_claim_name,
    staging_folder_name,
    staging_record_name,
};
use crate::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::handler_checks_paths_and_modes::PathState;
use crate::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::route_test_facts_names::{
    ACCOUNT,
    LIVE_BOOT,
};
use crate::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::staging_claim_checks::StagingClaimFacts;
use crate::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::staging_claim_observations::{CacheRecordNames, ClaimReading, StagedRecordEvidence};
use crate::the_doctor_report_of_your_setup::the_facts_of_this_machine_the_zfs_route_report_reads::the_route_places::TheRoutePlaces;
use crate::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::staging_folder_checks::STAGING_FOLDER_MODE;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture;
use std::path::{
    Path,
    PathBuf,
};

/// The GUID one control's staged forms carry.
const GUID_TEXT: &str = "1837462836473829";

/// The intent nonce a claim and its record carry.
const NONCE: &str = "9f2c41d7b0a34e6c8f5d1a2b3c4d5e6f";

/// The clone's dataset a record names.
const DATASET: &str = "zpcachyos/ROOT/cos/home/monochromatic-git-worktree-clone-datasets/one";

/// The boot a record from before this one names.
const ANOTHER_BOOT: &str = "6f1f6b6f-8f4f-4a5a-9c1f-2b3c4d5e6f70";

/// The fixture's GUID.
fn a_guid() -> DatasetGuid {
    return DatasetGuid::parse(GUID_TEXT).expect("the fixture GUID is canonical");
}

/// The claim a removal writes.
fn a_claim() -> StagingClaim {
    return StagingClaim {
        guid: a_guid(),
        nonce: String::from(NONCE),
        owner: String::from("a-removal"),
        attempt: Some(String::from("00112233445566778899aabbccddeeff")),
        attempt_ended: false,
        identity: StagedFolderIdentity {
            device: 1,
            filesystem_id: Some(7),
            inode: 2,
            birth: Some((3, 4)),
            owner: ACCOUNT,
            mode: STAGING_FOLDER_MODE,
        },
    };
}

/// The record the handler writes beside a claim's folder.
fn a_record(boot: &str) -> StagedFolderRecord {
    return StagedFolderRecord {
        component: staging_folder_name(a_guid()),
        dataset: String::from(DATASET),
        guid: a_guid(),
        identity: StagedFolderIdentity {
            device: 1,
            filesystem_id: Some(7),
            inode: 2,
            birth: Some((3, 4)),
            owner: ACCOUNT,
            mode: STAGING_FOLDER_MODE,
        },
        handle_type: 1,
        handle: vec![0xab, 0xcd],
        nonce: String::from(NONCE),
        namespace_device: 1,
        namespace_inode: 2,
        boot: String::from(boot),
    };
}

/// The repository's common Git directory under one fixture.
fn the_common(root: &Path) -> PathBuf {
    return root.join("repository").join(".git");
}

/// One claim written the way the claim's own file is written.
fn write_claim(
    common: &Path,
    claim: &StagingClaim,
) {
    let folder: PathBuf = common.join(CLAIM_FOLDER);
    std::fs::create_dir_all(folder.as_path()).expect("the claim folder");
    std::fs::write(
        folder.join(staging_claim_name(claim.guid)),
        claim.encode().as_bytes(),
    )
    .expect("the claim");
}

/// One record written the way the handler's record is written.
fn write_record(
    cache: &Path,
    record: &StagedFolderRecord,
) {
    std::fs::create_dir_all(cache).expect("the account's cache");
    std::fs::write(
        cache.join(staging_record_name(record.guid)),
        record.encode().as_bytes(),
    )
    .expect("the record");
}

/// Write the actual identity into the record.
/// A made-up device number can conceal a refusal or make the report pass with a replacement folder.
fn standing_record(
    cache: &Path,
    boot: &str,
) -> StagedFolderRecord {
    let mut record = a_record(boot);
    let path = cache.join(staging_folder_name(record.guid));
    std::fs::create_dir_all(&path).expect("a folder beside the record");
    let folder = std::fs::File::open(&path).expect("the fixture folder");
    record.identity = StagedFolderIdentity::of(&folder).expect("the live identity");
    return record;
}

/// The one claim a fixture wrote,
/// with the record beside its folder.
#[test]
fn a_claim_and_its_record_are_read_and_named_by_the_guid() {
    let root: PathBuf = fixture("staging-claims-read");
    let places: TheRoutePlaces = TheRoutePlaces::under(root.as_path());
    let common: PathBuf = the_common(root.as_path());
    let cache: PathBuf = places.the_cache_or_why().expect("a fixture names a home");
    let claim: StagingClaim = a_claim();
    write_claim(common.as_path(), &claim);
    let record = standing_record(&cache, LIVE_BOOT);
    write_record(cache.as_path(), &record);
    let facts: StagingClaimFacts = the_staging_claims(common.as_path(), &places);
    assert!(matches!(&facts.folder.state, PathState::Directory { .. }));
    assert!(facts.strangers.is_empty(), "{:?}", facts.strangers);
    assert_eq!(facts.claims.len(), 1);
    let entry = &facts.claims[0];
    assert_eq!(entry.name, staging_claim_name(a_guid()));
    let ClaimReading::Claim(read) = &entry.reading else {
        panic!("the claim was not read: {:?}", entry.reading);
    };
    assert_eq!(read.guid, claim.guid);
    assert_eq!(read.nonce, claim.nonce);
    let StagedRecordEvidence::Record(beside) = &entry.record else {
        panic!("the record was not read: {:?}", entry.record);
    };
    assert_eq!(beside.dataset, DATASET);
    assert_eq!(beside.boot, LIVE_BOOT);
    assert_eq!(
        facts.cache_records,
        CacheRecordNames::Listed {
            orphans: Vec::new(),
        }
    );
}

/// A claim file whose text is not one claim is kept as its reader's refusal.
#[test]
fn a_claim_the_reader_refuses_is_kept_as_its_refusal() {
    let root: PathBuf = fixture("staging-claims-refused");
    let places: TheRoutePlaces = TheRoutePlaces::under(root.as_path());
    let common: PathBuf = the_common(root.as_path());
    let folder: PathBuf = common.join(CLAIM_FOLDER);
    std::fs::create_dir_all(folder.as_path()).expect("the claim folder");
    std::fs::write(folder.join(staging_claim_name(a_guid())), b"not one object")
        .expect("the claim file");
    let facts: StagingClaimFacts = the_staging_claims(common.as_path(), &places);
    assert_eq!(facts.claims.len(), 1);
    assert!(matches!(
        facts.claims[0].reading,
        ClaimReading::Refused { .. }
    ));
    assert_eq!(facts.claims[0].record, StagedRecordEvidence::Absent);
}

/// A name in the claim folder that no claim derives is kept as a stranger with its reader's reason.
#[test]
fn a_name_no_claim_derives_is_a_stranger() {
    let root: PathBuf = fixture("staging-claims-stranger");
    let places: TheRoutePlaces = TheRoutePlaces::under(root.as_path());
    let common: PathBuf = the_common(root.as_path());
    let folder: PathBuf = common.join(CLAIM_FOLDER);
    std::fs::create_dir_all(folder.as_path()).expect("the claim folder");
    std::fs::write(folder.join("README"), b"a person's note").expect("the stranger");
    let facts: StagingClaimFacts = the_staging_claims(common.as_path(), &places);
    assert!(facts.claims.is_empty());
    assert_eq!(facts.strangers.len(), 1);
    assert_eq!(facts.strangers[0].name, "README");
    assert!(
        facts.strangers[0].why.contains("does not carry the suffix"),
        "{}",
        facts.strangers[0].why
    );
}

/// A record from another boot is read and kept,
/// so the report can say which boot it names.
#[test]
fn a_record_from_another_boot_is_read_unchanged() {
    let root: PathBuf = fixture("staging-claims-another-boot");
    let places: TheRoutePlaces = TheRoutePlaces::under(root.as_path());
    let common: PathBuf = the_common(root.as_path());
    let cache: PathBuf = places.the_cache_or_why().expect("a fixture names a home");
    write_claim(common.as_path(), &a_claim());
    write_record(cache.as_path(), &standing_record(&cache, ANOTHER_BOOT));
    let facts: StagingClaimFacts = the_staging_claims(common.as_path(), &places);
    let StagedRecordEvidence::Record(record) = &facts.claims[0].record else {
        panic!("the record was not read: {:?}", facts.claims[0].record);
    };
    assert_eq!(record.boot, ANOTHER_BOOT);
}

/// A record whose text the reader refuses is kept as that refusal.
#[test]
fn a_record_the_reader_refuses_is_kept_as_its_refusal() {
    let root: PathBuf = fixture("staging-claims-record-refused");
    let places: TheRoutePlaces = TheRoutePlaces::under(root.as_path());
    let common: PathBuf = the_common(root.as_path());
    let cache: PathBuf = places.the_cache_or_why().expect("a fixture names a home");
    write_claim(common.as_path(), &a_claim());
    std::fs::create_dir_all(cache.as_path()).expect("the account's cache");
    std::fs::write(cache.join(staging_record_name(a_guid())), b"{}").expect("the record file");
    let facts: StagingClaimFacts = the_staging_claims(common.as_path(), &places);
    assert!(matches!(
        facts.claims[0].record,
        StagedRecordEvidence::Refused { .. }
    ));
}

/// A record name no claim names is an orphan of the claims,
/// and a temporary record name is one too,
/// because a write that stopped before its rename still stands beside the folder.
#[test]
fn a_record_name_no_claim_names_is_an_orphan() {
    let root: PathBuf = fixture("staging-claims-orphan-record");
    let places: TheRoutePlaces = TheRoutePlaces::under(root.as_path());
    let common: PathBuf = the_common(root.as_path());
    let cache: PathBuf = places.the_cache_or_why().expect("a fixture names a home");
    std::fs::create_dir_all(cache.as_path()).expect("the account's cache");
    let written: String = staging_record_name(a_guid());
    let temporary: String = format!("{}{TEMPORARY_SUFFIX}", staging_folder_name(a_guid()));
    std::fs::write(cache.join(written.as_str()), b"{}").expect("a record a claim does not name");
    std::fs::write(cache.join(temporary.as_str()), b"{}").expect("a temporary record");
    let facts: StagingClaimFacts = the_staging_claims(common.as_path(), &places);
    assert_eq!(facts.folder.state, PathState::Absent);
    let CacheRecordNames::Listed {
        orphans,
    } = &facts.cache_records
    else {
        panic!("the cache was not listed: {:?}", facts.cache_records);
    };
    assert_eq!(orphans.len(), 2);
    for name in [&written, &temporary] {
        assert!(orphans.contains(name), "{name} is no orphan: {orphans:?}");
    }
}

/// A machine whose environment names no home leaves the record names unproved
/// and each claim's record unread,
/// rather than proving no record stands.
#[test]
fn a_machine_whose_environment_names_no_home_leaves_the_records_unproved() {
    let root: PathBuf = fixture("staging-claims-no-home");
    let mut places: TheRoutePlaces = TheRoutePlaces::under(root.as_path());
    let common: PathBuf = the_common(root.as_path());
    write_claim(common.as_path(), &a_claim());
    places.home = None;
    let facts: StagingClaimFacts = the_staging_claims(common.as_path(), &places);
    assert!(matches!(
        facts.cache_records,
        CacheRecordNames::Unproved { .. }
    ));
    assert!(matches!(
        facts.claims[0].record,
        StagedRecordEvidence::Unreadable { .. }
    ));
}

/// A claim folder that is a link is reported by its look and never opened.
#[test]
fn a_claim_folder_that_is_a_link_is_not_read() {
    let root: PathBuf = fixture("staging-claims-link");
    let places: TheRoutePlaces = TheRoutePlaces::under(root.as_path());
    let common: PathBuf = the_common(root.as_path());
    std::fs::create_dir_all(common.as_path()).expect("the repository's common directory");
    let claim_folder: PathBuf = common.join(CLAIM_FOLDER);
    let claim_parent: &Path = claim_folder
        .parent()
        .expect("the claim folder hangs under the worktree-copy folder");
    std::fs::create_dir_all(claim_parent).expect("the claim folder's parent");
    let elsewhere: PathBuf = root.join("elsewhere");
    std::fs::create_dir_all(elsewhere.as_path()).expect("the folder the link names");
    std::os::unix::fs::symlink(elsewhere.as_path(), claim_folder.as_path())
        .expect("the claim folder's link");
    let facts: StagingClaimFacts = the_staging_claims(common.as_path(), &places);
    assert_eq!(
        facts.folder.state,
        PathState::WrongKind {
            found: String::from("a symbolic link"),
        }
    );
    assert!(facts.claims.is_empty());
}

/// A cache that is there with no record stands as no orphan,
/// so the pass says nothing about a record nobody made.
#[test]
fn a_cache_with_no_record_name_has_no_orphan() {
    let root: PathBuf = fixture("staging-claims-no-record");
    let places: TheRoutePlaces = TheRoutePlaces::under(root.as_path());
    let common: PathBuf = the_common(root.as_path());
    let cache: PathBuf = places.the_cache_or_why().expect("a fixture names a home");
    std::fs::create_dir_all(cache.as_path()).expect("the account's cache");
    let facts: StagingClaimFacts = the_staging_claims(common.as_path(), &places);
    assert_eq!(
        facts.cache_records,
        CacheRecordNames::Listed {
            orphans: Vec::new(),
        }
    );
    assert_eq!(facts.folder.state, PathState::Absent);
}
