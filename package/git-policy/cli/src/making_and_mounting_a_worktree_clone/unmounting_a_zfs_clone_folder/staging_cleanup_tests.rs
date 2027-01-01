//! What:
//!  Allowed and rejected fixtures for every deletion the cleanup makes.
//! Why:
//!  The cleanup deletes under an account's real cache,
//!  so an empty claimed folder must leave and a folder that holds a file,
//!  carries a mount or differs from its claim must stay with its record and claim;
//!  each fixture is its own folder under the test root.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! expect(cleanUpStagingFolder(request).word).toBe('removed'); expect(folder.exists()).toBe(false);
//! ```

use super::super::removing_the_claimed_staging_folder::clean_after_evidence;
use super::{
    CleanupOutcome,
    CleanupRequest,
    make_staging_folder,
};
use crate::linux_file_and_disk_calls::which_disk_a_folder_is_on::mounted_disks_and_their_options::{MountFacts, MOUNTINFO_PATH, read_staging_mounts};
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::DatasetGuid;
use crate::making_and_mounting_a_worktree_clone::unmounting_a_zfs_clone_folder::staged_folder_identity::StagedFolderIdentity;
use crate::making_and_mounting_a_worktree_clone::unmounting_a_zfs_clone_folder::staging_claim::StagingClaim;
use crate::making_and_mounting_a_worktree_clone::unmounting_a_zfs_clone_folder::staging_claim_file::{
    read_claim,
    write_claim,
};
use crate::making_and_mounting_a_worktree_clone::unmounting_a_zfs_clone_folder::staging_folder_name::{
    staging_claim_name,
    staging_folder_name,
    staging_record_name,
};
use std::path::PathBuf;

/// Exercise the filesystem boundary with a proved record,
/// independent of the real handler's root-only directory.
/// The receipt controls test proof.
fn clean_up_staging_folder(request: &CleanupRequest<'_>) -> CleanupOutcome {
    return clean_after_evidence(request, |_claim| return Ok(()));
}

/// The GUID the fixtures use.
fn guid() -> DatasetGuid {
    return DatasetGuid::parse("555").expect("the fixture GUID parses");
}

/// One fixture with a claim,
/// a folder and a record.
struct Fixture {
    cache_path: PathBuf,
    cache: std::fs::File,
    claims: std::fs::File,
    claims_path: PathBuf,
    claim_path: PathBuf,
    folder: PathBuf,
    record: PathBuf,
}

/// Make the cache,
/// its folder,
/// the record beside it and a claim of a dead owner.
fn fixture(name: &str) -> Fixture {
    let root: PathBuf = monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_root().join(name);
    let cache_path: PathBuf = root.join("cache");
    let claim_folder: PathBuf = root.join("claims");
    std::fs::create_dir_all(cache_path.as_path()).expect("the fixture cache is made");
    std::fs::create_dir_all(claim_folder.as_path()).expect("the fixture claim folder is made");
    let folder: PathBuf = cache_path.join(staging_folder_name(guid()));
    std::fs::create_dir_all(folder.as_path()).expect("the fixture staging folder is made");
    let record: PathBuf = cache_path.join(staging_record_name(guid()));
    std::fs::write(record.as_path(), b"record\n").expect("the fixture record is written");
    let opened: std::fs::File =
        std::fs::File::open(folder.as_path()).expect("the fixture folder opens");
    let identity: StagedFolderIdentity =
        StagedFolderIdentity::of(&opened).expect("the fixture identity is read");
    let mut ended = crate::waits_logs_names_and_checksums_used_everywhere::the_failure_and_the_item_names_of_ignored_file_copies::worktree_copy_owner::current_copy_owner().expect("a process identity");
    ended.birth_identity.push_str("-previous-process");
    let claim: StagingClaim = StagingClaim {
        guid: guid(),
        nonce: String::from("0123456789abcdef0123456789abcdef"),
        owner: ended.token(),
        attempt: Some(String::from("00112233445566778899aabbccddeeff")),
        attempt_ended: false,
        identity,
    };
    let claims: std::fs::File =
        std::fs::File::open(claim_folder.as_path()).expect("the claim folder opens");
    write_claim(&claims, &claim).expect("the claim is written");
    let claim_path: PathBuf = claim_folder.join(staging_claim_name(guid()));
    let cache: std::fs::File =
        std::fs::File::open(cache_path.as_path()).expect("the fixture cache opens");
    return Fixture {
        cache_path,
        cache,
        claims,
        claims_path: claim_folder,
        claim_path,
        folder,
        record,
    };
}

