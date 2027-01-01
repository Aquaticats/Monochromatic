//! What:
//!  Controls for the staging claim's name,
//! text and one whole write.
//! Why:
//!  The claim is what proves the wrapper made a folder,
//!  so a claim of another GUID or another shape must be kept rather than read
//!  as one.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! writeStagingClaim(directory, claim); expect(readStagingClaim(directory, guid)).toEqual(claim);
//! ```

use super::{
    CLAIM_FOLDER,
    StagingClaim,
    staging_claim_path,
};
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::DatasetGuid;
use crate::making_and_mounting_a_worktree_clone::unmounting_a_zfs_clone_folder::staged_folder_identity::StagedFolderIdentity;
use crate::making_and_mounting_a_worktree_clone::unmounting_a_zfs_clone_folder::staging_claim_file::{
    read_claim,
    write_claim,
};
use crate::making_and_mounting_a_worktree_clone::unmounting_a_zfs_clone_folder::staging_claim_text::claim_from_text;
use std::path::{
    Path,
    PathBuf,
};

/// The GUID the fixtures use.
fn guid() -> DatasetGuid {
    return DatasetGuid::parse("1234").expect("the fixture GUID parses");
}

/// One claim.
fn claim() -> StagingClaim {
    return StagingClaim {
        guid: guid(),
        nonce: String::from("0123456789abcdef0123456789abcdef"),
        owner: String::from("1234~1~2"),
        attempt: Some(String::from("00112233445566778899aabbccddeeff")),
        attempt_ended: false,
        identity: StagedFolderIdentity {
            device: 4,
            filesystem_id: Some(77),
            inode: 5,
            birth: Some((1_700_000_000, 1)),
            owner: 1000,
            mode: 0o700,
        },
    };
}

/// The claim's place is beside the copy journal,
/// not inside it.
#[test]
fn the_claim_lives_beside_the_copy_journal() {
    let path: PathBuf = staging_claim_path(Path::new("/repo/.git"), guid());
    assert_eq!(
        path,
        Path::new("/repo/.git")
            .join(CLAIM_FOLDER)
            .join("1234.staged")
    );
}

/// What:
///  A claim written by an earlier release carries no attempt token or state.
/// Why:
///  The new reader must still judge it by its process owner,
///  so upgrading beside a claim a running service wrote blocks nobody wrongly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(claimFromText(earlierText, guid).attempt).toBeUndefined();
/// ```
#[test]
fn an_earlier_claim_reads_without_an_attempt() {
    let earlier = "{\"version\":\"v1\",\"kind\":\"staging-claim\",\"guid\":\"1234\",\"nonce\":\"0123456789abcdef0123456789abcdef\",\"owner\":\"1234~1~2\",\"device\":\"4\",\"inode\":\"5\",\"birth\":\"1700000000:1\",\"owner-uid\":\"1000\",\"mode\":\"0700\"}\n";
    let read = claim_from_text(earlier, guid()).expect("the earlier claim reads");
    assert_eq!(read.attempt, None);
    assert!(!read.attempt_ended);
}

/// One claim survives its text.
#[test]
fn one_claim_survives_its_text() {
    let text: String = claim().encode();
    assert_eq!(claim_from_text(text.as_str(), guid()), Ok(claim()));
}

/// A claim of another GUID is kept rather than read.
#[test]
fn a_claim_of_another_guid_is_refused() {
    let other: DatasetGuid = DatasetGuid::parse("9999").expect("the other GUID parses");
    assert!(claim_from_text(claim().encode().as_str(), other).is_err());
}

/// A claim of another shape is refused.
#[test]
fn a_foreign_shape_is_refused() {
    assert!(claim_from_text("[]", guid()).is_err());
    assert!(claim_from_text("{\"version\":\"v2\",\"kind\":\"staging-claim\"}", guid()).is_err());
}

/// The attempt fields the new writer writes are refused when malformed.
#[test]
fn a_malformed_attempt_field_is_refused() {
    let encoded = claim().encode();
    let empty_attempt = encoded.replace(
        "\"attempt\":\"00112233445566778899aabbccddeeff\"",
        "\"attempt\":\"\"",
    );
    assert_ne!(encoded, empty_attempt);
    assert!(claim_from_text(empty_attempt.as_str(), guid()).is_err());
    let bad_state = encoded.replace("\"attempt-ended\":\"false\"", "\"attempt-ended\":\"maybe\"");
    assert_ne!(encoded, bad_state);
    assert!(claim_from_text(bad_state.as_str(), guid()).is_err());
    let ended_without_attempt = claim()
        .encode()
        .replace(
            "\"attempt\":\"00112233445566778899aabbccddeeff\"",
            "\"attempt\":\"none\"",
        )
        .replace("\"attempt-ended\":\"false\"", "\"attempt-ended\":\"true\"");
    assert!(claim_from_text(ended_without_attempt.as_str(), guid()).is_err());
}

/// One whole claim is written and read back.
#[test]
fn one_whole_claim_is_written() {
    let root: PathBuf = monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_root().join("staging-claim-write");
    std::fs::create_dir_all(root.as_path()).expect("the claim folder is made");
    let directory: std::fs::File =
        std::fs::File::open(root.as_path()).expect("the claim folder opens");
    write_claim(&directory, &claim()).expect("the claim is written");
    assert_eq!(
        read_claim(&directory, guid()).expect("the claim is read"),
        Some(claim())
    );
    assert!(!root.join("1234.staged.tmp").exists());
}

/// An absent claim is no claim.
#[test]
fn an_absent_claim_is_nothing() {
    let root: PathBuf = monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_root().join("staging-claim-absent");
    std::fs::create_dir_all(root.as_path()).expect("the claim folder is made");
    let directory: std::fs::File =
        std::fs::File::open(root.as_path()).expect("the claim folder opens");
    assert_eq!(read_claim(&directory, guid()), Ok(None));
}
