//! Controls for the handoff between a removal and the handler that receives its intent.
//! All paths are private fixtures and use no live ZFS dataset.

use super::{
    StagingClaimAttempt,
    hold_claim,
    open_claims,
    prepare_claim,
    release_attempt_claim,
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
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_root;
use std::fs::File;
use std::path::PathBuf;

/// One repository and cache.
/// The path is the same component the handler derives.
struct Places {
    common: PathBuf,
    cache: File,
    folder: PathBuf,
    guid: DatasetGuid,
    attempt: StagingClaimAttempt,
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
        let attempt =
            StagingClaimAttempt::begin(common.as_path(), guid).expect("the fixture attempt begins");
        return Self {
            common,
            cache: File::open(&cache).expect("open the disposable account cache"),
            folder: cache.join(staging_folder_name(guid)),
            guid,
            attempt,
        };
    }

    /// Run the production handoff using a fresh request.
    fn prepare(&self) -> Result<String, String> {
        let nonce = RequestNonce::fresh().expect("draw an unmount request nonce");
        prepare_claim(
            &self.common,
            &self.cache,
            self.guid,
            nonce.as_str(),
            &self.attempt,
        )?;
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

/// A reboot can give the same folder another device number.
/// The claim keeps its folder,
/// adopts the live device and a later check compares one identity,
/// both for a claim that stores a filesystem identifier and one an earlier release wrote without one.
#[test]
fn a_rebooted_device_number_is_adopted_by_the_claim() {
    for earlier in [false, true] {
        let places = Places::fresh(format!("claim-device-reboot-{earlier}").as_str());
        places.prepare().expect("write the claim");
        let claims = open_claims(&places.common, false).expect("the claim folder opens");
        let mut claim = places.read().expect("the fixture claim");
        if earlier {
            claim.identity.filesystem_id = None;
        }
        claim.identity.device = claim.identity.device.wrapping_add(1);
        write_claim(&claims, &claim).expect("the pre-reboot claim is written");
        let nonce = places
            .prepare()
            .expect("accept the same folder after the device moved");
        let taken = places.read().expect("the rewritten claim");
        let live = File::open(&places.folder).expect("open the published folder");
        let live_identity =
            StagedFolderIdentity::of(&live).expect("the published folder's identity");
        assert_eq!(taken.identity.device, live_identity.device);
        assert_eq!(taken.identity.filesystem_id, live_identity.filesystem_id);
        assert_eq!(taken.identity.inode, live_identity.inode);
        assert_eq!(taken.identity.birth, live_identity.birth);
        assert_eq!(taken.identity.owner, live_identity.owner);
        assert_eq!(taken.identity.mode, live_identity.mode);
        assert_eq!(taken.nonce, nonce);
    }
}

/// A folder that is really another one still refuses when its inode or birth time differs.
#[test]
fn a_folder_whose_inode_or_birth_time_differs_is_refused() {
    for changed in ["inode", "birth"] {
        let places = Places::fresh(format!("claim-other-folder-{changed}").as_str());
        places.prepare().expect("write the claim");
        let claims = open_claims(&places.common, false).expect("the claim folder opens");
        let live = File::open(&places.folder).expect("open the published folder");
        let live_identity =
            StagedFolderIdentity::of(&live).expect("the published folder's identity");
        let mut claim = places.read().expect("the fixture claim");
        if changed == "inode" {
            claim.identity.inode = claim.identity.inode.wrapping_add(1);
        } else {
            claim.identity.birth = match live_identity.birth {
                Some((seconds, nanos)) => Some((seconds + 1, nanos)),
                None => Some((1, 2)),
            };
        }
        write_claim(&claims, &claim).expect("the other folder's claim is written");
        let refused = places
            .prepare()
            .expect_err("refuse a folder whose inode or birth time differs");
        assert!(refused.contains("differs"), "{refused}");
    }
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

/// What:
///  A live process whose claim token a control can plant.
/// Why:
///  The service a claim names is a different long-lived process from the removal that meets its claim,
///  so the control starts a live child and names its process identity in the claim.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const child = spawnOwnedQuiet(new Command('sleep').arg(HOLD));
/// const owner = copyOwnerOfProcess(child.pid);
/// ```
/// How long the live owner child sleeps unless the control ends it first.
const LIVE_OWNER_HOLD_SECONDS: &str = "60";

fn a_live_process() -> (std::process::Child, crate::waits_logs_names_and_checksums_used_everywhere::the_failure_and_the_item_names_of_ignored_file_copies::worktree_copy_owner::CopyOwner){
    let mut command = std::process::Command::new("sleep");
    command.arg(LIVE_OWNER_HOLD_SECONDS);
    let child = monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::spawn_owned_quiet(&mut command)
        .expect("the live owner process starts");
    let owner = crate::waits_logs_names_and_checksums_used_everywhere::the_failure_and_the_item_names_of_ignored_file_copies::worktree_copy_owner::copy_owner_of_process(child.id())
        .expect("the live owner's process identity reads");
    return (child, owner);
}

/// A claim whose attempt has ended is taken over even while its process lives on.
///
/// What holds it:
///  the attempt's ending is written in the claim's own state,
///  and the process that ran the attempt is still running here.
#[test]
fn a_claim_whose_attempt_ended_is_taken_over_while_its_process_lives() {
    let places = Places::fresh("claim-attempt-ended");
    places
        .prepare()
        .expect("write the claim of a first attempt");
    let (mut child, live_owner) = a_live_process();
    let claims = open_claims(&places.common, false).expect("the claim folder opens");
    let mut claim = places.read().expect("the fixture claim");
    claim.owner = live_owner.token();
    let attempt_id = RequestNonce::fresh()
        .expect("the ended attempt's token")
        .as_str()
        .to_owned();
    claim.attempt = Some(attempt_id.clone());
    claim.attempt_ended = false;
    write_claim(&claims, &claim).expect("the live process's claim");
    release_attempt_claim(
        places.common.as_path(),
        places.guid,
        claim.owner.as_str(),
        attempt_id.as_str(),
    )
    .expect("the ended attempt gives its claim back");
    assert_eq!(
        live_owner.token(),
        claim.owner,
        "the process named by the claim still lives"
    );
    assert!(
        child.try_wait().expect("the child status reads").is_none(),
        "the process that ran the ended attempt still runs"
    );
    places
        .prepare()
        .expect("the next removal takes the ended attempt's claim over");
    let taken = places.read().expect("the taken-over claim");
    assert!(
        !taken.attempt_ended,
        "the taken-over claim is this attempt's active claim"
    );
    child.kill().expect("the live owner child ends");
    let _ended = monochromatic_starting_and_watching_programs::holding_a_child_waiting_for_it_and_reading_an_open_file_through_it::child_waited_for_within_a_ceiling::wait_within(
        child,
        monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::child_test_process::CHILD_TEST_DEADLINE,
    )
    .expect("the live owner child is reaped");
}

/// A claim whose attempt is still at work refuses the next removal.
///
/// What holds it:
///  the claim names a process that is still running,
///  and its attempt has not given the claim back.
#[test]
fn a_claim_whose_attempt_is_still_at_work_is_not_taken() {
    let places = Places::fresh("claim-attempt-active");
    places
        .prepare()
        .expect("write the claim of a first attempt");
    let claims = open_claims(&places.common, false).expect("the claim folder opens");
    let owner = crate::waits_logs_names_and_checksums_used_everywhere::the_failure_and_the_item_names_of_ignored_file_copies::worktree_copy_owner::current_copy_owner()
        .expect("this process's identity");
    let mut claim = places.read().expect("the fixture claim");
    claim.owner = owner.token();
    claim.attempt = Some(
        RequestNonce::fresh()
            .expect("the active attempt's token")
            .as_str()
            .to_owned(),
    );
    claim.attempt_ended = false;
    write_claim(&claims, &claim).expect("the live process's active claim");
    let refused = places
        .prepare()
        .expect_err("a live attempt's claim is not taken over");
    assert!(
        refused.contains(format!("process {}", owner.pid).as_str()),
        "the refusal names the owner process: {refused}"
    );
    assert!(
        refused.contains("Ways forward:")
            && refused.contains("git monochromatic-git-policy-cli service stop"),
        "the refusal says what the person can do: {refused}"
    );
    assert_eq!(
        places.read().map(|held| return held.attempt_ended),
        Some(false),
        "the active claim is left as it stood"
    );
}

/// An attempt gives its claim back when its value drops while its process lives on.
///
/// What holds it:
///  dropping the attempt value marks the claim ended,
///  and the owner token stays the live process that ran it.
#[test]
fn an_attempt_gives_its_claim_back_when_it_drops() {
    let root = fixture_root().join("claim-attempt-drop");
    let common = root.join("common");
    let cache_path = root.join("cache");
    std::fs::create_dir_all(common.as_path()).expect("create the disposable common directory");
    std::fs::create_dir_all(cache_path.as_path()).expect("create the disposable account cache");
    let cache = File::open(cache_path.as_path()).expect("open the disposable account cache");
    let guid = DatasetGuid::parse("556").expect("the fixture GUID parses");
    let attempt =
        StagingClaimAttempt::begin(common.as_path(), guid).expect("the fixture attempt begins");
    let nonce = RequestNonce::fresh().expect("draw an unmount request nonce");
    prepare_claim(common.as_path(), &cache, guid, nonce.as_str(), &attempt)
        .expect("the attempt writes its claim");
    let claims = open_claims(common.as_path(), false).expect("the claim folder opens");
    let before = read_claim(&claims, guid)
        .expect("the claim reads")
        .expect("the claim stands");
    assert!(
        before.attempt.is_some(),
        "the claim names the attempt that made it"
    );
    assert!(
        !before.attempt_ended,
        "the attempt is active before it drops"
    );
    drop(attempt);
    let after = read_claim(&claims, guid)
        .expect("the claim reads after the attempt ends")
        .expect("the claim stands as evidence");
    assert!(after.attempt_ended, "the attempt gave its claim back");
    assert_eq!(
        after.attempt, before.attempt,
        "the claim keeps naming the attempt"
    );
    assert_eq!(
        after.owner, before.owner,
        "the owner token stays that of the live process"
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