/// One request over the fixture,
/// with the mount rows the arm wants.
fn request<'a>(
    fixture: &'a Fixture,
    mounts: &'a dyn Fn() -> std::io::Result<Vec<MountFacts>>,
) -> CleanupRequest<'a> {
    return CleanupRequest {
        cache: &fixture.cache,
        cache_path: fixture.cache_path.as_path(),
        claim_directory: &fixture.claims,
        guid: guid(),
        finish_own_request: false,
        mounts,
        claim_path: fixture.claim_path.as_path(),
    };
}

/// A claim of a dead owner over an empty folder removes the folder,
/// its record and its claim.
#[test]
fn an_empty_claimed_folder_is_removed() {
    let fixture = fixture("cleanup-allowed");
    let no_mounts = || return Ok(Vec::new());
    let outcome: CleanupOutcome = clean_up_staging_folder(&request(&fixture, &no_mounts));
    assert_eq!(
        outcome,
        CleanupOutcome::Removed {
            record: true,
            claim: true
        }
    );
    assert!(!fixture.folder.exists());
    assert!(!fixture.record.exists());
    assert!(!fixture.claim_path.exists());
}

/// What:
///  A claimed empty folder the root handler left no record for is removed with its claim,
///  by the proof a real removal runs.
/// Why:
///  A handler that unmounts a clone at its slot binds nothing onto the folder and writes no record,
///  and each removal left a folder and a claim behind (issue 7227).
#[test]
fn an_empty_claimed_folder_without_a_record_is_removed_by_the_real_proof() {
    let fixture = fixture("cleanup-without-a-record");
    std::fs::remove_file(fixture.record.as_path()).expect("the handler wrote no record");
    let no_mounts = || return Ok(Vec::new());
    let outcome: CleanupOutcome =
        super::super::removing_the_claimed_staging_folder::clean_up_staging_folder(&request(
            &fixture, &no_mounts,
        ));
    assert_eq!(
        outcome,
        CleanupOutcome::Removed {
            record: false,
            claim: true
        }
    );
    assert!(!fixture.folder.exists());
    assert!(!fixture.claim_path.exists());
}

/// What:
///  Without a record,
///  a file in the folder,
///  a mount over it and a record still being written each keep the folder and its claim.
/// Why:
///  A missing record proves only that the handler bound nothing,
///  so every other check still decides.
#[test]
fn a_folder_without_a_record_is_kept_where_another_check_refuses() {
    use crate::making_and_mounting_a_worktree_clone::unmounting_a_zfs_clone_folder::staging_folder_name::staging_temporary_name;
    let unreadable_mounts = || return Err(std::io::Error::other("the mount table did not read"));
    let no_mounts = || return Ok(Vec::new());
    let arms: [(&str, &dyn Fn() -> std::io::Result<Vec<MountFacts>>); 3] = [
        ("holds-entries", &no_mounts),
        ("mount-table", &unreadable_mounts),
        ("temporary-record", &no_mounts),
    ];
    for (arm, mounts) in arms {
        let fixture = fixture(format!("cleanup-without-a-record-{arm}").as_str());
        std::fs::remove_file(fixture.record.as_path()).expect("the handler wrote no record");
        if arm == "holds-entries" {
            std::fs::write(fixture.folder.join("kept.txt"), b"kept\n").expect("a file is left");
        }
        if arm == "temporary-record" {
            std::fs::write(
                fixture.cache_path.join(staging_temporary_name(guid())),
                b"half a record\n",
            )
            .expect("a record is being written");
        }
        let outcome: CleanupOutcome =
            super::super::removing_the_claimed_staging_folder::clean_up_staging_folder(&request(
                &fixture, mounts,
            ));
        assert_eq!(outcome.word(), "kept", "{arm}: {outcome:?}");
        assert!(fixture.folder.exists(), "{arm}: the folder stays");
        assert!(fixture.claim_path.exists(), "{arm}: the claim stays");
    }
}

