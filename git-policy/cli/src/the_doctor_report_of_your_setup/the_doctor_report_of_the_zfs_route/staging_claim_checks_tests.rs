//! What:
//!  Controls of the repository's staging claims and of the staged forms no claim describes.
//! Why:
//!  A claim whose folder or record is missing,
//!  a claim or a record a reader refuses,
//!  a name no claim derives and a record from another boot are the states a person reads apart,
//!  and a staged folder no claim describes must never read as a folder a person may delete.
//!  Each control changes one fact of the design's state.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! expect(checkStagingClaims(withClaimReading({ kind: 'gone' }), staging, liveBoot)).toMatchObject({ field: 'claim' });
//! ```

use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::ControlHome;
use super::super::staging_claim_observations::{CacheRecordNames,ClaimReading,ClaimStranger,StagedClaimEntry,StagedRecordEvidence};
use super::{
    StagingClaimFacts,
    check_staging_claims,
};
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::DatasetGuid;
use crate::making_and_mounting_a_worktree_clone::unmounting_a_zfs_clone_folder::staged_folder_error::StagedFolderRefusal;
use crate::making_and_mounting_a_worktree_clone::unmounting_a_zfs_clone_folder::staged_folder_identity::StagedFolderIdentity;
use crate::making_and_mounting_a_worktree_clone::unmounting_a_zfs_clone_folder::staged_folder_record_text::StagedFolderRecord;
use crate::making_and_mounting_a_worktree_clone::unmounting_a_zfs_clone_folder::staging_claim::{
    CLAIM_FOLDER,
    ClaimRefusal,
    StagingClaim,
};
use crate::making_and_mounting_a_worktree_clone::unmounting_a_zfs_clone_folder::staging_folder_name::{
    staging_claim_name,
    staging_folder_name,
};
use crate::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::check_outcome::CheckOutcome;
use crate::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::handler_checks_paths_and_modes::{
    PathFacts,
    PathState,
};
use crate::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::route_test_facts_names::{
    ACCOUNT,
    CHECKOUT,
    LIVE_BOOT,
};
use crate::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::route_test_facts_paths::{
    path_facts,
    root_directory,
};
use crate::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::staging_folder_checks::{
    STAGING_FOLDER_MODE,
    StagedFolder,
    StagingFolderFacts,
};
use std::path::Path;

/// The account's cache the fixture facts name.
const CACHE: &ControlHome = &ControlHome::named("user", ".cache");

/// The GUID one control's staged forms carry.
const GUID_TEXT: &str = "1837462836473829";

/// The intent nonce a claim and its record carry.
const NONCE: &str = "9f2c41d7b0a34e6c8f5d1a2b3c4d5e6f";

/// The clone's dataset a record names.
const DATASET: &str = "zpcachyos/ROOT/cos/home/monochromatic-git-worktree-clone-datasets/one";

/// The boot a record from before this one names.
const ANOTHER_BOOT: &str = "6f1f6b6f-8f4f-4a5a-9c1f-2b3c4d5e6f70";

/// Why a record could not be read,
/// in a refusal's own words.
const AN_UNREADABLE_RECORD: &str = "the record could not be read";

/// The fixture's GUID.
fn a_guid() -> DatasetGuid {
    return DatasetGuid::parse(GUID_TEXT).expect("the fixture GUID is canonical");
}

/// The claim folder the repository's common directory names.
fn claim_folder_path() -> String {
    return Path::new(CHECKOUT)
        .join(".git")
        .join(CLAIM_FOLDER)
        .display()
        .to_string();
}

