//! What:
//!  The control of the folder a forced removal makes over a clone name that was reused:
//!  the folder the removal makes is the folder the handler opens,
//!  and the answer it waits for is filed under the object the pool answered.
//! Why:
//!  The handler names the folder and files its receipt from the dataset it verified in the pool,
//!  which is the pool's answer for the name the add's record holds,
//!  and a name that was reused answers a GUID the add never recorded.
//!  A removal that named the folder from the record's GUID made a folder nothing opens,
//!  so the handler refused at `staging-folder` and the removal waited out its unmount and stopped (issue 6672).
//!  The handler's two facts are answered here as a stand-in that says so:
//!  the folder it opens and the GUID it files under are both the pool's answer,
//!  which the control states once and both seams read.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const entered = enterTheRemovalWithForce({...});
//! expect(staging.asked).toEqual([thePoolsGuid]);
//! ```

use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::binding_inventory::EntryKind;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::registration_home::binding_name;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::clone_mount_intent::MountIntent;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::clone_mount_receipt::ReceiptOutcome;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::dataset_guid::DatasetGuid;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::plan_words::HeadWord;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_completion_fixtures::{
    ClearingDevice,
    EpochProbe,
    LivePool,
    NOW,
    ORIGIN_OWN_NAME,
    ScriptedClock,
    ScriptedHead,
    ScriptedHolders,
    ScriptedSettle,
    TheCompletion,
    a_clear_scan,
    a_fixture,
    complete_with,
    the_budget,
    the_origin_full_name,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_entry::{
    EnteredRemoval,
    EnteringTheRemoval,
    RemovalEntry,
    enter_the_removal_with_force,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_fixtures::{
    CLONE,
    CLONE_CREATETXG,
    ORIGIN_CREATETXG,
    ORIGIN_DATASET,
    ORIGIN_DATASET_GUID,
    ORIGIN_SNAPSHOT_GUID,
    RemovalFixture,
    SLOT,
    guid,
    the_stats,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_force::RemovalForce;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_forced_acts::ForcedActs;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_inventory::LiveObject;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_reads::RemovalPoolReads;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_staging_folder::RemovalStagingFolder;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_stop::RemovalStop;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::unmount_request::{
    RemovalUnmount,
    UnmountAnswer,
};
use crate::making_and_mounting_a_worktree_clone::unmounting_a_zfs_clone_folder::staging_cleanup::create_the_staging_folder;
use crate::making_and_mounting_a_worktree_clone::unmounting_a_zfs_clone_folder::staging_folder_name::staging_folder_name;
use crate::making_and_mounting_a_worktree_clone::unmounting_a_zfs_clone_folder::user_cache_pin_record::UserCachePin;
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::fixtures::{
    Answer,
    Pool,
    origin_properties,
};
use crate::the_parts_that_run_as_root_and_the_scans_they_make::checking_the_origin_mark_and_where_a_process_stands::origin_mark::MARK_OFF;
use monochromatic_zfs_request_to_openzfs_kernel_device::DatasetIdentity;
use monochromatic_zfs_request_to_openzfs_kernel_device::NvList;
use std::cell::{
    Cell,
    RefCell,
};
use std::os::unix::fs::MetadataExt;
use std::path::PathBuf;
use std::rc::Rc;

/// The GUID the pool answers under the name this fixture's record holds,
/// which is another object than the add recorded and nothing of this fixture's own.
const THE_GUID_UNDER_A_REUSED_NAME: u64 = 17_157_080_670_377_245_571;

/// The staging folder the release's own creation makes,
/// which records every GUID the order asked it for.
struct AStagingFolderThatRecordsItsName {
    /// The account's home the control states,
    /// whose `.cache` is the fixture cache.
    home: PathBuf,
    /// The pin the fixture cache answers.
    pin: UserCachePin,
    /// Every GUID the order asked the folder for,
    /// in order.
    asked: RefCell<Vec<DatasetGuid>>,
}

impl RemovalStagingFolder for AStagingFolderThatRecordsItsName {
    fn make_the_folder(
        &self,
        clone_guid: DatasetGuid,
        _common_dir: &std::path::Path,
        _nonce: &str,
    ) -> Result<(), RemovalStop> {
        self.asked.borrow_mut().push(clone_guid);
        let _made: bool = create_the_staging_folder(self.home.as_path(), &self.pin, clone_guid)
            .map_err(|said| {
                return RemovalStop::TheStagingFolderCouldNotBeMade {
                    step: String::from(super::STAGING_FOLDER_STEP),
                    said,
                };
            })?;
        return Ok(());
    }
}

/// What:
///  The handler's own answer to one removal's unmount,
///  kept to its two facts:
///  the folder it opens first and the dataset it files the answer under,
///  which the pool's answer decides.
/// Why:
///  The handler cannot run on this host,
///  and these two facts are what the wrapper has to agree with,
///  so the stand-in names them and reads the folder the removal should have made.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const unmount = { seen: undefined, requestTheUnmount(intent) { this.seen = modeOf(theFolder); return done(); } };
/// ```
struct AnUnmountThatOpensThePoolsFolder {
    /// The fixture cache the folder stands in.
    cache: PathBuf,
    /// The GUID the pool answered,
    /// which is the folder's name and the answer's dataset.
    the_pools_guid: DatasetGuid,
    /// The folder's mode at the moment the unmount was asked for,
    /// and nothing when no folder stood.
    seen: RefCell<Option<u32>>,
    /// The nonce the answer carried,
    /// which the plan's own field must repeat.
    answered_nonce: RefCell<Option<String>>,
}

impl RemovalUnmount for AnUnmountThatOpensThePoolsFolder {
    fn request_the_unmount(
        &self,
        intent: &MountIntent,
        // What: the clone-local values a forced removal writes beside its intent, which this control states as none.
        // Why:  this value files no property on a clone and reads the staging folder under a reused name instead.
        _the_values: &NvList,
        the_pools_answer: DatasetGuid,
    ) -> Result<UnmountAnswer, RemovalStop> {
        let folder: PathBuf = self.cache.join(staging_folder_name(self.the_pools_guid));
        let mode: Option<u32> = std::fs::metadata(folder.as_path())
            .ok()
            .map(|facts| return facts.mode() & 0o7777);
        *self.seen.borrow_mut() = mode;
        *self.answered_nonce.borrow_mut() = Some(String::from(intent.nonce.as_str()));
        assert_eq!(
            the_pools_answer, self.the_pools_guid,
            "the removal names the GUID the handler files its answer under, which is the pool's"
        );
        return Ok(UnmountAnswer {
            dataset: self.the_pools_guid,
            operation: intent.operation,
            nonce: intent.nonce.clone(),
            outcome: match mode {
                Some(_) => ReceiptOutcome::Done,
                None => ReceiptOutcome::Cancelled,
            },
            mount_id: None,
            failed_step: match mode {
                Some(_) => None,
                None => Some(String::from("staging-folder")),
            },
            errno: None,
            said: None,
        });
    }
}

/// What:
///  The pin the fixture cache answers,
///  read from the mount the fixture cache really is on.
/// Why:
///  The creation checks the account's cache against the pin before it makes anything,
///  and a control cannot read this account's own cache.
fn the_fixture_pin(cache: &std::fs::File) -> UserCachePin {
    let facts = crate::making_and_mounting_a_worktree_clone::unmounting_a_zfs_clone_folder::user_cache_pin::cache_mount_facts(cache)
        .expect("the fixture cache's mount reads");
    let opened: std::fs::Metadata = cache
        .metadata()
        .expect("the fixture cache's metadata reads");
    return UserCachePin {
        source: facts.source,
        root_inode: opened.ino(),
        device: 1,
    };
}

/// What:
///  Two forces over a name the pool answers with another GUID make the folder the handler opens,
///  and the receipt the handler files under that GUID is the one the removal verifies.
/// Why:
///  The owner answered on 2026-11-28 that two forces destroy the dataset the
///  record names even when the pool's answer does not match the record,
///  and the unmount the clone stands behind is the step before that destroy
///  (`doc/decision/owner-answers-of-2026-11-28-guests-swap-drives-removal-and-releases.md`).
///  So the removal has to name the clone the way the handler does,
///  which is the pool's answer,
///  and the control reads the folder and the answer's dataset rather than the removal's words about them.
#[test]
fn a_reused_names_removal_makes_the_folder_the_handler_opens() {
    let fixture_at: RemovalFixture = a_fixture("staging-folder-over-a-reused-name");
    let recorded_guid: DatasetGuid = fixture_at.recorded().clone_guid;
    let the_pools_guid: DatasetGuid = guid(THE_GUID_UNDER_A_REUSED_NAME);
    let origin: String = the_origin_full_name();
    let mut pool: LivePool = LivePool::healthy(ORIGIN_OWN_NAME);
    for listed in pool.identities.iter_mut() {
        if listed.0 == CLONE {
            listed.1 = DatasetIdentity {
                stats: the_stats(
                    THE_GUID_UNDER_A_REUSED_NAME,
                    false,
                    CLONE_CREATETXG,
                    0,
                    origin.as_str(),
                ),
                properties: NvList::new(),
            };
        }
    }
    assert_ne!(
        recorded_guid, the_pools_guid,
        "the pool answers another object under the name the record holds"
    );
    let home: PathBuf = fixture("staging-folder-over-a-reused-name-home");
    let cache_path: PathBuf = home.join(".cache");
    std::fs::create_dir_all(cache_path.as_path()).expect("the fixture cache is made");
    let cache: std::fs::File =
        std::fs::File::open(cache_path.as_path()).expect("the fixture cache opens");
    let staging: AStagingFolderThatRecordsItsName = AStagingFolderThatRecordsItsName {
        home: home.clone(),
        pin: the_fixture_pin(&cache),
        asked: RefCell::new(Vec::new()),
    };
    let unmount: AnUnmountThatOpensThePoolsFolder = AnUnmountThatOpensThePoolsFolder {
        cache: cache_path.clone(),
        the_pools_guid,
        seen: RefCell::new(None),
        answered_nonce: RefCell::new(None),
    };
    let at: RemovalEntry<'_> = RemovalEntry {
        common_dir: fixture_at.common(),
        slot: SLOT,
    };
    let the_start: Result<EnteredRemoval, RemovalStop> =
        enter_the_removal_with_force(&EnteringTheRemoval {
            entry: &at,
            reads: &pool,
            unmount: &unmount,
            staging: &staging,
            clock: &ScriptedClock,
            force: RemovalForce::of_count(2),
            forced_before: ForcedActs::nothing(),
            holders: None,
            forced_arm: Some(&crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::an_arm_that_ends_nothing::TheArmThatEndsNothing),
            compare_clone_cleanup: &crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_compare_clone_cleanup::NoCompareCloneCleanup,
            after_a_wait: None,
        });
    assert_eq!(
        *staging.asked.borrow(),
        vec![the_pools_guid],
        "the order asked for the folder named by the GUID the pool answered, which is the folder the handler opens"
    );
    assert_eq!(
        *unmount.seen.borrow(),
        Some(0o700),
        "the folder the handler opens stood at mode 0700 when the unmount was asked for"
    );
    assert!(
        std::fs::metadata(
            cache_path
                .join(staging_folder_name(recorded_guid))
                .as_path()
        )
        .is_err(),
        "nothing was made for the record's GUID, which no handler opens over a reused name"
    );
    let entered: EnteredRemoval = the_start.unwrap_or_else(|stop| {
        panic!(
            "two forces over a reused name reach the destroy, and this run stopped instead: {}",
            stop.message()
        )
    });
    assert_eq!(
        entered.plan.facts.clone_guid, the_pools_guid,
        "the plan names the object the pool answered and this run destroys"
    );
    assert_eq!(
        entered.plan.facts.unmount_nonce.as_str(),
        unmount
            .answered_nonce
            .borrow()
            .clone()
            .unwrap_or_default()
            .as_str(),
        "the answer the handler filed under the pool's GUID is the one this removal verified"
    );
}

/// What:
///  Two forces over a reused name reach the destroy:
///  the clone the pool answered is destroyed,
///  its own snapshots go with it,
///  the removal's records go,
///  and the checkout's snapshot the cleanup would have destroyed is left standing with a line saying why.
/// Why:
///  The owner answered on 2026-11-28 that two forces destroy the dataset the
///  record names even when the pool's answer does not match it,
///  and the guest arm of that state stopped at its unmount before this round.
///  The claims are read from the removal's own report and from the fixture's records,
///  not from the sentences the steps print about themselves.
#[test]
fn a_reused_names_removal_with_two_forces_reaches_its_destroy() {
    let fixture_at: RemovalFixture = a_fixture("a-reused-name-reaches-its-destroy");
    let recorded_guid: DatasetGuid = fixture_at.recorded().clone_guid;
    let the_pools_guid: DatasetGuid = guid(THE_GUID_UNDER_A_REUSED_NAME);
    let origin: String = the_origin_full_name();
    let mut pool: LivePool = LivePool::healthy(ORIGIN_OWN_NAME);
    for listed in pool.identities.iter_mut() {
        if listed.0 == CLONE {
            listed.1 = DatasetIdentity {
                stats: the_stats(
                    THE_GUID_UNDER_A_REUSED_NAME,
                    false,
                    CLONE_CREATETXG,
                    0,
                    origin.as_str(),
                ),
                properties: NvList::new(),
            };
        }
    }
    // The checks read the pool again before every destroy, so they answer the object the pool answered.
    let check: Pool = Pool::new(vec![
        (
            CLONE,
            Answer::of(
                the_stats(
                    THE_GUID_UNDER_A_REUSED_NAME,
                    false,
                    CLONE_CREATETXG,
                    0,
                    origin.as_str(),
                ),
                NvList::new(),
            ),
        ),
        (
            ORIGIN_DATASET,
            Answer::of(
                the_stats(ORIGIN_DATASET_GUID, false, 2, 1, ""),
                NvList::new(),
            ),
        ),
        (
            origin.as_str(),
            Answer::of(
                the_stats(ORIGIN_SNAPSHOT_GUID, true, ORIGIN_CREATETXG, 0, ""),
                origin_properties(Some(MARK_OFF), Some(0)),
            ),
        ),
    ]);
    let hidden: Rc<Cell<bool>> = Rc::new(Cell::new(false));
    let probe: EpochProbe = EpochProbe {
        pool: check,
        hidden: Rc::clone(&hidden),
    };
    let device: ClearingDevice = ClearingDevice::over(&pool);
    let head: ScriptedHead =
        ScriptedHead::succeeding(fixture_at.plan_folder(), the_pools_guid, Rc::clone(&hidden));
    let holders: ScriptedHolders = ScriptedHolders::always(a_clear_scan());
    let settle: ScriptedSettle = ScriptedSettle::succeeding();
    let home: PathBuf = fixture("a-reused-name-reaches-its-destroy-home");
    let cache_path: PathBuf = home.join(".cache");
    std::fs::create_dir_all(cache_path.as_path()).expect("the fixture cache is made");
    let cache: std::fs::File =
        std::fs::File::open(cache_path.as_path()).expect("the fixture cache opens");
    let staging: AStagingFolderThatRecordsItsName = AStagingFolderThatRecordsItsName {
        home: home.clone(),
        pin: the_fixture_pin(&cache),
        asked: RefCell::new(Vec::new()),
    };
    let unmount: AnUnmountThatOpensThePoolsFolder = AnUnmountThatOpensThePoolsFolder {
        cache: cache_path,
        the_pools_guid,
        seen: RefCell::new(None),
        answered_nonce: RefCell::new(None),
    };
    // What: every snapshot the pool lists under the clone before the run, ordered by name.
    // Why: the device the batch sends to empties the pool's list, so the reading is taken before the removal and the
    //  control compares what the report says went with what the pool held.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const listed = pool.snapshotsOf(CLONE).map(fullName).sort();
    // ```
    let mut listed: Vec<String> = pool
        .snapshots_of(CLONE, the_pools_guid)
        .expect("the pool's own list reads")
        .iter()
        .map(|object| return object.full_name())
        .collect();
    listed.sort();
    let done = complete_with(
        &TheCompletion {
            fixture: &fixture_at,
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
        NOW,
        &staging,
        &unmount,
        RemovalForce::of_count(2),
    )
    .expect("two forces over a reused name reach the destroy");
    assert_eq!(
        done.dataset,
        String::from(CLONE),
        "the report names the dataset the record's name holds"
    );
    assert_eq!(
        done.destroyed, listed,
        "the batch records every snapshot the pool listed, ordered by name"
    );
    assert_eq!(done.head, HeadWord::Gone, "the head went after the batch");
    assert!(
        done.records.plan_removed,
        "the plan this run wrote is removed"
    );
    assert!(
        !crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::registration_home::home_folder(fixture_at.common())
            .join(binding_name(SLOT))
            .exists(),
        "the binding went, because the slot's claim proved it this removal's"
    );
    assert!(
        done.text()
            .contains(format!("the origin cleanup destroyed the snapshot `{origin}`").as_str()),
        "the report names the checkout snapshot this run destroyed: {}",
        done.text()
    );
    assert_eq!(
        done.forced.recorded_guid.as_deref(),
        Some(recorded_guid.file_name().as_str()),
        "the report names the GUID the record held"
    );
    assert_eq!(
        done.forced.answered_guid.as_deref(),
        Some(the_pools_guid.file_name().as_str()),
        "the report names the GUID the pool answered"
    );
}

/// What:
///  A whole removal with two forces over the state the issue calls the reused name:
///  another clone GUID,
///  another origin snapshot GUID and name,
///  and another origin dataset GUID,
///  all of them the pool's answers rather than the add's.
/// Why:
///  The second read of issue 6672 asked for exactly this state:
///  where the identities that differ are the origin's,
///  a run used to destroy the clone's snapshots and its head and then refuse at the records' end,
///  because that end compared the binding's origin fields with the plan's live ones.
///  So the control reads the pool's own plan folder,
///  the registration,
///  the binding and the printed lines after the run.
#[test]
fn a_reused_names_removal_whose_origin_differs_too_reaches_its_destroy() {
    const ANOTHER_ORIGIN_OWN_NAME: &str =
        "git-worktree-clone-origin-99887766554433221100ffeeddccbbaa";
    const ANOTHER_ORIGIN_SNAPSHOT_GUID: u64 = 11_050_373_805_378_911_969;
    const ANOTHER_ORIGIN_DATASET_GUID: u64 = 4_815_162_342_109_876_545;
    let another_origin: String = format!("{ORIGIN_DATASET}@{ANOTHER_ORIGIN_OWN_NAME}");
    let fixture_at: RemovalFixture = a_fixture("a-reused-name-whose-origin-differs-too")
        .with_origin_snapshot(another_origin.as_str());
    // What: the GUID the add recorded, read before the run, because the run removes the binding it comes from.
    // Why: the control compares the plan folder's names after the removal.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const recordedGuid = fixture.recorded().cloneGuid;
    // ```
    let recorded_guid: DatasetGuid = fixture_at.recorded().clone_guid;
    let the_pools_guid: DatasetGuid = guid(THE_GUID_UNDER_A_REUSED_NAME);
    // The pool answers the clone the record names with another GUID, its origin with another name and GUID, and the
    // origin dataset with another GUID.
    let the_live_clone = |properties: NvList| {
        return Answer::of(
            the_stats(
                THE_GUID_UNDER_A_REUSED_NAME,
                false,
                CLONE_CREATETXG,
                0,
                another_origin.as_str(),
            ),
            properties,
        );
    };
    let check: Pool = Pool::new(vec![
        (CLONE, the_live_clone(NvList::new())),
        (
            ORIGIN_DATASET,
            Answer::of(
                the_stats(ANOTHER_ORIGIN_DATASET_GUID, false, 2, 1, ""),
                NvList::new(),
            ),
        ),
        (
            another_origin.as_str(),
            Answer::of(
                the_stats(ANOTHER_ORIGIN_SNAPSHOT_GUID, true, ORIGIN_CREATETXG, 0, ""),
                origin_properties(Some(MARK_OFF), Some(0)),
            ),
        ),
    ]);
    let mut pool: LivePool = LivePool::healthy(ANOTHER_ORIGIN_OWN_NAME);
    for listed in pool.identities.iter_mut() {
        if listed.0 == CLONE {
            listed.1 = DatasetIdentity {
                stats: the_stats(
                    THE_GUID_UNDER_A_REUSED_NAME,
                    false,
                    CLONE_CREATETXG,
                    0,
                    another_origin.as_str(),
                ),
                properties: NvList::new(),
            };
        }
        if listed.0 == ORIGIN_DATASET {
            listed.1 = DatasetIdentity {
                stats: the_stats(ANOTHER_ORIGIN_DATASET_GUID, false, 2, 1, ""),
                properties: NvList::new(),
            };
        }
        if listed.0 == another_origin {
            listed.1 = DatasetIdentity {
                stats: the_stats(ANOTHER_ORIGIN_SNAPSHOT_GUID, true, ORIGIN_CREATETXG, 0, ""),
                properties: origin_properties(Some(MARK_OFF), Some(0)),
            };
        }
    }
    // What: the checkout's own list of its snapshots carries the object the live clone's `origin` names.
    // Why: the origin act reads that list, so a pool whose replies name one object and whose list holds another
    //  answers a snapshot it does not have and the act reports it as gone (issue: this round's own control).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // pool.listOf(ORIGIN_DATASET) = [liveObject(anotherOrigin)];
    // ```
    for pair in pool.lists.borrow_mut().iter_mut() {
        if pair.0 == ORIGIN_DATASET {
            pair.1 = vec![LiveObject {
                kind: EntryKind::Snapshot,
                name: String::from(ANOTHER_ORIGIN_OWN_NAME),
                guid: guid(ANOTHER_ORIGIN_SNAPSHOT_GUID),
                createtxg: ORIGIN_CREATETXG,
                owning_dataset: String::from(ORIGIN_DATASET),
                owning_dataset_guid: guid(ANOTHER_ORIGIN_DATASET_GUID),
            }];
        }
    }
    let hidden: Rc<Cell<bool>> = Rc::new(Cell::new(false));
    let probe: EpochProbe = EpochProbe {
        pool: check,
        hidden: Rc::clone(&hidden),
    };
    let device: ClearingDevice = ClearingDevice::over(&pool);
    let head: ScriptedHead =
        ScriptedHead::succeeding(fixture_at.plan_folder(), the_pools_guid, Rc::clone(&hidden));
    let holders: ScriptedHolders = ScriptedHolders::always(a_clear_scan());
    let settle: ScriptedSettle = ScriptedSettle::succeeding();
    let home: PathBuf = fixture("a-reused-name-whose-origin-differs-too-home");
    let cache_path: PathBuf = home.join(".cache");
    std::fs::create_dir_all(cache_path.as_path()).expect("the fixture cache is made");
    let cache: std::fs::File =
        std::fs::File::open(cache_path.as_path()).expect("the fixture cache opens");
    let staging: AStagingFolderThatRecordsItsName = AStagingFolderThatRecordsItsName {
        home: home.clone(),
        pin: the_fixture_pin(&cache),
        asked: RefCell::new(Vec::new()),
    };
    let unmount: AnUnmountThatOpensThePoolsFolder = AnUnmountThatOpensThePoolsFolder {
        cache: cache_path,
        the_pools_guid,
        seen: RefCell::new(None),
        answered_nonce: RefCell::new(None),
    };
    let done = complete_with(
        &TheCompletion {
            fixture: &fixture_at,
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
        NOW,
        &staging,
        &unmount,
        RemovalForce::of_count(2),
    )
    .expect("two forces over a reused name whose origin differs too reach the destroy");
    assert_eq!(
        done.head,
        HeadWord::Gone,
        "the head destroy went and its absence is proved"
    );
    assert_eq!(
        done.plan_path,
        fixture_at.plan_folder().join(the_pools_guid.file_name()),
        "the plan stands under the GUID the pool answered"
    );
    assert!(
        !fixture_at
            .plan_folder()
            .join(recorded_guid.file_name())
            .exists(),
        "no plan stands under the GUID the add recorded"
    );
    assert!(
        !crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::registration_home::home_folder(fixture_at.common())
            .join(binding_name(SLOT))
            .exists(),
        "the binding went, because the slot's claim proved it this removal's"
    );
    assert_eq!(
        settle.calls.get(),
        1,
        "the settle was asked once, with the proof the plan's absence gave it"
    );
    assert!(
        done.forced
            .lines
            .iter()
            .any(|line| return line.contains("the record held `")
                && line.contains("` and the pool answered `")),
        "the line naming both GUIDs is in the report: {:?}",
        done.forced
    );
    assert!(
        done.text().contains(
            format!("the origin cleanup destroyed the snapshot `{another_origin}`").as_str()
        ),
        "the report names the checkout snapshot this run destroyed: {}",
        done.text()
    );
}

/// What:
///  A removal that destroys a clone it could not prove and then stops still
///  prints the line that names the dataset and both GUIDs.
/// Why:
///  The report is written only by a removal that finishes,
///  and the project's answer calls that line the only trace of a destroy nothing proved,
///  so a stop after the destroy must carry it (issue 6672's second read).
#[test]
fn a_stop_after_an_unproved_clones_destroy_still_names_both_guids() {
    let fixture_at: RemovalFixture = a_fixture("a-stop-after-an-unproved-destroy");
    let recorded_guid: DatasetGuid = fixture_at.recorded().clone_guid;
    let the_pools_guid: DatasetGuid = guid(THE_GUID_UNDER_A_REUSED_NAME);
    let origin: String = the_origin_full_name();
    let mut pool: LivePool = LivePool::healthy(ORIGIN_OWN_NAME);
    for listed in pool.identities.iter_mut() {
        if listed.0 == CLONE {
            listed.1 = DatasetIdentity {
                stats: the_stats(
                    THE_GUID_UNDER_A_REUSED_NAME,
                    false,
                    CLONE_CREATETXG,
                    0,
                    origin.as_str(),
                ),
                properties: NvList::new(),
            };
        }
    }
    let check: Pool = Pool::new(vec![
        (
            CLONE,
            Answer::of(
                the_stats(
                    THE_GUID_UNDER_A_REUSED_NAME,
                    false,
                    CLONE_CREATETXG,
                    0,
                    origin.as_str(),
                ),
                NvList::new(),
            ),
        ),
        (
            ORIGIN_DATASET,
            Answer::of(
                the_stats(ORIGIN_DATASET_GUID, false, 2, 1, ""),
                NvList::new(),
            ),
        ),
        (
            origin.as_str(),
            Answer::of(
                the_stats(ORIGIN_SNAPSHOT_GUID, true, ORIGIN_CREATETXG, 0, ""),
                origin_properties(Some(MARK_OFF), Some(0)),
            ),
        ),
    ]);
    let hidden: Rc<Cell<bool>> = Rc::new(Cell::new(false));
    let probe: EpochProbe = EpochProbe {
        pool: check,
        hidden: Rc::clone(&hidden),
    };
    let device: ClearingDevice = ClearingDevice::over(&pool);
    let head: ScriptedHead =
        ScriptedHead::succeeding(fixture_at.plan_folder(), the_pools_guid, Rc::clone(&hidden));
    let holders: ScriptedHolders = ScriptedHolders::always(a_clear_scan());
    let settle: ScriptedSettle =
        ScriptedSettle::refusing(String::from("the control refuses the registration"));
    let home: PathBuf = fixture("a-stop-after-an-unproved-destroy-home");
    let cache_path: PathBuf = home.join(".cache");
    std::fs::create_dir_all(cache_path.as_path()).expect("the fixture cache is made");
    let cache: std::fs::File =
        std::fs::File::open(cache_path.as_path()).expect("the fixture cache opens");
    let staging: AStagingFolderThatRecordsItsName = AStagingFolderThatRecordsItsName {
        home,
        pin: the_fixture_pin(&cache),
        asked: RefCell::new(Vec::new()),
    };
    let unmount: AnUnmountThatOpensThePoolsFolder = AnUnmountThatOpensThePoolsFolder {
        cache: cache_path,
        the_pools_guid,
        seen: RefCell::new(None),
        answered_nonce: RefCell::new(None),
    };
    let stop: RemovalStop = complete_with(
        &TheCompletion {
            fixture: &fixture_at,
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
        NOW,
        &staging,
        &unmount,
        RemovalForce::of_count(2),
    )
    .expect_err("the settle the control refuses stops the removal after the destroy");
    let said: String = stop.message();
    assert!(
        said.contains(recorded_guid.file_name().as_str())
            && said.contains(the_pools_guid.file_name().as_str()),
        "the stop names the GUID the record held and the one the pool answered: {said}"
    );
    assert!(
        said.contains("the record held `") && said.contains("` and the pool answered `"),
        "the line is the one the project calls the only trace of that destroy: {said}"
    );
    assert!(
        said.contains(format!("the origin cleanup destroyed the snapshot `{origin}`").as_str()),
        "the stop also carries the line that names the snapshot this run destroyed: {said}"
    );
}