/// A folder that holds a file is kept with its record and claim.
#[test]
fn a_folder_that_holds_a_file_is_kept() {
    let fixture = fixture("cleanup-holds-file");
    std::fs::write(fixture.folder.join("sentinel"), b"keep me").expect("the sentinel is written");
    let no_mounts = || return Ok(Vec::new());
    let outcome: CleanupOutcome = clean_up_staging_folder(&request(&fixture, &no_mounts));
    assert!(
        matches!(outcome, CleanupOutcome::Kept { ref step, .. } if step == "holds-entries"),
        "{outcome:?}"
    );
    assert!(fixture.folder.join("sentinel").exists());
    assert!(fixture.record.exists());
    assert!(fixture.claim_path.exists());
}

/// A folder a mount row names is kept.
#[test]
fn a_folder_a_mount_names_is_kept() {
    let fixture = fixture("cleanup-mount");
    let row = |path: PathBuf| {
        return move || {
            return Ok(vec![MountFacts {
                mount_id: 9,
                parent_id: 1,
                root: PathBuf::from("/"),
                optional_fields: Vec::new(),
                mount_point: path.clone(),
                filesystem_type: String::from("zfs"),
                source: String::from("pool/cache"),
                mount_options: Vec::new(),
                super_options: Vec::new(),
            }]);
        };
    };
    let mounts = row(fixture.folder.clone());
    let outcome: CleanupOutcome = clean_up_staging_folder(&request(&fixture, &mounts));
    assert!(
        matches!(outcome, CleanupOutcome::Kept { ref step, .. } if step == "mount"),
        "{outcome:?}"
    );
    assert!(fixture.folder.exists());
}

/// A folder whose identity moved from the claim is kept.
#[test]
fn a_folder_whose_identity_moved_is_kept() {
    let fixture = fixture("cleanup-identity");
    let claims: std::fs::File =
        std::fs::File::open(fixture.claims_path.as_path()).expect("the claim folder opens again");
    let mut claim: StagingClaim = read_claim(&claims, guid())
        .expect("the claim is read")
        .expect("the claim is there");
    claim.identity.inode += 1;
    write_claim(&claims, &claim).expect("the moved claim is written");
    let no_mounts = || return Ok(Vec::new());
    let outcome: CleanupOutcome = clean_up_staging_folder(&request(&fixture, &no_mounts));
    assert!(
        matches!(outcome, CleanupOutcome::Kept { ref step, .. } if step == "identity"),
        "{outcome:?}"
    );
    assert!(fixture.folder.exists());
}

/// A folder whose device number alone moved after a reboot is removed with its record and claim.
#[test]
fn a_folder_whose_device_moved_after_a_reboot_is_removed() {
    let fixture = fixture("cleanup-device-reboot");
    let claims: std::fs::File =
        std::fs::File::open(fixture.claims_path.as_path()).expect("the claim folder opens again");
    let mut claim: StagingClaim = read_claim(&claims, guid())
        .expect("the claim is read")
        .expect("the claim is there");
    claim.identity.device = claim.identity.device.wrapping_add(1);
    write_claim(&claims, &claim).expect("the pre-reboot claim is written");
    let no_mounts = || return Ok(Vec::new());
    let outcome: CleanupOutcome = clean_up_staging_folder(&request(&fixture, &no_mounts));
    assert_eq!(
        outcome,
        CleanupOutcome::Removed {
            record: true,
            claim: true
        }
    );
    assert!(!fixture.folder.exists());
}

