//! Controls for the handoff between a removal and the handler that receives
//! its intent.
//! All paths are private fixtures and use no live ZFS dataset.

use super::{
    hold_claim,
    open_claims,
    prepare_claim,
};
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::{
    DatasetGuid,
    request_nonce::RequestNonce,
};
use crate::making_and_mounting_a_worktree_clone::unmounting_a_zfs_clone_folder::{
    staged_folder_identity::StagedFolderIdentity,
    staging_claim::{
        CLAIM_FOLDER,
        StagingClaim,
    },
    staging_claim_file::{
        read_claim,
        write_claim,
    },
    staging_folder_name::{
        staging_folder_name,
        staging_record_name,
    },
};
use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::fixture_root;
use std::fs::File;
use std::path::PathBuf;

/// One repository and cache.
/// The path is the same component the handler derives.
struct Places {
    common: PathBuf,
    cache: File,
    folder: PathBuf,
    guid: DatasetGuid,
}

impl Places {
    /// Use a different directory per test even in the same process.
    fn fresh(label: &str) -> Self {
        let root = fixture_root().join(label);
        let common = root.join("common");
        let cache = root.join("cache");
        std::fs::create_dir_all(&common).expect("create the disposable common directory");
        std::fs::create_dir_all(&cache).expect("create the disposable account cache");
        let guid = DatasetGuid::parse("555").expect("the fixture GUID parses");
        return Self {
            common,
            cache: File::open(&cache).expect("open the disposable account cache"),
            folder: cache.join(staging_folder_name(guid)),
            guid,
        };
    }

    /// Run the production handoff using a fresh request.
    fn prepare(&self) -> Result<String, String> {
        let nonce = RequestNonce::fresh().expect("draw an unmount request nonce");
        prepare_claim(&self.common, &self.cache, self.guid, nonce.as_str())?;
        return Ok(String::from(nonce.as_str()));
    }

    /// The same reader the staging sweep uses.
    fn read(&self) -> Option<StagingClaim> {
        let claims = open_claims(&self.common, false).expect("the private claim directory");
        return read_claim(&claims, self.guid).expect("a readable claim or a missing one");
    }
}

/// The retry changes only the request identity.
/// The copy queue remains absent.
#[test]
fn a_request_and_its_retry_name_one_folder_beside_the_copy_queue() {
    let places = Places::fresh("claim-retry");
    let nonce = places.prepare().expect("publish the first staging folder");
    let first = places.read().expect("the first claim");
    let held = File::open(&places.folder).expect("open the published folder");
    assert_eq!(first.nonce, nonce);
    assert_eq!(
        first.identity,
        StagedFolderIdentity::of(&held).expect("folder identity")
    );
    assert_eq!(first.identity.mode, 0o700);
    let retry = places.prepare().expect("reuse this command's own folder");
    assert_ne!(retry, nonce);
    assert_eq!(
        places.read(),
        Some(StagingClaim {
            nonce: retry,
            ..first
        })
    );
    assert!(
        !places
            .common
            .join(CLAIM_FOLDER)
            .with_file_name("v1")
            .exists()
    );
}

/// A released client may have created a folder without any claim.
#[test]
fn an_unclaimed_folder_never_becomes_owned_by_a_retry() {
    let places = Places::fresh("old-unclaimed");
    std::fs::create_dir(&places.folder).expect("simulate the older client");
    let sentinel = places.folder.join("keep");
    std::fs::write(&sentinel, b"standing").expect("write a sentinel");
    places
        .prepare()
        .expect("allow the handler to inspect the older folder");
    assert!(places.read().is_none());
    assert_eq!(
        std::fs::read(sentinel).expect("the sentinel remains"),
        b"standing"
    );
}

/// The name cannot overrule the recorded directory identity.
#[test]
fn a_replacement_folder_does_not_inherit_the_claim() {
    let places = Places::fresh("changed-identity");
    places.prepare().expect("write the claim");
    let saved = places.read();
    std::fs::rename(&places.folder, places.folder.with_extension("held"))
        .expect("move the original");
    std::fs::create_dir(&places.folder).expect("replace with another directory");
    assert!(
        places
            .prepare()
            .expect_err("refuse a replacement")
            .contains("differs")
    );
    assert_eq!(places.read(), saved);
}

/// Reproduce an exit between syncing the claim and publishing the name.
#[test]
fn a_retry_finishes_the_claimed_publication_only_with_the_same_inode() {
    let places = Places::fresh("interrupted-claim");
    places.prepare().expect("write a verified claim");
    let first = places.read().expect("the original claim");
    let name = staging_folder_name(places.guid);
    std::fs::rename(
        &places.folder,
        places.folder.with_file_name(format!(".{name}.preparing")),
    )
    .expect("leave the prepared folder in place");
    let nonce = places.prepare().expect("publish after the interruption");
    assert_eq!(
        places.read(),
        Some(StagingClaim {
            nonce,
            ..first
        })
    );
    assert!(places.folder.is_dir());
}

/// No wait for an inspector of the same GUID.
/// Unreadable ownership is also a refusal.
#[test]
fn a_reserved_or_unreadable_claim_is_left_alone() {
    let places = Places::fresh("reserved-claim");
    places.prepare().expect("write a claim");
    let claims = open_claims(&places.common, false).expect("hold the claims directory");
    let held = hold_claim(&claims, places.guid)
        .expect("reserve")
        .expect("a standing claim");
    let mut saved = places.read().expect("the reserved claim");
    assert!(
        places
            .prepare()
            .expect_err("another reader reserved it")
            .contains("reserve")
    );
    assert_eq!(places.read().as_ref(), Some(&saved));
    drop(held);
    saved.owner = String::from("unreadable");
    write_claim(&claims, &saved).expect("the owner token is no longer understood");
    assert!(
        places
            .prepare()
            .expect_err("no proof of death")
            .contains("owner")
    );
    assert_eq!(places.read(), Some(saved));
}

/// An absent folder with a record might still be mounted at another name.
#[test]
fn a_record_alone_cannot_authorize_a_new_folder() {
    let places = Places::fresh("orphaned-record");
    let record = places
        .folder
        .with_file_name(staging_record_name(places.guid));
    std::fs::write(&record, b"standing").expect("leave a record behind");
    assert!(
        places
            .prepare()
            .expect_err("no claim or folder")
            .contains("record")
    );
    assert!(places.read().is_none() && !places.folder.exists());
    assert_eq!(
        std::fs::read(record).expect("the record remains"),
        b"standing"
    );
}

/// A writable or redirected parent cannot hold trusted cleanup evidence.
#[test]
fn a_symlink_cannot_redirect_the_staging_claim() {
    let places = Places::fresh("redirected-claim");
    let claims = places.common.join(CLAIM_FOLDER);
    let destination = places.common.join("elsewhere");
    std::fs::create_dir(&destination).expect("make another private directory");
    std::os::unix::fs::symlink(&destination, claims.parent().expect("claims parent"))
        .expect("redirect the parent");
    assert!(places.prepare().is_err());
    assert!(!places.folder.exists());
    assert_eq!(
        std::fs::read_dir(destination)
            .expect("inspect the destination")
            .count(),
        0
    );
}