/// The claim folder at one state.
fn claim_folder(state: PathState) -> PathFacts {
    return path_facts(claim_folder_path().as_str(), state);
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

/// One claim-shaped name with the readings a control states.
fn a_claim_entry(
    reading: ClaimReading,
    record: StagedRecordEvidence,
) -> StagedClaimEntry {
    return StagedClaimEntry {
        name: staging_claim_name(a_guid()),
        guid: a_guid(),
        reading,
        record,
    };
}

/// The cache's folder and the staged forms a control states.
fn a_staging(folders: Vec<StagedFolder>) -> StagingFolderFacts {
    return StagingFolderFacts {
        cache: root_directory(CACHE, 0o700),
        account: ACCOUNT,
        folders,
    };
}

/// The staging folder a claim's name derives.
fn a_staged_folder() -> StagedFolder {
    return StagedFolder {
        name: staging_folder_name(a_guid()),
        state: PathState::Directory {
            owner: ACCOUNT,
            mode: STAGING_FOLDER_MODE,
        },
        derived: true,
        empty: true,
    };
}

/// The claim folder at the account's mode,
/// with the claims,
/// the stranger names and the cache's record names a control states.
fn the_facts(
    claims: Vec<StagedClaimEntry>,
    strangers: Vec<ClaimStranger>,
    cache_records: CacheRecordNames,
) -> StagingClaimFacts {
    return StagingClaimFacts {
        folder: claim_folder(PathState::Directory {
            owner: ACCOUNT,
            mode: 0o700,
        }),
        claims,
        strangers,
        cache_records,
    };
}

/// The pass's detail,
/// which is the sentence the report prints.
fn a_pass_detail(outcome: CheckOutcome) -> String {
    return match outcome {
        CheckOutcome::Pass {
            detail,
        } => detail,
        other => panic!("the check passed nothing: {other:?}"),
    };
}

/// The finding's field and detail.
fn a_finding(outcome: CheckOutcome) -> (String, String) {
    return match outcome {
        CheckOutcome::Finding {
            field,
            detail,
        } => (field, detail),
        other => panic!("the check found nothing: {other:?}"),
    };
}

/// The reason an unknown carries.
fn an_unknown(outcome: CheckOutcome) -> String {
    return match outcome {
        CheckOutcome::Unknown {
            reason,
        } => reason,
        other => panic!("the check proved nothing: {other:?}"),
    };
}

//region The claim folder

/// A repository with no claim folder passes,
/// and says no claim stands for it.
#[test]
fn no_claim_folder_passes() {
    let facts: StagingClaimFacts = StagingClaimFacts {
        folder: claim_folder(PathState::Absent),
        claims: Vec::new(),
        strangers: Vec::new(),
        cache_records: CacheRecordNames::Listed {
            orphans: Vec::new(),
        },
    };
    let detail: String = a_pass_detail(check_staging_claims(
        &facts,
        &a_staging(Vec::new()),
        LIVE_BOOT,
    ));
    assert!(detail.contains("no staging claim stands"), "{detail}");
}

/// A claim folder the report could not read is unknown,
/// and a claim folder that is a file or a link is a finding that leaves it in place.
#[test]
fn a_claim_folder_of_another_state_answers_its_own_outcome() {
    let unreadable: StagingClaimFacts = StagingClaimFacts {
        folder: claim_folder(PathState::Unreadable {
            why: String::from("the look was refused"),
        }),
        claims: Vec::new(),
        strangers: Vec::new(),
        cache_records: CacheRecordNames::Listed {
            orphans: Vec::new(),
        },
    };
    let reason: String = an_unknown(check_staging_claims(
        &unreadable,
        &a_staging(Vec::new()),
        LIVE_BOOT,
    ));
    assert!(reason.contains("proved by nothing"), "{reason}");
    for state in [
        PathState::WrongKind {
            found: String::from("a symbolic link"),
        },
        PathState::File {
            owner: ACCOUNT,
            mode: 0o600,
        },
    ] {
        let found: StagingClaimFacts = StagingClaimFacts {
            folder: claim_folder(state),
            claims: Vec::new(),
            strangers: Vec::new(),
            cache_records: CacheRecordNames::Listed {
                orphans: Vec::new(),
            },
        };
        let (field, detail): (String, String) = a_finding(check_staging_claims(
            &found,
            &a_staging(Vec::new()),
            LIVE_BOOT,
        ));
        assert_eq!(field, "claim-folder");
        assert!(detail.contains("left in place"), "{detail}");
    }
}

/// A name in the claim folder that no claim derives is a finding naming the name and the reader's reason.
#[test]
fn a_name_no_claim_derives_is_a_finding() {
    let facts: StagingClaimFacts = the_facts(
        Vec::new(),
        vec![ClaimStranger {
            name: String::from("README"),
            why: String::from("`README` does not carry the suffix this shape has"),
        }],
        CacheRecordNames::Listed {
            orphans: Vec::new(),
        },
    );
    let (field, detail): (String, String) = a_finding(check_staging_claims(
        &facts,
        &a_staging(Vec::new()),
        LIVE_BOOT,
    ));
    assert_eq!(field, "claim-name");
    assert!(detail.contains("README"), "{detail}");
    assert!(detail.contains("left in place"), "{detail}");
}

//endregion

//region The claims

/// A claim whose reader refuses its shape is a finding,
/// a claim that vanished after the listing is a finding,
/// and a claim the report could not read is unknown.
#[test]
fn each_claim_reading_answers_its_own_outcome() {
    let refused: StagingClaimFacts = the_facts(
        vec![a_claim_entry(
            ClaimReading::Refused {
                refusal: ClaimRefusal::Malformed {
                    said: String::from("the text is not one JSON object"),
                },
            },
            StagedRecordEvidence::Record(a_record(LIVE_BOOT)),
        )],
        Vec::new(),
        CacheRecordNames::Listed {
            orphans: Vec::new(),
        },
    );
    let (refused_field, refused_detail): (String, String) = a_finding(check_staging_claims(
        &refused,
        &a_staging(vec![a_staged_folder()]),
        LIVE_BOOT,
    ));
    assert_eq!(refused_field, "claim");
    assert!(
        refused_detail.contains("not one this route reads"),
        "{refused_detail}"
    );
    let gone: StagingClaimFacts = the_facts(
        vec![a_claim_entry(
            ClaimReading::Gone,
            StagedRecordEvidence::Record(a_record(LIVE_BOOT)),
        )],
        Vec::new(),
        CacheRecordNames::Listed {
            orphans: Vec::new(),
        },
    );
    let (gone_field, gone_detail): (String, String) = a_finding(check_staging_claims(
        &gone,
        &a_staging(vec![a_staged_folder()]),
        LIVE_BOOT,
    ));
    assert_eq!(gone_field, "claim");
    assert!(gone_detail.contains("disagree about it"), "{gone_detail}");
    let unread: StagingClaimFacts = the_facts(
        vec![a_claim_entry(
            ClaimReading::Refused {
                refusal: ClaimRefusal::Unreadable {
                    path: String::from("1837462836473829.staged"),
                    reason: String::from("the read was refused"),
                },
            },
            StagedRecordEvidence::Record(a_record(LIVE_BOOT)),
        )],
        Vec::new(),
        CacheRecordNames::Listed {
            orphans: Vec::new(),
        },
    );
    let reason: String = an_unknown(check_staging_claims(
        &unread,
        &a_staging(vec![a_staged_folder()]),
        LIVE_BOOT,
    ));
    assert!(reason.contains("its claim is unproved"), "{reason}");
}

/// A claim matched to its staged folder and its record passes with the dataset
/// and the boot the record names.
#[test]
fn a_claim_matched_to_its_folder_and_record_passes() {
    let facts: StagingClaimFacts = the_facts(
        vec![a_claim_entry(
            ClaimReading::Claim(a_claim()),
            StagedRecordEvidence::Record(a_record(LIVE_BOOT)),
        )],
        Vec::new(),
        CacheRecordNames::Listed {
            orphans: Vec::new(),
        },
    );
    let detail: String = a_pass_detail(check_staging_claims(
        &facts,
        &a_staging(vec![a_staged_folder()]),
        LIVE_BOOT,
    ));
    assert!(detail.contains("1 staging claim(s)"), "{detail}");
    assert!(detail.contains(DATASET), "{detail}");
    assert!(detail.contains(LIVE_BOOT), "{detail}");
    assert!(detail.contains("nothing here settles one"), "{detail}");
}

/// A standing claim can be refreshed while the previous handler record still names this GUID.
/// A doctor pass must not call those a match.
#[test]
fn a_different_attempt_or_identity_is_not_a_matched_staging_record() {
    let mut older = a_record(LIVE_BOOT);
    older.nonce = String::from("ffeeddccbbaa99887766554433221100");
    assert_ne!(older.nonce, a_claim().nonce);
    let mut other = a_record(LIVE_BOOT);
    other.identity.inode += 1;
    for record in [older, other] {
        let facts = the_facts(
            vec![a_claim_entry(
                ClaimReading::Claim(a_claim()),
                StagedRecordEvidence::Record(record),
            )],
            Vec::new(),
            CacheRecordNames::Listed {
                orphans: Vec::new(),
            },
        );
        let (step, said) = a_finding(check_staging_claims(
            &facts,
            &a_staging(vec![a_staged_folder()]),
            LIVE_BOOT,
        ));
        assert_eq!(step, "record", "{said}");
        assert!(said.contains("different"), "{said}");
    }
}

/// A claim and its record whose device numbers moved apart describe one folder after a reboot.
#[test]
fn a_claim_whose_device_moved_matches_its_record() {
    let mut claim = a_claim();
    claim.identity.device = claim.identity.device.wrapping_add(1);
    let facts: StagingClaimFacts = the_facts(
        vec![a_claim_entry(
            ClaimReading::Claim(claim),
            StagedRecordEvidence::Record(a_record(LIVE_BOOT)),
        )],
        Vec::new(),
        CacheRecordNames::Listed {
            orphans: Vec::new(),
        },
    );
    let detail: String = a_pass_detail(check_staging_claims(
        &facts,
        &a_staging(vec![a_staged_folder()]),
        LIVE_BOOT,
    ));
    assert!(detail.contains("1 staging claim(s)"), "{detail}");
}

/// A record from another boot passes and is reported unchanged,
/// because the design keeps it and it proves no bind of this boot.
#[test]
fn a_record_from_another_boot_is_reported_unchanged() {
    let facts: StagingClaimFacts = the_facts(
        vec![a_claim_entry(
            ClaimReading::Claim(a_claim()),
            StagedRecordEvidence::Record(a_record(ANOTHER_BOOT)),
        )],
        Vec::new(),
        CacheRecordNames::Listed {
            orphans: Vec::new(),
        },
    );
    let detail: String = a_pass_detail(check_staging_claims(
        &facts,
        &a_staging(vec![a_staged_folder()]),
        LIVE_BOOT,
    ));
    assert!(detail.contains(ANOTHER_BOOT), "{detail}");
    assert!(detail.contains("proves no bind of this boot"), "{detail}");
    assert!(detail.contains("reported unchanged"), "{detail}");
}

//endregion

//region The folder and the record beside a claim

/// A claim whose staged folder the cache's listing does not hold is a finding,
/// and one whose cache is not there is a finding too.
#[test]
fn a_claim_with_no_staged_folder_is_a_finding() {
    let facts: StagingClaimFacts = the_facts(
        vec![a_claim_entry(
            ClaimReading::Claim(a_claim()),
            StagedRecordEvidence::Record(a_record(LIVE_BOOT)),
        )],
        Vec::new(),
        CacheRecordNames::Listed {
            orphans: Vec::new(),
        },
    );
    let (no_folder_field, no_folder_detail): (String, String) = a_finding(check_staging_claims(
        &facts,
        &a_staging(Vec::new()),
        LIVE_BOOT,
    ));
    assert_eq!(no_folder_field, "folder");
    assert!(
        no_folder_detail.contains("no such folder"),
        "{no_folder_detail}"
    );
    let mut no_cache: StagingFolderFacts = a_staging(Vec::new());
    no_cache.cache = path_facts(CACHE, PathState::Absent);
    let (no_cache_field, no_cache_detail): (String, String) =
        a_finding(check_staging_claims(&facts, &no_cache, LIVE_BOOT));
    assert_eq!(no_cache_field, "folder");
    assert!(
        no_cache_detail.contains("is not there"),
        "{no_cache_detail}"
    );
}

/// A claim whose record is missing is a finding,
/// a record whose reader refuses its shape is a finding,
/// and a record the report could not read is unknown.
#[test]
fn each_record_evidence_answers_its_own_outcome() {
    let absent: StagingClaimFacts = the_facts(
        vec![a_claim_entry(
            ClaimReading::Claim(a_claim()),
            StagedRecordEvidence::Absent,
        )],
        Vec::new(),
        CacheRecordNames::Listed {
            orphans: Vec::new(),
        },
    );
    let (absent_field, absent_detail): (String, String) = a_finding(check_staging_claims(
        &absent,
        &a_staging(vec![a_staged_folder()]),
        LIVE_BOOT,
    ));
    assert_eq!(absent_field, "record");
    assert!(
        absent_detail.contains("no staged-folder record stands"),
        "{absent_detail}"
    );
    let refused: StagingClaimFacts = the_facts(
        vec![a_claim_entry(
            ClaimReading::Claim(a_claim()),
            StagedRecordEvidence::Refused {
                refusal: StagedFolderRefusal::Malformed {
                    said: String::from("its version is `v2`"),
                },
            },
        )],
        Vec::new(),
        CacheRecordNames::Listed {
            orphans: Vec::new(),
        },
    );
    let (refused_field, refused_detail): (String, String) = a_finding(check_staging_claims(
        &refused,
        &a_staging(vec![a_staged_folder()]),
        LIVE_BOOT,
    ));
    assert_eq!(refused_field, "record");
    assert!(
        refused_detail.contains("not one this route reads"),
        "{refused_detail}"
    );
    let unreadable: StagingClaimFacts = the_facts(
        vec![a_claim_entry(
            ClaimReading::Claim(a_claim()),
            StagedRecordEvidence::Unreadable {
                said: String::from(AN_UNREADABLE_RECORD),
            },
        )],
        Vec::new(),
        CacheRecordNames::Listed {
            orphans: Vec::new(),
        },
    );
    let reason: String = an_unknown(check_staging_claims(
        &unreadable,
        &a_staging(vec![a_staged_folder()]),
        LIVE_BOOT,
    ));
    assert!(reason.contains(AN_UNREADABLE_RECORD), "{reason}");
}

/// A cache the report could not read is unknown,
/// whether its state is a refusal,
/// a file or another kind.
#[test]
fn a_cache_the_report_could_not_read_is_unknown() {
    for state in [
        PathState::Unreadable {
            why: String::from("the look was refused"),
        },
        PathState::File {
            owner: ACCOUNT,
            mode: 0o600,
        },
        PathState::WrongKind {
            found: String::from("a symbolic link"),
        },
    ] {
        let facts: StagingClaimFacts = the_facts(
            Vec::new(),
            Vec::new(),
            CacheRecordNames::Listed {
                orphans: Vec::new(),
            },
        );
        let mut staging: StagingFolderFacts = a_staging(Vec::new());
        staging.cache = claim_folder(state);
        let reason: String = an_unknown(check_staging_claims(&facts, &staging, LIVE_BOOT));
        assert!(reason.contains("claim's staged folder"), "{reason}");
    }
}

/// A cache whose record names nobody could read is unknown.
#[test]
fn cache_record_names_nobody_could_read_are_unknown() {
    let facts: StagingClaimFacts = the_facts(
        Vec::new(),
        Vec::new(),
        CacheRecordNames::Unproved {
            said: String::from("the cache could not be listed"),
        },
    );
    let reason: String = an_unknown(check_staging_claims(
        &facts,
        &a_staging(Vec::new()),
        LIVE_BOOT,
    ));
    assert!(
        reason.contains("no staged-folder record is proved absent"),
        "{reason}"
    );
}

//endregion

//region The staged forms no claim describes

/// A staged folder and a record name no claim describes are named in the pass,
/// and no sentence calls the untrusted name a folder a person may delete.
#[test]
fn a_staged_form_with_no_claim_is_named_and_never_called_a_folder_to_delete() {
    let orphan_record: String =
        String::from("monochromatic-git-policy-cli-staging-1837462836473830.json");
    let facts: StagingClaimFacts = the_facts(
        Vec::new(),
        Vec::new(),
        CacheRecordNames::Listed {
            orphans: vec![orphan_record.clone()],
        },
    );
    let mut unclaimed: StagedFolder = a_staged_folder();
    unclaimed.name = staging_folder_name(
        DatasetGuid::parse("1837462836473830").expect("the second fixture GUID is canonical"),
    );
    let detail: String = a_pass_detail(check_staging_claims(
        &facts,
        &a_staging(vec![unclaimed.clone()]),
        LIVE_BOOT,
    ));
    assert!(detail.contains(unclaimed.name.as_str()), "{detail}");
    assert!(detail.contains(orphan_record.as_str()), "{detail}");
    assert!(detail.contains("nothing here removes one"), "{detail}");
    assert!(!detail.contains("delete"), "{detail}");
}

/// A name under the cache that no claim derives is no orphan this report names,
/// because a removal derives every staged form it makes from one GUID.
#[test]
fn a_staged_name_no_removal_derives_is_not_named_as_an_orphan() {
    let facts: StagingClaimFacts = the_facts(
        Vec::new(),
        Vec::new(),
        CacheRecordNames::Listed {
            orphans: Vec::new(),
        },
    );
    let mut stranger: StagedFolder = a_staged_folder();
    stranger.name = String::from("monochromatic-git-policy-cli-staging-not-a-guid");
    stranger.derived = false;
    let detail: String = a_pass_detail(check_staging_claims(
        &facts,
        &a_staging(vec![stranger.clone()]),
        LIVE_BOOT,
    ));
    assert!(!detail.contains(stranger.name.as_str()), "{detail}");
}

//endregion