/// A claim whose folder is absent is released,
/// not kept forever.
#[test]
fn a_claim_without_a_folder_is_released() {
    let fixture = fixture("cleanup-no-folder");
    std::fs::remove_file(&fixture.record).expect("the handler never wrote a record");
    std::fs::remove_dir(fixture.folder.as_path()).expect("the fixture folder is removed");
    let no_mounts = || return Ok(Vec::new());
    let outcome: CleanupOutcome = clean_up_staging_folder(&request(&fixture, &no_mounts));
    assert_eq!(outcome, CleanupOutcome::ReleasedNoFolder);
    assert!(!fixture.claim_path.exists());
}

/// A clone with no claim leaves the folder and reports it.
#[test]
fn a_folder_without_a_claim_is_kept() {
    let fixture = fixture("cleanup-no-claim");
    std::fs::remove_file(fixture.claim_path.as_path()).expect("the fixture claim is removed");
    let no_mounts = || return Ok(Vec::new());
    let outcome: CleanupOutcome = clean_up_staging_folder(&request(&fixture, &no_mounts));
    assert!(
        matches!(outcome, CleanupOutcome::Kept { ref step, .. } if step == "claim"),
        "{outcome:?}"
    );
    assert!(fixture.folder.exists());
}

/// A claim whose attempt ended is cleaned while its process lives on.
#[test]
fn a_folder_whose_attempt_ended_is_cleaned_while_its_owner_lives() {
    let fixture = fixture("cleanup-attempt-ended");
    let owner = crate::waits_logs_names_and_checksums_used_everywhere::the_failure_and_the_item_names_of_ignored_file_copies::worktree_copy_owner::current_copy_owner()
        .expect("this process's owner token");
    let mut claim = read_claim(&fixture.claims, guid())
        .expect("the claim read")
        .expect("the current claim");
    claim.owner = owner.token();
    claim.attempt = Some(String::from("00112233445566778899aabbccddeeff"));
    claim.attempt_ended = true;
    write_claim(&fixture.claims, &claim).expect("the ended attempt's claim");
    let no_mounts = || return Ok(Vec::new());
    let outcome: CleanupOutcome = clean_up_staging_folder(&request(&fixture, &no_mounts));
    assert_eq!(
        outcome,
        CleanupOutcome::Removed {
            record: true,
            claim: true
        }
    );
    assert!(!fixture.folder.exists());
}

/// A claim whose owner is still alive keeps the folder.
#[test]
fn a_folder_whose_owner_lives_is_kept() {
    let fixture = fixture("cleanup-owner-live");
    // The test process owns the claim,
    // so its token names a live owner.
    let owner = crate::waits_logs_names_and_checksums_used_everywhere::the_failure_and_the_item_names_of_ignored_file_copies::worktree_copy_owner::current_copy_owner()
        .expect("this process's owner token");
    let no_mounts = || return Ok(Vec::new());
    let request = request(&fixture, &no_mounts);
    let mut claim = read_claim(&fixture.claims, guid())
        .expect("the claim read")
        .expect("the current claim");
    claim.owner = owner.token();
    write_claim(&fixture.claims, &claim).expect("the live owner");
    let outcome: CleanupOutcome = clean_up_staging_folder(&request);
    assert!(
        matches!(outcome, CleanupOutcome::Kept { ref step, .. } if step == "owner"),
        "{outcome:?}"
    );
    assert!(fixture.folder.exists());
}

/// What:
///  A folder that stands for the same clone is no second folder and no refusal.
/// Why:
///  The removal makes the folder before it asks the handler to bind it,
///  and an interrupted removal of the same clone leaves the folder standing,
///  so a run that meets its own folder goes on with it rather than refusing
///  (issue 6669's second cause,
/// and the state issue 6673's arm makes).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(makeStagingFolder(cache, guid)).toBe(false);
/// ```
#[test]
fn a_folder_that_stands_is_no_second_folder() {
    let fixture = fixture("make-folder-stands");
    let made: bool =
        make_staging_folder(&fixture.cache, guid()).expect("the standing folder is the state owed");
    assert!(!made, "the folder stood, so this step made none");
    assert!(fixture.folder.exists(), "the folder is still there");
}

