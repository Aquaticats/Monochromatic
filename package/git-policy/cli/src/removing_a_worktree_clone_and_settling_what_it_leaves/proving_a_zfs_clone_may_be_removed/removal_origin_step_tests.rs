//! What:
//!  The controls of the origin step:
//!  its own tests live with the cleanup folder's attempt,
//!  and this sidecar holds the rules the step adds.
//! Why:
//!  The record's moment before the first destroy and the attempt's seven steps are the cleanup folder's own,
//!  so this file names only what the removal adds to them.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! expect(theRecordStands()).toBe(true);
//! ```

use super::{
    a_refused_record,
    a_refused_record_after_the_destroy,
};
use crate::waits_logs_names_and_checksums_used_everywhere::text_time_and_records_written_like_javascript::utc_time_stamps_like_javascript::now_iso;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::dataset_guid::DatasetGuid;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_completion_fixtures::{
    ClearingDevice,
    EpochProbe,
    LivePool,
    NOW,
    ORIGIN_OWN_NAME,
    ScriptedHead,
    ScriptedHolders,
    ScriptedSettle,
    TheCompletion,
    a_clear_scan,
    a_fixture,
    complete,
    complete_with_the_moment,
    the_budget,
    the_checks_pool,
    the_origin_full_name,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_fixtures::{
    CLONE_GUID,
    ORIGIN_DATASET,
    RemovalFixture,
    guid,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_inventory::LiveObject;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_reads::RemovalPoolReads;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_report::OriginCleanupDone;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_stop::RemovalStop;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::reading_and_writing_the_record_of_an_owed_snapshot_cleanup::origin_cleanup_fixtures::an_owed_record;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::reading_and_writing_the_record_of_an_owed_snapshot_cleanup::origin_cleanup_lines::line_of_a_destruction;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::reading_and_writing_the_record_of_an_owed_snapshot_cleanup::origin_cleanup_publication::CleanupFolder;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::reading_and_writing_the_record_of_an_owed_snapshot_cleanup::origin_cleanup_record::{
    CleanupBlock,
    OriginCleanupRecord,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::reading_and_writing_the_record_of_an_owed_snapshot_cleanup::origin_cleanup_words::BlockReason;
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::fixtures::Pool;
use monochromatic_zfs_request_to_openzfs_kernel_device::DatasetIdentity;
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::saving_private_files::AFTER_THE_STAGING_FILE_IS_WRITTEN;
use std::cell::Cell;
use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;
use std::rc::Rc;

/// A record mode the cleanup reader refuses because another account may write it.
const A_RECORD_MODE_THE_READER_REFUSES: u32 = 0o664;
/// The private mode the cleanup folder has.
const THE_PRIVATE_FOLDER_MODE: u32 = 0o700;

/// What:
///  A removal whose record its own reader refuses stops with a sentence that names
///  the record's path and the field the reader refused.
/// Why:
///  The stop promised a path and carried the refused field's name where a path belongs,
///  so a person read "the origin cleanup record at startedAt could not be written",
///  which names neither the file a person has to look at nor the field inside it.
///  The moment is the producer's own millisecond spelling,
///  the form the command path read before the fix beside this control,
///  and the record's reader refuses it here.
#[test]
fn the_stop_names_the_records_path_and_the_field_its_reader_refused() {
    let fixture: RemovalFixture = a_fixture("the-stops-sentence");
    let pool: LivePool = LivePool::healthy(ORIGIN_OWN_NAME);
    let check: Pool = the_checks_pool();
    let hidden: Rc<Cell<bool>> = Rc::new(Cell::new(false));
    let probe: EpochProbe = EpochProbe {
        pool: check,
        hidden: Rc::clone(&hidden),
    };
    let device: ClearingDevice = ClearingDevice::over(&pool);
    let head: ScriptedHead = ScriptedHead::succeeding(
        fixture.plan_folder(),
        fixture.recorded().clone_guid,
        Rc::clone(&hidden),
    );
    let holders: ScriptedHolders = ScriptedHolders::always(a_clear_scan());
    let settle: ScriptedSettle = ScriptedSettle::succeeding();
    let refused: String = now_iso();
    let stop: RemovalStop = complete_with_the_moment(
        &TheCompletion {
            fixture: &fixture,
            pool: &pool,
            check: &probe,
            probe: &probe,
            device: &device,
            head: &head,
            holders: &holders,
            settle: &settle,
            cancelling: None,
            budget: the_budget(),
        },
        refused.as_str(),
    )
    .expect_err("a moment the record's reader refuses stops the removal");
    let (path, said): (PathBuf, String) = match &stop {
        RemovalStop::TheOriginCleanupCouldNotBeRecorded {
            path,
            said,
        } => (path.clone(), said.clone()),
        other => panic!("the record's write is what refused, not {other:?}"),
    };
    assert_eq!(
        path.file_name().and_then(|name| return name.to_str()),
        Some(ORIGIN_OWN_NAME),
        "the stop names the record's own file: {}",
        path.display()
    );
    assert!(
        said.contains("`startedAt`"),
        "the stop's words name the field the reader refused: {said}"
    );
    let sentence: String = stop.message();
    let shown: String = path.display().to_string();
    assert!(
        sentence.contains(shown.as_str()),
        "the sentence a person reads names the record's path: {sentence}"
    );
    assert!(
        sentence.contains("startedAt"),
        "the sentence a person reads names the field: {sentence}"
    );
    assert!(
        !sentence.contains("record at startedAt"),
        "the sentence never promises a path and prints a field's name there: {sentence}"
    );
}

/// What:
///  A record write that refuses says what this run destroyed before it,
///  and the two constructors of that stop say different things:
///  the one before the first destroy promises nothing was destroyed,
///  and the one the removal's own attempt uses says the clone was already gone.
/// Why:
///  The same stop was built by order step 11,
///  which stands before the first destroy,
///  and by the attempt that runs straight after the head goes,
///  so a person whose record write failed there read that this removal refused
///  before its first destroy and destroyed nothing while the clone,
///  its snapshots and possibly the origin snapshot were gone
///  (the alpha.55 read's L1).
///  No host control can reach the attempt's own refusals without a seam:
///  the record's reader refuses a folder whose mode is wrong before the attempt writes anything,
///  so the sentence is held here and the attempt's three sites are held by the control below.
#[test]
fn a_refused_attempt_after_the_head_went_says_the_clone_was_destroyed() {
    let before: String = a_refused_record(
        PathBuf::from("/records/one"),
        String::from("the folder refused the write"),
    )
    .message();
    assert!(
        before.contains("Nothing was destroyed"),
        "the write before the first destroy still promises it destroyed nothing: {before}"
    );
    let after: String = a_refused_record_after_the_destroy(
        PathBuf::from("/records/one"),
        String::from("the folder refused the write"),
        Vec::new(),
    )
    .message();
    assert!(
        !after.contains("Nothing was destroyed"),
        "the attempt's own sentence never claims nothing was destroyed: {after}"
    );
    assert!(
        after.contains("already destroyed"),
        "it says the clone was destroyed before that write: {after}"
    );
    assert!(
        after.contains("could not be written"),
        "and says which write it was: {after}"
    );
    assert!(
        after.contains("/records/one"),
        "and names the record's file: {after}"
    );
}

/// What:
///  Every refusal the removal's own origin attempt builds is the stop that says the clone was already destroyed,
///  and the writes before the first destroy keep the other one.
/// Why:
///  The difference between the two stops is one word where each is built,
///  so a site that went back to the first constructor would leave a person
///  reading "nothing was destroyed" after the clone went,
///  and no seam a host control has reaches a write the attempt makes
///  (the record's reader refuses a folder whose mode is wrong first).
///  The reading is a pin over this file's own text,
///  which is what a review that reads source rather than prose needs.
#[test]
fn every_refusal_the_attempt_builds_is_the_stop_that_says_the_clone_went() {
    let source: &str = include_str!("removal_origin_step.rs");
    let attempt: &str = source
        .split_once("pub(crate) fn attempt_the_origin_cleanup")
        .expect("the attempt's own function stands in this file")
        .1;
    assert_eq!(
        attempt
            .matches("a_refused_record_after_the_destroy(")
            .count(),
        3,
        "every refusal the attempt builds is the after-the-destroy stop: {attempt}"
    );
    assert!(
        !attempt.contains("a_refused_record("),
        "and none of them is the stop the write before the first destroy builds"
    );
}

/// What:
///  A removal's origin cleanup that finishes keeps a record another writer published during its attempt.
/// Why:
///  The removal read one record file,
///  and a writer that does not take its per-inode lock can replace that file before the removal's unlink.
///  The replacement is not the file this removal acquired,
///  so the removal must not delete it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const pending = complete(withWriter({ action: replaceRecord, healthyOrigin: true }));
/// expect(pending.origin.kind).toBe('finished');
/// expect(read(record)).toEqual(replacementBytes);
/// ```
#[test]
fn a_removal_does_not_remove_a_replacement_published_during_a_finished_origin_attempt() {
    let fixture: RemovalFixture = a_fixture("origin-removal-replacement-finished");
    let folder: CleanupFolder =
        CleanupFolder::open_or_create(fixture.common()).expect("the cleanup folder opens");
    let path: PathBuf = folder
        .publish(&an_owed_record())
        .expect("the origin cleanup record stands");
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
    let pool: LivePool = LivePool::healthy(ORIGIN_OWN_NAME);
    let hidden: Rc<Cell<bool>> = Rc::new(Cell::new(false));
    let check: Pool = the_checks_pool();
    let probe: EpochProbe = EpochProbe {
        pool: check,
        hidden: Rc::clone(&hidden),
    };
    let device: ClearingDevice = ClearingDevice::over(&pool);
    let head: ScriptedHead = ScriptedHead::succeeding(
        fixture.plan_folder(),
        fixture.recorded().clone_guid,
        Rc::clone(&hidden),
    );
    let holders: ScriptedHolders = ScriptedHolders::always(a_clear_scan());
    let settle: ScriptedSettle = ScriptedSettle::succeeding();
    let writer = || {
        folder
            .remove(ORIGIN_OWN_NAME)
            .expect("the concurrent writer retires the old record");
        folder
            .publish(&replacement)
            .expect("the concurrent writer publishes its replacement");
    };
    let reads = AWriterDuringTheOriginAttempt {
        inner: &pool,
        hidden: Rc::clone(&hidden),
        action: &writer,
        pinned: false,
        fired: Cell::new(false),
    };
    let done = complete(&TheCompletion {
        fixture: &fixture,
        pool: &reads,
        check: &probe,
        probe: &probe,
        device: &device,
        head: &head,
        holders: &holders,
        settle: &settle,
        cancelling: None,
        budget: the_budget(),
    })
    .expect("the removal finishes");
    assert!(
        matches!(done.origin, OriginCleanupDone::Finished { .. }),
        "the current slot's origin cleanup still reports its own finished choice: {:?}",
        done.origin
    );
    assert!(
        reads.fired.get(),
        "the concurrent writer ran during the origin attempt"
    );
    assert_eq!(
        std::fs::read(path.as_path()).expect("the replacement stands"),
        replacement_bytes,
        "the removal left the replacement it did not acquire"
    );
}

/// What:
///  A removal's blocked origin cleanup leaves a retired or replaced record alone.
/// Why:
///  An attempt that read an older file must neither recreate a record another cleanup retired
///  nor overwrite a newer record published under the same name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const kind of ['retired', 'replaced']) {
///   const done = complete(withWriter({ action: retireOrReplace, pinnedOrigin: true }));
///   expect(done.origin.kind).toBe('blocked');
///   expect(recordIsAbsentOrReplacement(kind)).toBe(true);
/// }
/// ```
#[test]
fn a_removal_keeps_a_retired_or_replaced_record_after_a_blocked_origin_attempt() {
    for (case, replacement) in [
        ("retired", None),
        (
            "replaced",
            Some(an_owed_record().blocked(
                CleanupBlock {
                    reason: BlockReason::Deferred,
                    errno: 0,
                    clones: 2,
                    holds: 1,
                },
                NOW,
            )),
        ),
    ] {
        let fixture: RemovalFixture = a_fixture(format!("origin-removal-blocked-{case}").as_str());
        let folder: CleanupFolder =
            CleanupFolder::open_or_create(fixture.common()).expect("the cleanup folder opens");
        let path: PathBuf = folder
            .publish(&an_owed_record())
            .expect("the origin cleanup record stands");
        let replacement_bytes: Option<Vec<u8>> = replacement
            .as_ref()
            .map(|held| return held.encode().expect("the replacement encodes"));
        let pool: LivePool = LivePool::healthy(ORIGIN_OWN_NAME);
        let hidden: Rc<Cell<bool>> = Rc::new(Cell::new(false));
        let check: Pool = the_checks_pool();
        let probe: EpochProbe = EpochProbe {
            pool: check,
            hidden: Rc::clone(&hidden),
        };
        let device: ClearingDevice = ClearingDevice::over(&pool);
        let head: ScriptedHead = ScriptedHead::succeeding(
            fixture.plan_folder(),
            fixture.recorded().clone_guid,
            Rc::clone(&hidden),
        );
        let holders: ScriptedHolders = ScriptedHolders::always(a_clear_scan());
        let settle: ScriptedSettle = ScriptedSettle::succeeding();
        let writer = || {
            folder
                .remove(ORIGIN_OWN_NAME)
                .expect("the concurrent writer retires the old record");
            if let Some(next) = replacement.as_ref() {
                folder
                    .publish(next)
                    .expect("the concurrent writer publishes its replacement");
            }
        };
        let reads = AWriterDuringTheOriginAttempt {
            inner: &pool,
            hidden: Rc::clone(&hidden),
            action: &writer,
            pinned: true,
            fired: Cell::new(false),
        };
        let done = complete(&TheCompletion {
            fixture: &fixture,
            pool: &reads,
            check: &probe,
            probe: &probe,
            device: &device,
            head: &head,
            holders: &holders,
            settle: &settle,
            cancelling: None,
            budget: the_budget(),
        })
        .expect("the removal finishes");
        assert!(
            matches!(done.origin, OriginCleanupDone::Blocked { .. }),
            "{case}: the current slot's origin cleanup still reports its own blocked choice: {:?}",
            done.origin
        );
        assert!(
            reads.fired.get(),
            "{case}: the concurrent writer ran during the origin attempt"
        );
        match replacement_bytes {
            Some(bytes) => assert_eq!(
                std::fs::read(path.as_path()).expect("{case}: the replacement stands"),
                bytes,
                "{case}: the removal left the replacement it did not acquire"
            ),
            None => assert!(
                std::fs::symlink_metadata(path.as_path()).is_err(),
                "{case}: the removal left the retired record absent"
            ),
        }
    }
}

/// What:
///  A pending lookup that holds the record's per-inode claim keeps the removal from attempting it.
/// Why:
///  An ordinary worktree command's look claims the record file before its own attempt,
///  and the removal must not wait on that claim,
///  remove the claimed record,
///  or destroy its snapshot from a record it does not own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const holder = open(record); holder.tryLock();
/// const done = complete(withHealthyPool);
/// expect(done.origin.kind).toBe('no-record');
/// expect(read(record)).toEqual(recordBytes);
/// expect(device.sent).toHaveLength(1);
/// ```
#[test]
fn a_pending_lookup_holding_the_record_keeps_the_removal_from_attempting_it() {
    let fixture: RemovalFixture = a_fixture("origin-removal-locked-by-lookup");
    let folder: CleanupFolder =
        CleanupFolder::open_or_create(fixture.common()).expect("the cleanup folder opens");
    let path: PathBuf = folder
        .publish(&an_owed_record())
        .expect("the origin cleanup record stands");
    let record_bytes: Vec<u8> = std::fs::read(path.as_path()).expect("the record reads");
    let holder: std::fs::File =
        std::fs::File::open(path.as_path()).expect("the lookup opens the record");
    holder
        .try_lock()
        .expect("the pending lookup holds this record's inode");
    let pool: LivePool = LivePool::healthy(ORIGIN_OWN_NAME);
    let hidden: Rc<Cell<bool>> = Rc::new(Cell::new(false));
    let check: Pool = the_checks_pool();
    let probe: EpochProbe = EpochProbe {
        pool: check,
        hidden: Rc::clone(&hidden),
    };
    let device: ClearingDevice = ClearingDevice::over(&pool);
    let head: ScriptedHead = ScriptedHead::succeeding(
        fixture.plan_folder(),
        fixture.recorded().clone_guid,
        Rc::clone(&hidden),
    );
    let holders: ScriptedHolders = ScriptedHolders::always(a_clear_scan());
    let settle: ScriptedSettle = ScriptedSettle::succeeding();
    let done = complete(&TheCompletion {
        fixture: &fixture,
        pool: &pool,
        check: &probe,
        probe: &probe,
        device: &device,
        head: &head,
        holders: &holders,
        settle: &settle,
        cancelling: None,
        budget: the_budget(),
    })
    .expect("the removal finishes");
    assert!(
        matches!(done.origin, OriginCleanupDone::NoRecord { .. }),
        "the removal leaves the claimed record to its own writer: {:?}",
        done.origin
    );
    assert_eq!(
        std::fs::read(path.as_path()).expect("the claimed record stands"),
        record_bytes,
        "the removal did not remove the record another lookup holds"
    );
    assert_eq!(
        device.sent.borrow().len(),
        1,
        "only the clone's own snapshots were requested, not the claimed origin snapshot"
    );
    drop(holder);
}

/// What:
///  One pool reader that lets another record writer act during the removal's origin attempt.
/// Why:
///  The attempt's first read after the head goes is its origin dataset identity read,
///  so a control can place a concurrent writer exactly between the removal's record read and its update.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class WriterDuringAttempt { identity(name) { if (hidden && name === originDataset && !fired) action(); return inner.identity(name); } }
/// ```
struct AWriterDuringTheOriginAttempt<'a> {
    /// The pool whose answers the removal reads.
    inner: &'a LivePool,
    /// Whether the head destroy has finished.
    hidden: Rc<Cell<bool>>,
    /// What another record writer does during the origin attempt.
    action: &'a dyn Fn(),
    /// Whether the origin snapshot reports one clone and blocks the cleanup.
    pinned: bool,
    /// Whether the action ran.
    fired: Cell<bool>,
}

impl RemovalPoolReads for AWriterDuringTheOriginAttempt<'_> {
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
        if self.hidden.get() && !self.fired.get() && name == ORIGIN_DATASET {
            self.fired.set(true);
            (self.action)();
        }
        let mut answer: DatasetIdentity = self.inner.identity(name)?;
        if self.pinned && self.hidden.get() && name == the_origin_full_name().as_str() {
            answer.stats.dds_num_clones = 1;
        }
        return Ok(answer);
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

/// A removal can lose the first publication while its private file is staged.
/// Keep the winning writer's exact bytes and refuse before the first destroy
/// when its clone differs from the one in the removal plan.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(await completeWhileAnotherClonePublishes()).toRefuseBeforeDestroy();
/// ```
#[test]
fn the_first_origin_write_keeps_a_different_clone_published_during_staging() {
    let fixture: RemovalFixture = a_fixture("origin-write-lost-first-publication");
    let folder = CleanupFolder::open_or_create(fixture.common()).expect("the cleanup folder opens");
    let path = folder.path().join(ORIGIN_OWN_NAME);
    let mut replacement = an_owed_record();
    replacement.clone_guid = Some(guid(CLONE_GUID + 1));
    let expected = replacement
        .encode()
        .expect("the other clone's record encodes");
    let published = Rc::new(Cell::new(false));
    let fired = Rc::clone(&published);
    AFTER_THE_STAGING_FILE_IS_WRITTEN.with(|hook| {
        *hook.borrow_mut() = Some(Box::new(move || {
            // Ignore staging in the plan folder and the other writer's own publication.
            if fired.get() || std::fs::read_dir(folder.path())?.next().is_none() {
                return Ok(());
            }
            fired.set(true);
            folder
                .publish(&replacement)
                .expect("the other writer wins the name");
            return Ok(());
        }));
    });
    let pool = LivePool::healthy(ORIGIN_OWN_NAME);
    let hidden = Rc::new(Cell::new(false));
    let probe = EpochProbe {
        pool: the_checks_pool(),
        hidden: Rc::clone(&hidden),
    };
    let head = ScriptedHead::succeeding(
        fixture.plan_folder(),
        fixture.recorded().clone_guid,
        Rc::clone(&hidden),
    );
    let result = complete(&TheCompletion {
        fixture: &fixture,
        pool: &pool,
        check: &probe,
        probe: &probe,
        device: &ClearingDevice::over(&pool),
        head: &head,
        holders: &ScriptedHolders::always(a_clear_scan()),
        settle: &ScriptedSettle::succeeding(),
        cancelling: None,
        budget: the_budget(),
    });
    AFTER_THE_STAGING_FILE_IS_WRITTEN.with(|hook| *hook.borrow_mut() = None);
    assert!(published.get(), "the writer published after staging");
    assert!(
        matches!(
            result,
            Err(RemovalStop::TheOriginCleanupCouldNotBeRecorded { .. })
        ),
        "a different clone must stop the removal before the head is destroyed: {result:?}"
    );
    assert!(!hidden.get(), "the clone head still stands");
    assert_eq!(
        std::fs::read(path).expect("the winning record stands"),
        expected
    );
}

/// A direct removal whose destroyed origin loses its record keeps the destruction line.
#[test]
fn a_destroyed_origin_whose_record_removal_fails_keeps_the_destruction_line() {
    let fixture: RemovalFixture = a_fixture("origin-removal-destroyed-record-fails");
    let folder: CleanupFolder =
        CleanupFolder::open_or_create(fixture.common()).expect("the cleanup folder opens");
    let path: PathBuf = folder
        .publish(&an_owed_record())
        .expect("the origin cleanup record stands");
    let record_bytes: Vec<u8> = std::fs::read(path.as_path()).expect("the record reads");
    let pool: LivePool = LivePool::healthy(ORIGIN_OWN_NAME);
    let hidden: Rc<Cell<bool>> = Rc::new(Cell::new(false));
    let check: Pool = the_checks_pool();
    let probe: EpochProbe = EpochProbe {
        pool: check,
        hidden: Rc::clone(&hidden),
    };
    let device: ClearingDevice = ClearingDevice::over(&pool);
    let head: ScriptedHead = ScriptedHead::succeeding(
        fixture.plan_folder(),
        fixture.recorded().clone_guid,
        Rc::clone(&hidden),
    );
    let holders: ScriptedHolders = ScriptedHolders::always(a_clear_scan());
    let settle: ScriptedSettle = ScriptedSettle::succeeding();
    let change: PathBuf = path.clone();
    let writer = || {
        std::fs::set_permissions(
            change.as_path(),
            std::fs::Permissions::from_mode(A_RECORD_MODE_THE_READER_REFUSES),
        )
        .expect("the record's mode changes during the origin attempt");
    };
    let reads = AWriterDuringTheOriginAttempt {
        inner: &pool,
        hidden: Rc::clone(&hidden),
        action: &writer,
        pinned: false,
        fired: Cell::new(false),
    };
    let stop: RemovalStop = complete(&TheCompletion {
        fixture: &fixture,
        pool: &reads,
        check: &probe,
        probe: &probe,
        device: &device,
        head: &head,
        holders: &holders,
        settle: &settle,
        cancelling: None,
        budget: the_budget(),
    })
    .expect_err("the record removal refuses the removal");
    assert!(
        reads.fired.get(),
        "the action ran during the origin attempt"
    );
    let message: String = stop.message();
    let full_name: String = the_origin_full_name();
    let destruction: String = line_of_a_destruction(full_name.as_str());
    assert!(message.contains(destruction.as_str()), "{message}");
    assert!(message.contains("could not be updated"), "{message}");
    assert!(
        message.contains(path.display().to_string().as_str()),
        "{message}"
    );
    let refusal: String = format!(
        "not-this-accounts on `file`: mode {:04o}",
        A_RECORD_MODE_THE_READER_REFUSES
    );
    assert!(message.contains(refusal.as_str()), "{message}");
    assert!(
        !message
            .to_ascii_lowercase()
            .contains("nothing was destroyed"),
        "{message}"
    );
    assert!(
        !message.contains("snapshot stays until a person acts"),
        "{message}"
    );
    assert_eq!(
        std::fs::read(path.as_path()).expect("the record remains"),
        record_bytes
    );
}

/// A direct removal with an absent origin reports its absence without a destruction line.
#[test]
fn an_absent_origin_whose_record_removal_fails_reports_absence_without_a_destruction_line() {
    let fixture: RemovalFixture = a_fixture("origin-removal-absent-record-fails");
    let folder: CleanupFolder =
        CleanupFolder::open_or_create(fixture.common()).expect("the cleanup folder opens");
    let path: PathBuf = folder
        .publish(&an_owed_record())
        .expect("the origin cleanup record stands");
    let record_bytes: Vec<u8> = std::fs::read(path.as_path()).expect("the record reads");
    let pool: LivePool = LivePool::healthy(ORIGIN_OWN_NAME);
    let hidden: Rc<Cell<bool>> = Rc::new(Cell::new(false));
    let check: Pool = the_checks_pool();
    let probe: EpochProbe = EpochProbe {
        pool: check,
        hidden: Rc::clone(&hidden),
    };
    let device: ClearingDevice = ClearingDevice::over(&pool);
    let head: ScriptedHead = ScriptedHead::succeeding(
        fixture.plan_folder(),
        fixture.recorded().clone_guid,
        Rc::clone(&hidden),
    );
    let holders: ScriptedHolders = ScriptedHolders::always(a_clear_scan());
    let settle: ScriptedSettle = ScriptedSettle::succeeding();
    let change: PathBuf = path.clone();
    let writer = || {
        std::fs::set_permissions(
            change.as_path(),
            std::fs::Permissions::from_mode(A_RECORD_MODE_THE_READER_REFUSES),
        )
        .expect("the record's mode changes during the origin attempt");
        for pair in pool.lists.borrow_mut().iter_mut() {
            if pair.0 == ORIGIN_DATASET {
                pair.1.clear();
            }
        }
    };
    let reads = AWriterDuringTheOriginAttempt {
        inner: &pool,
        hidden: Rc::clone(&hidden),
        action: &writer,
        pinned: false,
        fired: Cell::new(false),
    };
    let stop: RemovalStop = complete(&TheCompletion {
        fixture: &fixture,
        pool: &reads,
        check: &probe,
        probe: &probe,
        device: &device,
        head: &head,
        holders: &holders,
        settle: &settle,
        cancelling: None,
        budget: the_budget(),
    })
    .expect_err("the record removal refuses the removal");
    assert!(
        reads.fired.get(),
        "the action ran during the origin attempt"
    );
    let message: String = stop.message();
    let full_name: String = the_origin_full_name();
    let destruction: String = line_of_a_destruction(full_name.as_str());
    assert!(message.contains("already absent"), "{message}");
    assert!(message.contains("could not be updated"), "{message}");
    assert!(
        message.contains(path.display().to_string().as_str()),
        "{message}"
    );
    let refusal: String = format!(
        "not-this-accounts on `file`: mode {:04o}",
        A_RECORD_MODE_THE_READER_REFUSES
    );
    assert!(message.contains(refusal.as_str()), "{message}");
    assert!(!message.contains(destruction.as_str()), "{message}");
    assert!(
        !message
            .to_ascii_lowercase()
            .contains("nothing was destroyed"),
        "{message}"
    );
    assert_eq!(
        std::fs::read(path.as_path()).expect("the record remains"),
        record_bytes
    );
}

/// A direct removal whose blocked origin cannot be written back keeps the blocked outcome.
#[test]
fn a_blocked_origin_whose_record_write_fails_keeps_the_blocked_outcome() {
    let fixture: RemovalFixture = a_fixture("origin-removal-blocked-record-fails");
    let folder: CleanupFolder =
        CleanupFolder::open_or_create(fixture.common()).expect("the cleanup folder opens");
    let path: PathBuf = folder
        .publish(&an_owed_record())
        .expect("the origin cleanup record stands");
    let record_bytes: Vec<u8> = std::fs::read(path.as_path()).expect("the record reads");
    let folder_path: PathBuf = folder.path().to_path_buf();
    let pool: LivePool = LivePool::healthy(ORIGIN_OWN_NAME);
    let hidden: Rc<Cell<bool>> = Rc::new(Cell::new(false));
    let check: Pool = the_checks_pool();
    let probe: EpochProbe = EpochProbe {
        pool: check,
        hidden: Rc::clone(&hidden),
    };
    let device: ClearingDevice = ClearingDevice::over(&pool);
    let head: ScriptedHead = ScriptedHead::succeeding(
        fixture.plan_folder(),
        fixture.recorded().clone_guid,
        Rc::clone(&hidden),
    );
    let holders: ScriptedHolders = ScriptedHolders::always(a_clear_scan());
    let settle: ScriptedSettle = ScriptedSettle::succeeding();
    let change: PathBuf = folder_path.clone();
    let writer = || {
        std::fs::set_permissions(change.as_path(), std::fs::Permissions::from_mode(0o500))
            .expect("the cleanup folder refuses new files during the origin attempt");
    };
    let reads = AWriterDuringTheOriginAttempt {
        inner: &pool,
        hidden: Rc::clone(&hidden),
        action: &writer,
        pinned: true,
        fired: Cell::new(false),
    };
    let stop: RemovalStop = complete(&TheCompletion {
        fixture: &fixture,
        pool: &reads,
        check: &probe,
        probe: &probe,
        device: &device,
        head: &head,
        holders: &holders,
        settle: &settle,
        cancelling: None,
        budget: the_budget(),
    })
    .expect_err("the record write refuses the removal");
    std::fs::set_permissions(
        folder_path.as_path(),
        std::fs::Permissions::from_mode(THE_PRIVATE_FOLDER_MODE),
    )
    .expect("the cleanup folder's private mode is restored");
    assert!(
        reads.fired.get(),
        "the action ran during the origin attempt"
    );
    let message: String = stop.message();
    assert!(message.contains("still pinned"), "{message}");
    assert!(
        message.contains("1 clone(s) and 0 hold(s) pin the snapshot"),
        "{message}"
    );
    assert!(
        !message.contains("a later worktree command tries it again"),
        "{message}"
    );
    assert!(
        message.contains("fix what refused the record update"),
        "{message}"
    );
    assert!(message.contains("could not be updated"), "{message}");
    assert!(
        message.contains(path.display().to_string().as_str()),
        "{message}"
    );
    assert!(message.contains("unreadable on `file`"), "{message}");
    assert!(
        !message
            .to_ascii_lowercase()
            .contains("nothing was destroyed"),
        "{message}"
    );
    assert_eq!(
        std::fs::read(path.as_path()).expect("the record remains"),
        record_bytes
    );
}
