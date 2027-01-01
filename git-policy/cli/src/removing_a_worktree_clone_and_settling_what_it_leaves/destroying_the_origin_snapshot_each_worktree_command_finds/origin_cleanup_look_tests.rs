//! What:
//!  The controls of the look:
//!  the healthy empty folder,
//!  one record that finishes,
//!  one that blocks and speaks once,
//!  a foreign entry,
//!  and a record this reader refuses.
//! Why:
//!  The look destroys a snapshot and the project fixed when it prints,
//!  so each control reads both the folder's state and the lines a person sees.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const answer = theOriginCleanupLook({ commonDir, reads, device, now });
//! expect(answer.lines).toHaveLength(1);
//! ```

use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::dataset_guid::DatasetGuid;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_inventory::LiveObject;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_reads::RemovalPoolReads;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::reading_and_writing_the_record_of_an_owed_snapshot_cleanup::origin_cleanup_fixtures::VisiblePool;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::reading_and_writing_the_record_of_an_owed_snapshot_cleanup::origin_cleanup_fixtures::{
    ORIGIN_DATASET,
    OWN,
    an_owed_record,
    the_bytes,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::destroying_the_origin_snapshot_each_worktree_command_finds::origin_cleanup_look::{
    LookAnswer,
    OriginCleanupLook,
    PendingOrigins,
    the_origin_cleanup_look,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::reading_and_writing_the_record_of_an_owed_snapshot_cleanup::origin_cleanup_lines::line_of_a_destruction;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::reading_and_writing_the_record_of_an_owed_snapshot_cleanup::origin_cleanup_publication::CleanupFolder;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::reading_and_writing_the_record_of_an_owed_snapshot_cleanup::origin_cleanup_record::{
    CleanupBlock,
    OriginCleanupRecord,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::reading_and_writing_the_record_of_an_owed_snapshot_cleanup::origin_cleanup_words::BlockReason;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::taking_snapshots_for_the_zfs_clone_route::snapshot_batch_send::SnapshotDestroyDevice;
use monochromatic_zfs_request_to_openzfs_kernel_device::{
    DatasetIdentity,
    DeviceError,
    NvList,
};
use std::cell::{
    Cell,
    RefCell,
};
use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;
use std::rc::Rc;

/// The moment every look records.
const NOW: &str = "2026-11-25T09:15:01-05:00";
/// A record mode the cleanup reader refuses because another account may write it.
const A_RECORD_MODE_THE_READER_REFUSES: u32 = 0o664;
/// The private mode the cleanup folder has.
const THE_PRIVATE_FOLDER_MODE: u32 = 0o700;

/// A manual command is offered only for the record's live snapshot with no dependent.
#[test]
fn doctor_only_offers_manual_cleanup_after_verifying_a_free_origin() {
    let free = VisiblePool::free();
    let record = an_owed_record();
    let advice = super::doctor_advice(&record, &free);
    assert!(advice.contains("zfs destroy -- "), "{advice}");
    assert!(advice.contains(&record.full_snapshot_name()), "{advice}");
    assert!(free.present.get());
    let held = VisiblePool::holding();
    let blocked = super::doctor_advice(&record, &held);
    assert!(blocked.contains("zfs holds -- "), "{blocked}");
    assert!(blocked.contains("zfs list -o clones -- "), "{blocked}");
    assert!(!blocked.contains("zfs destroy "), "{blocked}");
    assert!(held.present.get());
    let deferred = super::doctor_advice(&record, &VisiblePool::deferred());
    assert!(
        deferred.contains("zfs list -o defer_destroy -- "),
        "{deferred}"
    );
    assert!(!deferred.contains("zfs destroy "), "{deferred}");
    free.present.set(false);
    let done = super::doctor_advice(&record, &free);
    assert!(done.contains("already absent"), "{done}");
    assert!(!done.contains("zfs destroy "), "{done}");
}

/// An ordinary OpenZFS hold leaves defer_destroy off.
/// It must prevent even a destroy request.
/// Missing userrefs is different from a verified count of zero.
#[test]
fn a_user_hold_or_an_unknown_count_stops_the_request_even_without_a_deferred_mark() {
    for (case, holds, expected) in [
        ("held-origin", Some(1), "1 hold(s)"),
        ("unknown-holds", None, "hold count could not be read"),
    ] {
        let (common, folder) = a_folder(case);
        folder
            .publish(&an_owed_record())
            .expect("a published record");
        let pool = VisiblePool {
            holds,
            ..VisiblePool::free()
        };
        let device = OneDestroy {
            present: Rc::clone(&pool.present),
            sent: RefCell::new(Vec::new()),
        };
        let result = the_origin_cleanup_look(&OriginCleanupLook {
            common_dir: &common,
            reads: &pool,
            device: &device,
            now: NOW,
        });
        assert!(
            device.sent.borrow().is_empty(),
            "{case} reached the destroy device"
        );
        assert!(pool.present.get());
        assert_eq!(result.blocked, 1, "{result:?}");
        assert!(result.lines[0].contains(expected), "{result:?}");
        let advice = super::doctor_advice(&an_owed_record(), &pool);
        assert!(!advice.contains("zfs destroy "), "{advice}");
        std::fs::remove_dir_all(common).expect("remove the fixture");
    }
}

/// The guest kept the right record after a hold,
/// but the first retry tried to write a fractional timestamp ending in `Z`.
/// The original removal's record format refused that write.
#[test]
fn a_real_command_clock_can_republish_a_block_and_a_repeat_is_quiet() {
    let (common, folder) = a_folder("real-clock");
    folder
        .publish(&an_owed_record())
        .expect("the original removal left its record");
    let retry = || {
        let pending = PendingOrigins::before_command(&common).expect("one older record");
        return pending.after_opening_with(|| return Err(String::from("fixture gate refused")));
    };
    let first: LookAnswer = retry();
    assert_eq!(first.blocked, 1, "{first:?}");
    assert_eq!(first.refused, 0, "{first:?}");
    assert_eq!(first.lines.len(), 1);
    assert!(first.lines[0].contains("fixture gate refused"), "{first:?}");
    let next: LookAnswer = retry();
    assert_eq!(next.blocked, 1, "{next:?}");
    assert!(next.lines.is_empty(), "{next:?}");
    std::fs::remove_dir_all(common).expect("remove the fixture");
}

/// A removal publishes its own record only after it unmounts and destroys the clone.
/// This command must not ask the kernel again for an origin it has just failed to destroy.
#[test]
fn a_worktree_command_does_not_retry_the_record_it_has_just_created() {
    let (common, folder) = a_folder("created-during-command");
    let other = folder.path().join("notes.txt");
    std::fs::write(&other, b"foreign").expect("an older entry");
    let earlier = PendingOrigins::before_command(&common).expect("the older entry");
    let own = an_owed_record();
    folder
        .publish(&own)
        .expect("the removal keeps its own pending origin");
    let old_report = earlier.attempt_records(&|_: &OriginCleanupRecord| {
        panic!("the new record is not an older origin")
    });
    assert_eq!(old_report.refused, 1);
    assert!(old_report.lines[0].contains("notes.txt"));
    assert!(folder.path().join(&own.origin_snapshot).exists());
    let later = PendingOrigins::before_command(&common).expect("the next command sees the origin");
    let attempts: Cell<usize> = Cell::new(0);
    let answer = later.attempt_records(&|record: &OriginCleanupRecord| {
        assert_eq!(record, &own);
        attempts.set(attempts.get() + 1);
        return super::CleanupOutcome::Finished {
            destroyed: None,
        };
    });
    assert_eq!(attempts.get(), 1);
    assert_eq!(answer.finished, 1);
    assert!(!folder.path().join(&own.origin_snapshot).exists());
    assert_eq!(
        std::fs::read(other).expect("the foreign entry remains"),
        b"foreign"
    );
    std::fs::remove_dir_all(common).expect("remove the fixture");
}

/// One throwaway common directory with the cleanup folder made.
fn a_folder(name: &str) -> (PathBuf, CleanupFolder) {
    let common: PathBuf = fixture(&format!("origin-cleanup-look-{name}"));
    std::fs::create_dir_all(common.as_path()).expect("the common directory");
    let folder: CleanupFolder =
        CleanupFolder::open_or_create(common.as_path()).expect("the folder is made");
    return (common, folder);
}

#[test]
fn a_repository_with_no_cleanup_folder_prints_nothing_and_opens_nothing() {
    let common: PathBuf = fixture("origin-cleanup-look-absent");
    std::fs::create_dir_all(common.as_path()).expect("the common directory");
    let pool: VisiblePool = VisiblePool::holding();
    let device: OneDestroy = OneDestroy {
        present: Rc::clone(&pool.present),
        sent: RefCell::new(Vec::new()),
    };
    let answer: LookAnswer = the_origin_cleanup_look(&OriginCleanupLook {
        common_dir: common.as_path(),
        reads: &pool,
        device: &device,
        now: NOW,
    });
    assert!(answer.lines.is_empty(), "the healthy case says nothing");
    assert_eq!(answer.finished + answer.blocked + answer.refused, 0);
    assert!(device.sent.borrow().is_empty());
}

#[test]
fn a_free_record_is_destroyed_and_its_record_and_lines_end() {
    let (common, folder) = a_folder("finished");
    folder
        .publish(&an_owed_record())
        .expect("the record is written");
    let pool: VisiblePool = VisiblePool::free();
    let device: OneDestroy = OneDestroy {
        present: Rc::clone(&pool.present),
        sent: RefCell::new(Vec::new()),
    };
    let answer: LookAnswer = the_origin_cleanup_look(&OriginCleanupLook {
        common_dir: common.as_path(),
        reads: &pool,
        device: &device,
        now: NOW,
    });
    assert_eq!(answer.finished, 1);
    assert_eq!(answer.lines.len(), 1, "one line for the destruction");
    assert!(answer.lines[0].contains("destroyed the snapshot"));
    assert!(
        std::fs::read_dir(folder.path())
            .expect("the folder lists")
            .next()
            .is_none(),
        "the record is gone"
    );
}

#[test]
fn a_blocked_record_is_kept_and_speaks_once() {
    let (common, folder) = a_folder("blocked");
    folder
        .publish(&an_owed_record())
        .expect("the record is written");
    let pool: VisiblePool = VisiblePool::pinned();
    let device: OneDestroy = OneDestroy {
        present: Rc::clone(&pool.present),
        sent: RefCell::new(Vec::new()),
    };
    let first: LookAnswer = the_origin_cleanup_look(&OriginCleanupLook {
        common_dir: common.as_path(),
        reads: &pool,
        device: &device,
        now: NOW,
    });
    assert_eq!(first.blocked, 1);
    assert_eq!(
        first.lines.len(),
        1,
        "an owed record that becomes blocked speaks"
    );
    assert!(first.lines[0].contains("it is still pinned"));
    assert!(
        device.sent.borrow().is_empty(),
        "no request is sent to a pinned snapshot"
    );
    let second: LookAnswer = the_origin_cleanup_look(&OriginCleanupLook {
        common_dir: common.as_path(),
        reads: &pool,
        device: &device,
        now: NOW,
    });
    assert_eq!(second.blocked, 1);
    assert!(
        second.lines.is_empty(),
        "the same reason read again says nothing"
    );
    let kept: OriginCleanupRecord =
        crate::removing_a_worktree_clone_and_settling_what_it_leaves::reading_and_writing_the_record_of_an_owed_snapshot_cleanup::origin_cleanup_reading::read_the_cleanup_record(
            common.as_path(),
            OWN,
        )
        .expect("the record stands");
    assert_eq!(
        kept.block.map(|held| return held.reason),
        Some(BlockReason::Dependency)
    );
}

#[test]
fn a_foreign_entry_is_reported_and_never_read() {
    let (common, folder) = a_folder("foreign");
    std::fs::write(folder.path().join("notes.txt"), b"x").expect("a foreign entry");
    let pool: VisiblePool = VisiblePool::free();
    let device: OneDestroy = OneDestroy {
        present: Rc::clone(&pool.present),
        sent: RefCell::new(Vec::new()),
    };
    let answer: LookAnswer = the_origin_cleanup_look(&OriginCleanupLook {
        common_dir: common.as_path(),
        reads: &pool,
        device: &device,
        now: NOW,
    });
    assert_eq!(answer.refused, 1);
    assert!(answer.lines[0].contains("notes.txt"));
    assert!(answer.lines[0].contains("cannot be used"));
}

#[test]
fn a_record_the_reader_refuses_is_named_and_left() {
    let (common, folder) = a_folder("unreadable");
    std::fs::write(folder.path().join(OWN), b"not a record\n").expect("the bytes are written");
    let pool: VisiblePool = VisiblePool::free();
    let device: OneDestroy = OneDestroy {
        present: Rc::clone(&pool.present),
        sent: RefCell::new(Vec::new()),
    };
    let answer: LookAnswer = the_origin_cleanup_look(&OriginCleanupLook {
        common_dir: common.as_path(),
        reads: &pool,
        device: &device,
        now: NOW,
    });
    assert_eq!(answer.refused, 1);
    assert!(answer.lines[0].contains("cannot be used"));
    assert!(
        std::fs::symlink_metadata(folder.path().join(OWN).as_path()).is_ok(),
        "the record is left as it was"
    );
    assert!(device.sent.borrow().is_empty());
}

/// What:
///  A listed record another command retired before its acquisition is absent and says nothing.
/// Why:
///  Issue 7192's ordinary removal listed a record,
///  another command destroyed the snapshot and retired the record,
///  and this look then reported an unreadable refusal for an absent file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const pending = PendingOrigins.beforeCommand(commonDir);
/// folder.remove(OWN);
/// const answer = pending.attemptRecords(neverAttempted);
/// expect(answer.lines).toEqual([]);
/// expect(answer.refused).toBe(0);
/// ```
#[test]
fn a_listed_record_retired_before_its_read_is_absent_and_silent() {
    let (common, folder) = a_folder("retired-before-read");
    folder
        .publish(&an_owed_record())
        .expect("the record is written");
    let pending: PendingOrigins =
        PendingOrigins::before_command(common.as_path()).expect("the record was listed");
    folder
        .remove(OWN)
        .expect("another command retired the record");
    let answer: LookAnswer =
        pending.attempt_records(&|_: &OriginCleanupRecord| -> super::CleanupOutcome {
            panic!("a retired record must not be attempted")
        });
    assert!(answer.lines.is_empty(), "{answer:?}");
    assert_eq!(answer.finished, 0, "{answer:?}");
    assert_eq!(answer.blocked, 0, "{answer:?}");
    assert_eq!(answer.refused, 0, "{answer:?}");
    std::fs::remove_dir_all(common).expect("remove the fixture");
}

/// What:
///  A listed record whose cleanup folder another command removed is absent and says nothing.
/// Why:
///  The folder can go between the listing and the read,
///  and a missing folder proves no record stands.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const pending = PendingOrigins.beforeCommand(commonDir);
/// removeDirAll(folder);
/// const answer = pending.attemptRecords(neverAttempted);
/// expect(answer.lines).toEqual([]);
/// ```
#[test]
fn a_listed_record_whose_folder_was_retired_is_absent_and_silent() {
    let (common, folder) = a_folder("folder-retired-before-read");
    folder
        .publish(&an_owed_record())
        .expect("the record is written");
    let pending: PendingOrigins =
        PendingOrigins::before_command(common.as_path()).expect("the record was listed");
    std::fs::remove_dir_all(folder.path()).expect("the cleanup folder is retired");
    let answer: LookAnswer =
        pending.attempt_records(&|_: &OriginCleanupRecord| -> super::CleanupOutcome {
            panic!("a record with no folder must not be attempted")
        });
    assert!(answer.lines.is_empty(), "{answer:?}");
    assert_eq!(answer.finished, 0, "{answer:?}");
    assert_eq!(answer.blocked, 0, "{answer:?}");
    assert_eq!(answer.refused, 0, "{answer:?}");
    std::fs::remove_dir_all(common).expect("remove the fixture");
}

/// What:
///  A replacement published under the listed name while its attempt runs is kept.
/// Why:
///  Retiring the record this attempt acquired must not remove another command's newer record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const pending = PendingOrigins.beforeCommand(commonDir);
/// const answer = pending.attemptRecords((record) => {
///   folder.remove(OWN); folder.publish(replacement);
///   return { kind: 'finished', destroyed: undefined };
/// });
/// expect(read(folder / OWN)).toEqual(replacementBytes);
/// ```
#[test]
fn a_replacement_published_while_a_listed_record_attempts_is_kept() {
    let (common, folder) = a_folder("replacement-kept");
    folder
        .publish(&an_owed_record())
        .expect("the record is written");
    let pending: PendingOrigins =
        PendingOrigins::before_command(common.as_path()).expect("the record was listed");
    let replacement: OriginCleanupRecord = an_owed_record().blocked(
        CleanupBlock {
            reason: BlockReason::Dependency,
            errno: 0,
            clones: 1,
            holds: 0,
        },
        NOW,
    );
    let replacement_bytes: Vec<u8> = replacement.encode().expect("the replacement encodes");
    let answer: LookAnswer =
        pending.attempt_records(&|record: &OriginCleanupRecord| -> super::CleanupOutcome {
            assert_eq!(record, &an_owed_record());
            folder
                .remove(OWN)
                .expect("another command retired the listed record");
            folder
                .publish(&replacement)
                .expect("another command published a replacement");
            return super::CleanupOutcome::Finished {
                destroyed: None,
            };
        });
    assert_eq!(answer.finished, 1, "{answer:?}");
    assert_eq!(answer.blocked, 0, "{answer:?}");
    assert_eq!(answer.refused, 0, "{answer:?}");
    assert!(answer.lines.is_empty(), "{answer:?}");
    let kept: Vec<u8> = std::fs::read(folder.path().join(OWN)).expect("the replacement stands");
    assert_eq!(kept, replacement_bytes);
    std::fs::remove_dir_all(common).expect("remove the fixture");
}

/// What:
///  A replacement published under a listed name before its read is kept and not attempted.
/// Why:
///  The listing names an older file,
///  and the new record may be another command's work
///  or this command's own record,
///  which the later check must not retry.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const pending = PendingOrigins.beforeCommand(commonDir);
/// folder.remove(OWN); folder.publish(replacement);
/// const answer = pending.attemptRecords(neverAttempted);
/// expect(answer.lines).toEqual([]);
/// expect(read(folder / OWN)).toEqual(replacementBytes);
/// ```
#[test]
fn a_replacement_between_listing_and_reading_is_preserved_and_not_attempted() {
    let (common, folder) = a_folder("replacement-before-read");
    folder
        .publish(&an_owed_record())
        .expect("the record is written");
    let pending: PendingOrigins =
        PendingOrigins::before_command(common.as_path()).expect("the record was listed");
    let replacement: OriginCleanupRecord = an_owed_record().blocked(
        CleanupBlock {
            reason: BlockReason::Dependency,
            errno: 0,
            clones: 1,
            holds: 0,
        },
        NOW,
    );
    let replacement_bytes: Vec<u8> = replacement.encode().expect("the replacement encodes");
    folder
        .remove(OWN)
        .expect("another command retired the listed record");
    folder
        .publish(&replacement)
        .expect("another command published a replacement");
    let answer: LookAnswer =
        pending.attempt_records(&|_: &OriginCleanupRecord| -> super::CleanupOutcome {
            panic!("a replacement under a listed name must not be attempted")
        });
    assert!(answer.lines.is_empty(), "{answer:?}");
    assert_eq!(answer.finished, 0, "{answer:?}");
    assert_eq!(answer.blocked, 0, "{answer:?}");
    assert_eq!(answer.refused, 0, "{answer:?}");
    let kept: Vec<u8> = std::fs::read(folder.path().join(OWN)).expect("the replacement stands");
    assert_eq!(kept, replacement_bytes);
    std::fs::remove_dir_all(common).expect("remove the fixture");
}

/// What:
///  A replacement published while a listed record attempts to block is kept.
/// Why:
///  Recording a block must not overwrite a newer record another command published under the same name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const pending = PendingOrigins.beforeCommand(commonDir);
/// const answer = pending.attemptRecords((record) => {
///   folder.remove(OWN); folder.publish(replacement);
///   return { kind: 'blocked', record: next, detail: 'pinned' };
/// });
/// expect(read(folder / OWN)).toEqual(replacementBytes);
/// ```
#[test]
fn a_replacement_published_while_a_listed_record_blocks_is_kept() {
    let (common, folder) = a_folder("replacement-during-block");
    folder
        .publish(&an_owed_record())
        .expect("the record is written");
    let pending: PendingOrigins =
        PendingOrigins::before_command(common.as_path()).expect("the record was listed");
    let replacement: OriginCleanupRecord = an_owed_record().blocked(
        CleanupBlock {
            reason: BlockReason::Dependency,
            errno: 0,
            clones: 2,
            holds: 0,
        },
        NOW,
    );
    let replacement_bytes: Vec<u8> = replacement.encode().expect("the replacement encodes");
    let next: OriginCleanupRecord = an_owed_record().blocked(
        CleanupBlock {
            reason: BlockReason::Dependency,
            errno: 0,
            clones: 1,
            holds: 0,
        },
        NOW,
    );
    let answer: LookAnswer =
        pending.attempt_records(&|record: &OriginCleanupRecord| -> super::CleanupOutcome {
            assert_eq!(record, &an_owed_record());
            folder
                .remove(OWN)
                .expect("another command retired the listed record");
            folder
                .publish(&replacement)
                .expect("another command published a replacement");
            return super::CleanupOutcome::Blocked {
                record: Box::new(next.clone()),
                detail: String::from("1 clone(s) pin the snapshot"),
            };
        });
    assert!(answer.lines.is_empty(), "{answer:?}");
    assert_eq!(answer.finished, 0, "{answer:?}");
    assert_eq!(answer.blocked, 0, "{answer:?}");
    assert_eq!(answer.refused, 0, "{answer:?}");
    let kept: Vec<u8> = std::fs::read(folder.path().join(OWN)).expect("the replacement stands");
    assert_eq!(kept, replacement_bytes);
    std::fs::remove_dir_all(common).expect("remove the fixture");
}

/// What:
///  A listed record rewritten in place as malformed,
///  missing a field or naming another snapshot still refuses.
/// Why:
///  Treating one retired name as absent must keep every bad record named,
///  left and never acted on.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const bytes of [malformed, missingKey, mismatched]) {
///   write(folder / OWN, bytes);
///   const answer = pending.attemptRecords(neverAttempted);
///   expect(answer.refused).toBe(1);
/// }
/// ```
#[test]
fn a_listed_record_that_becomes_malformed_missing_or_mismatched_is_still_refused() {
    let other: String = String::from("git-worktree-clone-origin-00112233445566778899aabbccddeeff");
    let missing_key: Vec<u8> = the_bytes()
        .lines()
        .filter(|line| return !line.starts_with("originSnapshotGuid="))
        .map(|line| return format!("{line}\n"))
        .collect::<String>()
        .into_bytes();
    let mut mismatched: OriginCleanupRecord = an_owed_record();
    mismatched.origin_snapshot = other;
    let mismatched_bytes: Vec<u8> = mismatched.encode().expect("the mismatched record encodes");
    let cases: [(&str, Vec<u8>); 3] = [
        ("malformed", b"not a record\n".to_vec()),
        ("missing-key", missing_key),
        ("identity-mismatch", mismatched_bytes),
    ];
    for (case, bytes) in cases {
        let (common, folder) = a_folder(&format!("bad-after-listing-{case}"));
        folder
            .publish(&an_owed_record())
            .expect("the record is written");
        let pending: PendingOrigins =
            PendingOrigins::before_command(common.as_path()).expect("the record was listed");
        let path: PathBuf = folder.path().join(OWN);
        std::fs::write(path.as_path(), bytes.as_slice()).expect("the listed record is rewritten");
        std::fs::set_permissions(path.as_path(), std::fs::Permissions::from_mode(0o600))
            .expect("the rewritten record has the private mode");
        let answer: LookAnswer =
            pending.attempt_records(&|_: &OriginCleanupRecord| -> super::CleanupOutcome {
                panic!("{case}: a refused record must not be attempted")
            });
        assert_eq!(answer.refused, 1, "{case}: {answer:?}");
        assert_eq!(answer.finished, 0, "{case}: {answer:?}");
        assert_eq!(answer.blocked, 0, "{case}: {answer:?}");
        assert_eq!(answer.lines.len(), 1, "{case}: {answer:?}");
        assert!(
            answer.lines[0].contains("cannot be used"),
            "{case}: {}",
            answer.lines[0]
        );
        assert_eq!(
            std::fs::read(path.as_path()).expect("the record is left"),
            bytes,
            "{case}"
        );
        std::fs::remove_dir_all(common).expect("remove the fixture");
    }
}

#[test]
fn a_block_whose_counts_changed_speaks_again() {
    let (common, folder) = a_folder("changed");
    let blocked: OriginCleanupRecord = an_owed_record().blocked(
        CleanupBlock {
            reason: BlockReason::Dependency,
            errno: 0,
            clones: 1,
            holds: 0,
        },
        NOW,
    );
    folder
        .publish(&blocked)
        .expect("the blocked record is written");
    let pool: VisiblePool = VisiblePool::pinned_by_two();
    let device: OneDestroy = OneDestroy {
        present: Rc::clone(&pool.present),
        sent: RefCell::new(Vec::new()),
    };
    let answer: LookAnswer = the_origin_cleanup_look(&OriginCleanupLook {
        common_dir: common.as_path(),
        reads: &pool,
        device: &device,
        now: NOW,
    });
    assert_eq!(answer.blocked, 1);
    assert_eq!(answer.lines.len(), 1, "one clone becoming two speaks");
    assert!(answer.lines[0].contains("2 clone(s)"));
}

/// A device that answers success and records what it was asked for.
struct OneDestroy {
    /// The pool's listed flag,
    /// which a successful destroy clears.
    present: Rc<Cell<bool>>,
    /// Every name the device was asked to destroy.
    sent: RefCell<Vec<String>>,
}

impl SnapshotDestroyDevice for OneDestroy {
    fn destroy_snaps(
        &self,
        _pool: &str,
        names: &[&str],
    ) -> Result<Option<NvList>, DeviceError> {
        self.sent
            .borrow_mut()
            .extend(names.iter().map(|name| return String::from(*name)));
        self.present.set(false);
        return Ok(None);
    }
}

/// An older blocked answer must not recreate a debt another cleanup has already paid.
#[test]
fn a_blocked_answer_keeps_a_concurrently_retired_record_absent() {
    let (common, folder) = a_folder("retired-during-block");
    let record: OriginCleanupRecord = an_owed_record();
    let path = folder.publish(&record).expect("the record is written");
    let pending: PendingOrigins =
        PendingOrigins::before_command(common.as_path()).expect("the record was listed");
    let answer: LookAnswer =
        pending.attempt_records(&|read: &OriginCleanupRecord| -> super::CleanupOutcome {
            assert_eq!(read, &record);
            folder
                .remove(OWN)
                .expect("another command retired the listed record");
            let older: OriginCleanupRecord = an_owed_record().blocked(
                CleanupBlock {
                    reason: BlockReason::Dependency,
                    errno: 0,
                    clones: 1,
                    holds: 0,
                },
                NOW,
            );
            return super::CleanupOutcome::Blocked {
                record: Box::new(older),
                detail: String::from("1 clone(s) pin the snapshot"),
            };
        });
    assert!(
        !path.try_exists().expect("the entry can be checked"),
        "{answer:?}"
    );
    assert!(answer.lines.is_empty(), "{answer:?}");
    assert_eq!(answer.blocked, 0, "{answer:?}");
    assert_eq!(answer.refused, 0, "{answer:?}");
    std::fs::remove_dir_all(common).expect("remove the fixture");
}

/// A failed metadata read for one name must not hide the other pending snapshots.
#[test]
fn a_single_unreadable_identity_leaves_the_other_origin_actionable() {
    use crate::removing_a_worktree_clone_and_settling_what_it_leaves::reading_and_writing_the_record_of_an_owed_snapshot_cleanup::origin_cleanup_reading::list_with_metadata;
    let (common, folder) = a_folder("one-unreadable-identity");
    let usable = folder
        .publish(&an_owed_record())
        .expect("the record is written");
    let mut other = String::from(OWN);
    let last = other.pop().expect("a snapshot ends in a hex digit");
    other.push(if last == '0' { '1' } else { '0' });
    let blocked = folder.path().join(&other);
    std::fs::write(&blocked, b"unreadable").expect("the second name exists");
    let listing = list_with_metadata(&common, |entry| {
        if entry.path() == blocked {
            return Err(std::io::Error::other("fixture metadata read failed"));
        }
        return entry.metadata();
    })
    .expect("one metadata error must leave the other names visible")
    .expect("the folder exists");
    let pending = PendingOrigins {
        common_dir: common.clone(),
        listing: Ok(listing),
    };
    let answer = pending.attempt_records(&|read: &OriginCleanupRecord| {
        assert_eq!(read, &an_owed_record());
        return super::CleanupOutcome::Finished {
            destroyed: None,
        };
    });
    assert_eq!(answer.finished, 1, "{answer:?}");
    assert_eq!(answer.refused, 1, "{answer:?}");
    assert!(
        answer
            .lines
            .iter()
            .any(|line| return line.contains(&other)
                && line.contains("fixture metadata read failed"))
    );
    assert!(!usable.try_exists().expect("the good record was retired"));
    assert_eq!(
        std::fs::read(&blocked).expect("the blocked record was kept"),
        b"unreadable"
    );
    std::fs::remove_dir_all(common).expect("remove the fixture");
}

/// A second cleanup must leave the same record alone during another writer's final update.
#[test]
fn a_second_writer_cannot_replace_the_answer_being_retired() {
    let (common, folder) = a_folder("update-in-progress");
    let path = folder
        .publish(&an_owed_record())
        .expect("the record is written");
    let holder = std::fs::File::open(&path).expect("an update read the original");
    holder
        .try_lock()
        .expect("the first writer owns this record");
    let pending = PendingOrigins::before_command(&common).expect("the entry was listed");
    let answer = pending.attempt_records(&|_: &OriginCleanupRecord| {
        return super::CleanupOutcome::Finished {
            destroyed: None,
        };
    });
    assert!(
        path.try_exists().expect("the entry can be checked"),
        "{answer:?}"
    );
    assert!(answer.lines.is_empty(), "{answer:?}");
    assert_eq!(answer.finished, 0, "{answer:?}");
    drop(holder);
    let retry = PendingOrigins::before_command(&common).expect("the next command sees the record");
    let result = retry.attempt_records(&|_: &OriginCleanupRecord| {
        return super::CleanupOutcome::Finished {
            destroyed: None,
        };
    });
    assert_eq!(result.finished, 1, "{result:?}");
    assert!(
        !path
            .try_exists()
            .expect("the next writer retired the record")
    );
    std::fs::remove_dir_all(common).expect("remove the fixture");
}

/// A blocked cleanup can publish an updated reason after doctor lists the original record.
/// Doctor must show the new debt without attempting it or moving the file.
#[test]
fn doctor_reads_the_standing_replacement_and_skips_a_retired_name() {
    let (common, folder) = a_folder("replaced-while-reporting");
    let path = folder.publish(&an_owed_record()).expect("initial record");
    let listed = PendingOrigins::before_command(&common).expect("the debt is visible");
    let replacement = an_owed_record().blocked(
        CleanupBlock {
            reason: BlockReason::Dependency,
            errno: 0,
            clones: 1,
            holds: 0,
        },
        NOW,
    );
    folder.publish(&replacement).expect("a new reason");
    let unavailable = std::cell::OnceCell::from(Err(String::from("fixture pool unavailable")));
    let report = super::report_listed_origins(&listed, &unavailable);
    assert!(report.contains("fixture pool unavailable"), "{report}");
    let reason = BlockReason::Dependency.word();
    assert!(
        report.contains(&format!("Last attempt {NOW} recorded {reason}")),
        "{report}"
    );
    assert!(report.contains(OWN), "{report}");
    assert_eq!(
        std::fs::read(&path).expect("doctor left the file in place"),
        replacement.encode().expect("the expected bytes")
    );
    folder
        .remove(OWN)
        .expect("a concurrent writer retired this name");
    let unopened = std::cell::OnceCell::new();
    let empty = super::report_listed_origins(&listed, &unopened);
    assert!(
        unopened.get().is_none(),
        "a retired record needs no pool query"
    );
    assert!(empty.is_empty(), "{empty}");
    std::fs::remove_dir_all(common).expect("remove the fixture");
}

/// A pool reader that runs one action at its first origin dataset identity read.
struct APoolThatRunsAnActionDuringTheLook<'a> {
    /// The pool whose answers the attempt reads.
    inner: &'a VisiblePool,
    /// What the control does during the attempt.
    action: &'a dyn Fn(),
    /// Whether the action ran.
    fired: Cell<bool>,
}

impl RemovalPoolReads for APoolThatRunsAnActionDuringTheLook<'_> {
    fn pool_guid(
        &self,
        pool: &str,
    ) -> Result<DatasetGuid, String> {
        return self.inner.pool_guid(pool);
    }

    fn identity(
        &self,
        name: &str,
    ) -> Result<DatasetIdentity, String> {
        if !self.fired.get() && name == ORIGIN_DATASET {
            self.fired.set(true);
            (self.action)();
        }
        return self.inner.identity(name);
    }

    fn snapshots_of(
        &self,
        dataset: &str,
        dataset_guid: DatasetGuid,
    ) -> Result<Vec<LiveObject>, String> {
        return self.inner.snapshots_of(dataset, dataset_guid);
    }

    fn bookmarks_of(
        &self,
        dataset: &str,
        dataset_guid: DatasetGuid,
    ) -> Result<Vec<LiveObject>, String> {
        return self.inner.bookmarks_of(dataset, dataset_guid);
    }
}

/// A device that records the destroy and changes the record's mode during it.
struct OneDestroyThatChangesTheRecord {
    /// The record whose mode changes during the destroy.
    path: PathBuf,
    /// The pool's listed flag,
    /// which a successful destroy clears.
    present: Rc<Cell<bool>>,
    /// Every name the device was asked to destroy.
    sent: RefCell<Vec<String>>,
}

impl SnapshotDestroyDevice for OneDestroyThatChangesTheRecord {
    fn destroy_snaps(
        &self,
        _pool: &str,
        names: &[&str],
    ) -> Result<Option<NvList>, DeviceError> {
        self.sent
            .borrow_mut()
            .extend(names.iter().map(|name| return String::from(*name)));
        std::fs::set_permissions(
            self.path.as_path(),
            std::fs::Permissions::from_mode(A_RECORD_MODE_THE_READER_REFUSES),
        )
        .expect("the record's mode changes during the destroy");
        self.present.set(false);
        return Ok(None);
    }
}

/// A destroyed origin whose record removal fails keeps the destruction line and the failure.
#[test]
fn a_destroyed_origin_whose_record_removal_fails_keeps_the_destruction_line() {
    let (common, folder) = a_folder("destroyed-record-removal-fails");
    let record: OriginCleanupRecord = an_owed_record();
    let path: PathBuf = folder.publish(&record).expect("the record is written");
    let record_bytes: Vec<u8> = std::fs::read(path.as_path()).expect("the record reads");
    let original = std::fs::metadata(&path)
        .expect("published record")
        .permissions();
    let pool: VisiblePool = VisiblePool::free();
    let device: OneDestroyThatChangesTheRecord = OneDestroyThatChangesTheRecord {
        path: path.clone(),
        present: Rc::clone(&pool.present),
        sent: RefCell::new(Vec::new()),
    };
    let answer: LookAnswer = the_origin_cleanup_look(&OriginCleanupLook {
        common_dir: common.as_path(),
        reads: &pool,
        device: &device,
        now: NOW,
    });
    let full_name: String = record.full_snapshot_name();
    let text: String = answer.lines.join("\n");
    assert!(
        answer
            .lines
            .iter()
            .any(|line| return line == &line_of_a_destruction(full_name.as_str())),
        "the destruction line is kept: {answer:?}"
    );
    assert!(text.contains("could not be removed"), "{text}");
    assert!(text.contains(path.display().to_string().as_str()), "{text}");
    let refusal: String = format!(
        "not-this-accounts on `file`: mode {:04o}",
        A_RECORD_MODE_THE_READER_REFUSES
    );
    assert!(text.contains(refusal.as_str()), "{text}");
    let lower: String = text.to_ascii_lowercase();
    assert!(!lower.contains("nothing was destroyed"), "{text}");
    assert!(
        !text.contains("snapshot stays until a person acts"),
        "{text}"
    );
    assert!(!device.present.get(), "the origin snapshot was destroyed");
    assert_eq!(
        std::fs::read(path.as_path()).expect("the record remains"),
        record_bytes
    );
    let retry = || {
        return the_origin_cleanup_look(&OriginCleanupLook {
            common_dir: common.as_path(),
            reads: &pool,
            device: &device,
            now: NOW,
        });
    };
    let still_refused = retry();
    assert_eq!(still_refused.refused, 1, "{still_refused:?}");
    assert_eq!(std::fs::read(&path).expect("still blocked"), record_bytes);
    std::fs::set_permissions(&path, original).expect("restore private access");
    let repaired = retry();
    assert_eq!(repaired.finished, 1, "{repaired:?}");
    assert_eq!(repaired.refused, 0, "{repaired:?}");
    assert!(!path.try_exists().expect("check the retired record"));
    assert_eq!(
        device.sent.borrow().len(),
        1,
        "only the first look destroys a snapshot"
    );
    assert!(text.contains("Correct the reported problem"), "{text}");
}

/// An absent origin whose record removal fails is reported without a destruction line.
#[test]
fn an_absent_origin_whose_record_removal_fails_reports_absence_without_a_destruction_line() {
    let (common, folder) = a_folder("absent-record-removal-fails");
    let record: OriginCleanupRecord = an_owed_record();
    let path: PathBuf = folder.publish(&record).expect("the record is written");
    let record_bytes: Vec<u8> = std::fs::read(path.as_path()).expect("the record reads");
    let pool: VisiblePool = VisiblePool {
        present: Rc::new(Cell::new(false)),
        ..VisiblePool::free()
    };
    let change: PathBuf = path.clone();
    let action = || {
        std::fs::set_permissions(
            change.as_path(),
            std::fs::Permissions::from_mode(A_RECORD_MODE_THE_READER_REFUSES),
        )
        .expect("the record's mode changes during the attempt");
    };
    let reads: APoolThatRunsAnActionDuringTheLook = APoolThatRunsAnActionDuringTheLook {
        inner: &pool,
        action: &action,
        fired: Cell::new(false),
    };
    let device: OneDestroy = OneDestroy {
        present: Rc::clone(&pool.present),
        sent: RefCell::new(Vec::new()),
    };
    let answer: LookAnswer = the_origin_cleanup_look(&OriginCleanupLook {
        common_dir: common.as_path(),
        reads: &reads,
        device: &device,
        now: NOW,
    });
    let full_name: String = record.full_snapshot_name();
    let text: String = answer.lines.join("\n");
    assert!(
        answer
            .lines
            .iter()
            .all(|line| return line != &line_of_a_destruction(full_name.as_str())),
        "an absent snapshot gets no destruction line: {answer:?}"
    );
    assert!(text.contains("already absent"), "{text}");
    assert!(text.contains("could not be removed"), "{text}");
    assert!(text.contains(path.display().to_string().as_str()), "{text}");
    let refusal: String = format!(
        "not-this-accounts on `file`: mode {:04o}",
        A_RECORD_MODE_THE_READER_REFUSES
    );
    assert!(text.contains(refusal.as_str()), "{text}");
    assert!(text.contains("Correct the reported problem"), "{text}");
    assert!(
        !text.to_ascii_lowercase().contains("nothing was destroyed"),
        "{text}"
    );
    assert!(
        device.sent.borrow().is_empty(),
        "no destroy request was sent"
    );
    assert!(!device.present.get(), "the origin snapshot remains absent");
    assert_eq!(
        std::fs::read(path.as_path()).expect("the record remains"),
        record_bytes
    );
}

/// A blocked origin whose record write fails keeps the blocked outcome and the write failure.
#[test]
fn a_blocked_origin_whose_record_write_fails_keeps_the_blocked_outcome() {
    let (common, folder) = a_folder("blocked-record-write-fails");
    let record: OriginCleanupRecord = an_owed_record();
    let path: PathBuf = folder.publish(&record).expect("the record is written");
    let record_bytes: Vec<u8> = std::fs::read(path.as_path()).expect("the record reads");
    let folder_path: PathBuf = folder.path().to_path_buf();
    let change: PathBuf = folder_path.clone();
    let action = || {
        std::fs::set_permissions(change.as_path(), std::fs::Permissions::from_mode(0o500))
            .expect("the cleanup folder refuses new files during the attempt");
    };
    let pool: VisiblePool = VisiblePool::pinned();
    let reads: APoolThatRunsAnActionDuringTheLook = APoolThatRunsAnActionDuringTheLook {
        inner: &pool,
        action: &action,
        fired: Cell::new(false),
    };
    let device: OneDestroy = OneDestroy {
        present: Rc::clone(&pool.present),
        sent: RefCell::new(Vec::new()),
    };
    let answer: LookAnswer = the_origin_cleanup_look(&OriginCleanupLook {
        common_dir: common.as_path(),
        reads: &reads,
        device: &device,
        now: NOW,
    });
    std::fs::set_permissions(
        folder_path.as_path(),
        std::fs::Permissions::from_mode(THE_PRIVATE_FOLDER_MODE),
    )
    .expect("the cleanup folder's private mode is restored");
    let text: String = answer.lines.join("\n");
    assert!(text.contains("still pinned"), "{text}");
    assert!(
        text.contains("1 clone(s) and 0 hold(s) pin the snapshot"),
        "{text}"
    );
    assert!(text.contains("could not be written"), "{text}");
    assert!(text.contains(path.display().to_string().as_str()), "{text}");
    assert!(text.contains("unreadable on `file`"), "{text}");
    assert!(text.contains("Correct the reported problem"), "{text}");
    assert!(
        !text.to_ascii_lowercase().contains("nothing was destroyed"),
        "{text}"
    );
    assert!(
        device.sent.borrow().is_empty(),
        "the snapshot stayed blocked"
    );
    assert!(device.present.get(), "the origin snapshot remains");
    assert_eq!(
        std::fs::read(path.as_path()).expect("the record remains"),
        record_bytes
    );
}