/// What:
///  A new folder under a group-inheriting cache meets the unmount handler's exact mode check,
///  and retrying a removal repairs only an empty private folder with the extra bit.
/// Why:
///  Linux passes setgid from a directory to its new children even when the
///  caller supplies only owner permissions to mkdirat.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// setGroupInheritance(cache); makeStagingFolder(cache, guid); expect(mode(folder)).toBe(0o700);
/// ```
#[test]
fn a_private_empty_staging_folder_sheds_group_inheritance_on_creation_or_retry() {
    use std::os::unix::fs::{
        MetadataExt,
        PermissionsExt,
    };

    let fixture = fixture("cache-with-group-inheritance");
    std::fs::remove_dir(&fixture.folder).expect("the fixture starts without a staging folder");
    let required = 0o700;
    let inherited = libc::S_ISGID | required;
    let mode = |folder: &std::path::Path| {
        return folder.metadata().expect("the folder can be read").mode() & 0o7777;
    };
    fixture
        .cache
        .set_permissions(std::fs::Permissions::from_mode(inherited))
        .expect("the cache passes its group to new folders");
    assert_eq!(mode(&fixture.cache_path), inherited);
    assert!(make_staging_folder(&fixture.cache, guid()).expect("make a fresh folder"));
    assert_eq!(mode(&fixture.folder), required);
    std::fs::set_permissions(&fixture.folder, std::fs::Permissions::from_mode(inherited))
        .expect("model a staging folder left by the old build");
    let original = fixture
        .folder
        .metadata()
        .expect("the original folder")
        .ino();
    assert!(!make_staging_folder(&fixture.cache, guid()).expect("retry a removal"));
    assert_eq!(mode(&fixture.folder), required);
    assert_eq!(
        fixture.folder.metadata().expect("after retry").ino(),
        original
    );

    let file = fixture.folder.join("keep");
    std::fs::write(&file, b"keep").expect("give the directory another use");
    std::fs::set_permissions(&fixture.folder, std::fs::Permissions::from_mode(inherited))
        .expect("repeat the mode on a nonempty folder");
    assert!(!make_staging_folder(&fixture.cache, guid()).expect("the handler checks its contents"));
    assert_eq!(mode(&fixture.folder), inherited);
    assert_eq!(std::fs::read(&file).expect("preserved content"), b"keep");

    std::fs::remove_file(&file).expect("make the directory empty again");
    let other = inherited | libc::S_IXGRP;
    std::fs::set_permissions(&fixture.folder, std::fs::Permissions::from_mode(other))
        .expect("a permission outside the one change a retry recognizes");
    assert!(!make_staging_folder(&fixture.cache, guid()).expect("leave the other mode alone"));
    assert_eq!(mode(&fixture.folder), other);
}

/// What:
///  A link at the folder's name is refused rather than read as the folder.
/// Why:
///  The answer that keeps a standing folder is about a directory,
///  and a link at the name is the one entry this route must never take for its own folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(() => makeStagingFolder(cache, guid)).toThrow();
/// ```
#[test]
fn a_link_at_the_folders_name_is_refused() {
    let fixture = fixture("make-folder-link");
    std::fs::remove_dir(fixture.folder.as_path()).expect("the fixture folder is removed");
    std::os::unix::fs::symlink(fixture.cache_path.as_path(), fixture.folder.as_path())
        .expect("the link is made at the folder's name");
    let refused: Result<bool, String> = make_staging_folder(&fixture.cache, guid());
    assert!(
        refused.is_err(),
        "a link is not the folder this route made: {refused:?}"
    );
}

/// A failed inspection must preserve all three names even when the claimed folder is empty.
#[test]
fn a_failed_or_partial_mount_table_keeps_the_entire_staging_record() {
    let fixture = fixture("cleanup-mount-read-refused");
    let table = fixture.cache_path.join("injected-mountinfo");
    let rows = || return read_staging_mounts(&table);
    let live = std::fs::read(MOUNTINFO_PATH).expect("the kernel's own table");
    assert!(live.ends_with(b"\n"));
    let claim = std::fs::read(&fixture.claim_path).expect("the fixture's claim");
    let record = std::fs::read(&fixture.record).expect("the fixture's record");
    let mut missing_end = live.clone();
    missing_end.pop();
    let mut skipped = live.clone();
    skipped.extend_from_slice(b"truncated mount row\n");
    for sample in [None, Some(Vec::new()), Some(missing_end), Some(skipped)] {
        if let Some(bytes) = sample {
            std::fs::write(&table, bytes).expect("supply the unreadable table");
        }
        let outcome = clean_up_staging_folder(&request(&fixture, &rows));
        match outcome {
            CleanupOutcome::Kept {
                step,
                said,
            } => {
                assert_eq!(step, "mount-table");
                assert!(said.contains(MOUNTINFO_PATH), "{said}");
                assert!(
                    said.contains(fixture.folder.to_string_lossy().as_ref()),
                    "{said}"
                );
            }
            other => panic!("no proof that the folder is clear of mounts: {other:?}"),
        }
        assert!(fixture.folder.is_dir());
        assert_eq!(
            std::fs::read(&fixture.claim_path).expect("claim retained"),
            claim
        );
        assert_eq!(
            std::fs::read(&fixture.record).expect("record retained"),
            record
        );
    }
    std::fs::write(&table, live).expect("supply every kernel row");
    let settled = clean_up_staging_folder(&request(&fixture, &rows));
    assert!(
        matches!(
            settled,
            CleanupOutcome::Removed {
                record: true,
                claim: true
            }
        ),
        "{settled:?}"
    );
    assert!(!fixture.folder.exists());
}

/// A malformed owner does not prove that its command has exited.
#[test]
fn an_unreadable_owner_keeps_the_staging_claim_and_record() {
    let fixture = fixture("cleanup-unknown-owner");
    let mut claim = read_claim(&fixture.claims, guid())
        .expect("the claim read")
        .expect("a claim");
    claim.owner = String::from("unreadable");
    write_claim(&fixture.claims, &claim).expect("the broken owner token");
    let no_mounts = || return Ok(Vec::new());
    let cleanup = request(&fixture, &no_mounts);
    let outcome = clean_up_staging_folder(&cleanup);
    assert!(
        matches!(outcome,CleanupOutcome::Kept{ref step,..} if step == "owner"),
        "{outcome:?}"
    );
    assert!(fixture.folder.is_dir());
    assert!(fixture.claim_path.is_file());
    assert!(fixture.record.is_file());
}

/// The handler can replace the record during the mount scan.
/// A pass must confirm the record again before it removes any name.
#[test]
fn a_lost_record_proof_during_the_scan_keeps_all_names() {
    let fixture = fixture("cleanup-record-replaced");
    let checked = std::cell::Cell::new(false);
    let rows = || {
        checked.set(true);
        return Ok(Vec::new());
    };
    let outcome = clean_after_evidence(&request(&fixture, &rows), |_claim| {
        if checked.get() {
            return Err(String::from("record changed"));
        }
        return Ok(());
    });
    assert!(
        matches!(outcome,CleanupOutcome::Kept{ref step,..} if step=="record"),
        "{outcome:?}"
    );
    assert!(fixture.folder.is_dir());
    assert!(fixture.claim_path.is_file());
    assert!(fixture.record.is_file());
}

/// A crash during publication leaves only the preparing name.
/// A later request needs the claim to tell whether that private directory is ours.
#[test]
fn a_missing_final_folder_does_not_abandon_a_pending_publication() {
    let fixture = fixture("cleanup-preparing");
    let pending = fixture
        .cache_path
        .join(format!(".{}.preparing", staging_folder_name(guid())));
    std::fs::rename(&fixture.folder, &pending).expect("the unpublished folder");
    std::fs::remove_file(&fixture.record).expect("no handler has run yet");
    let no_mounts = || return Ok(Vec::new());
    let outcome = clean_up_staging_folder(&request(&fixture, &no_mounts));
    assert!(
        matches!(outcome,CleanupOutcome::Kept{ref step,..} if step == "preparing"),
        "{outcome:?}"
    );
    assert!(pending.is_dir());
    assert!(fixture.claim_path.is_file());
}

/// Losing the staging name is not permission to discard evidence that the handler saw it.
/// Only a claim with no remaining work can be released.
#[test]
fn a_record_without_its_folder_keeps_the_claim_for_inspection() {
    let fixture = fixture("cleanup-orphan-record");
    std::fs::remove_dir(&fixture.folder).expect("remove the empty staging folder");
    let no_mounts = || return Ok(Vec::new());
    let outcome = clean_up_staging_folder(&request(&fixture, &no_mounts));
    assert!(
        matches!(outcome,CleanupOutcome::Kept{ref step,..} if step == "record"),
        "{outcome:?}"
    );
    assert!(fixture.record.is_file());
    assert!(fixture.claim_path.is_file());
}

/// Another process can replace an empty directory while the mount table is read.
/// The held descriptor still describes the old directory after the change.
#[test]
fn a_folder_replaced_during_the_mount_check_keeps_both_folders() {
    let fixture = fixture("cleanup-replaced-while-reading-mounts");
    let old = fixture.cache_path.join("original");
    let move_the_folder = || {
        std::fs::rename(&fixture.folder, &old)?;
        std::fs::create_dir(&fixture.folder)?;
        return Ok(Vec::new());
    };
    let outcome = clean_up_staging_folder(&request(&fixture, &move_the_folder));
    assert!(
        matches!(outcome, CleanupOutcome::Kept { .. }),
        "{outcome:?}"
    );
    assert!(old.is_dir() && fixture.folder.is_dir());
    assert!(fixture.record.exists() && fixture.claim_path.exists());
}

/// A retry can change the claim's nonce without changing the staging folder.
/// Only the process that proved the new claim can release it.
#[test]
fn a_claim_renewed_during_the_mount_check_stays_with_its_folder() {
    let fixture = fixture("cleanup-renewed-while-reading-mounts");
    let mut renewed = read_claim(&fixture.claims, guid())
        .expect("the original claim is readable")
        .expect("the original claim exists");
    renewed.nonce = renewed.nonce.chars().rev().collect();
    let renew_the_claim = || {
        write_claim(&fixture.claims, &renewed).expect("the retry replaces the claim");
        return Ok(Vec::new());
    };
    let outcome = clean_up_staging_folder(&request(&fixture, &renew_the_claim));
    assert!(
        matches!(outcome, CleanupOutcome::Kept { .. }),
        "{outcome:?}"
    );
    assert!(fixture.folder.is_dir() && fixture.record.exists());
    assert_eq!(
        read_claim(&fixture.claims, guid()).expect("the renewed claim remains readable"),
        Some(renewed)
    );
}

/// A pending record can be an unrelated file left by another attempt.
/// Neither an empty folder nor a stale final record makes it ours.
#[test]
fn an_unproved_temporary_record_cannot_be_orphaned_by_cleanup() {
    let fixture = fixture("cleanup-unproved-temporary");
    let pending = fixture
        .cache_path
        .join(super::staging_temporary_name(guid()));
    let content = b"the handler has not finished writing";
    std::fs::write(&pending, content).expect("the unproved temporary record");
    let no_mounts = || return Ok(Vec::new());
    let outcome = clean_up_staging_folder(&request(&fixture, &no_mounts));
    assert!(
        matches!(outcome,CleanupOutcome::Kept{ref step,..} if step=="temporary-record"),
        "{outcome:?}"
    );
    assert_eq!(
        std::fs::read(&pending).expect("no unlink of the pending file"),
        content
    );
    assert!(fixture.claim_path.is_file());
    assert!(fixture.folder.is_dir());
    assert!(fixture.record.is_file());
}
