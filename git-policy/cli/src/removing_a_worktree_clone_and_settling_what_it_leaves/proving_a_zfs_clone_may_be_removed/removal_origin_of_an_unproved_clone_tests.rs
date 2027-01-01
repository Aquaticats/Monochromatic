//! What:
//!  The host controls of the act a forced removal of a clone the wrapper could not prove does about the snapshot that clone was made from.
//! Why:
//!  No control on a person's machine may destroy a snapshot of a real pool,
//!  so every arm answers the pool reads and the one request with scripted values,
//!  reads the requests the removal sent in their order,
//!  and reads the lines a person is printed.
//!  The states the owner's answer names are here:
//!  a snapshot nothing depends on,
//!  one another clone depends on,
//!  and one the pool refuses;
//!  beside them the two counts that must change nothing,
//!  one force and no force.
//!  A marked origin,
//!  and a person's user hold,
//!  are read by other controls:
//!  the removal's deferred-origin check refuses a marked origin before its first snapshot request,
//!  and a hold the pool answers is the refusal arm here.
//!
//!  In TS you'd write (pseudocode):
//! ```ts
//! const done = completeWith(theScene({...}), twoForces);
//! expect(device.when).toEqual([['clone@own', false], [live, true]]);
//! ```

use super::{
    BlockReason,
    line_of_a_snapshot_this_run_left,
};
use crate::waits_logs_names_and_checksums_used_everywhere::recording_the_write_the_program_is_stuck_in::current_step_record::one_line;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::binding_inventory::EntryKind;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::dataset_guid::DatasetGuid;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::plan_words::HeadWord;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_completion_fixtures::{
    ADoneUnmount,
    AStagingFolderAControlAnswers,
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
    complete_with,
    the_budget,
    the_checks_pool,
    the_origin_full_name,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_fixtures::{
    CLONE,
    CLONE_CREATETXG,
    ORIGIN_CREATETXG,
    ORIGIN_DATASET,
    ORIGIN_DATASET_GUID,
    ORIGIN_SNAPSHOT_GUID,
    OWN_CREATETXG,
    OWN_GUID,
    OWN_SNAPSHOT,
    POOL,
    POOL_GUID,
    RemovalFixture,
    SANOID_CREATETXG,
    SANOID_GUID,
    SANOID_SNAPSHOT,
    guid,
    the_stats,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_force::RemovalForce;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_inventory::LiveObject;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_report::TheRemovalDone;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_stop::RemovalStop;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::taking_snapshots_for_the_zfs_clone_route::snapshot_batch_send::SnapshotDestroyDevice;
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::fixtures::{
    Answer,
    Pool,
    origin_properties,
};
use crate::the_parts_that_run_as_root_and_the_scans_they_make::checking_the_origin_mark_and_where_a_process_stands::origin_mark::MARK_OFF;
use monochromatic_zfs_request_to_openzfs_kernel_device::{
    DatasetIdentity,
    DeviceError,
    NvList,
};
use std::cell::{
    Cell,
    RefCell,
};
use std::rc::Rc;

///  The own name of the origin snapshot the live clone's `origin` property answers,
///  which the add's record never held.
const THE_LIVE_OWN_NAME: &str = "git-worktree-clone-origin-ffeeddccbbaa99887766554433221100";

///  The live origin snapshot's GUID,
///  which is another object than the one the add recorded.
const THE_LIVE_SNAPSHOT_GUID: u64 = 11_050_373_805_378_911_968;

///  The GUID the pool answers under the name the add's record holds,
///  which is another object than the add recorded.
const THE_GUID_UNDER_A_REUSED_NAME: u64 = 17_157_080_670_377_245_571;

/// What:
///  How many clones pin the live origin snapshot and whether a writer marked it.
/// Why:
///  The one place a control states the state the act judges,
///  so an arm that changes one of the three says so and no other arm reads its own copy of the healthy answer.
///
///  In TS you'd write (pseudocode):
/// ```ts
/// type TheLiveOrigin = { clones: number; mark: number };
/// ```
struct TheLiveOrigin {
    /// How many clones of the snapshot are live.
    clones: u64,
    /// The `defer_destroy` property's value.
    mark: u64,
}

impl TheLiveOrigin {
    /// A snapshot no clone and no hold pins,
    /// which is what a destroyed clone's own origin answers.
    fn free() -> TheLiveOrigin {
        return TheLiveOrigin {
            clones: 0,
            mark: MARK_OFF,
        };
    }
}

/// What:
///  The dataset the live origin snapshot is on.
/// Why:
///  The owner's answer is about a snapshot of the checkout's own dataset,
///  and a clone a person made by hand can be made from a snapshot of any dataset of the pool,
///  so an arm has to be able to state which dataset its scene's origin is on.
///
///  In TS you'd write (pseudocode):
/// ```ts
/// type TheOriginsDataset = { name: string; guid: DatasetGuid };
/// ```
struct TheOriginsDataset {
    /// The dataset's full name.
    name: String,
    /// The dataset's GUID,
    /// which the live read of an origin on another dataset answers.
    guid: DatasetGuid,
}

impl TheOriginsDataset {
    /// The checkout's own dataset,
    /// which is the one this repository's slots are cloned from.
    fn the_checkout() -> TheOriginsDataset {
        return TheOriginsDataset {
            name: String::from(ORIGIN_DATASET),
            guid: guid(ORIGIN_DATASET_GUID),
        };
    }
}

///  Another checkout's dataset in the same pool,
///  which no slot of this repository is cloned from.
const ANOTHER_CHECKOUT_DATASET: &str = "tank/another-checkout";

///  That dataset's GUID.
const ANOTHER_CHECKOUT_DATASET_GUID: u64 = 4_815_162_342_109_876_545;

///  The full name the live clone's `origin` property answers.
fn the_live_full_name(origins: &TheOriginsDataset) -> String {
    return format!("{}@{THE_LIVE_OWN_NAME}", origins.name);
}

/// What:
///  One scene's pool reads and one recording device,
///  so an arm reads the requests in the order they were sent.
/// Why:
///  The clone's own snapshot request and the origin snapshot's must be told apart by their order as well as by their names,
///  and only a device that says when each arrived can prove the clone went first.
///
///  In TS you'd write (pseudocode):
/// ```ts
/// const device = { inner, when: [] };
/// ```
struct TheRequestsInOrder {
    /// The device that empties the pool's lists.
    inner: ClearingDevice,
    /// Whether the clone's head destroy had gone when the request arrived.
    head_had_gone: Rc<Cell<bool>>,
    /// Every name this device was asked to destroy,
    /// with whether the head had gone.
    when: RefCell<Vec<(String, bool)>>,
}

impl SnapshotDestroyDevice for TheRequestsInOrder {
    fn destroy_snaps(
        &self,
        pool: &str,
        names: &[&str],
    ) -> Result<Option<NvList>, DeviceError> {
        for name in names {
            self.when
                .borrow_mut()
                .push((String::from(*name), self.head_had_gone.get()));
        }
        return self.inner.destroy_snaps(pool, names);
    }
}

/// What:
///  One whole removal's seams,
///  over a pool the control scripts.
/// Why:
///  Every arm differs in the pool's answer or the force count,
///  so one scene keeps the rest of the arrangement out of each arm.
///
///  In TS you'd write (pseudocode):
/// ```ts
/// type Scene = { fixture, pool, probe, device, head, headHadGone, poolGuid };
/// ```
struct AScene {
    /// The throwaway repository and its records.
    fixture: RemovalFixture,
    /// The reads the lineage proof and this act make.
    pool: LivePool,
    /// The reads the absence proofs and the checks make.
    probe: EpochProbe,
    /// The one snapshot device,
    /// which says when each request arrived.
    device: TheRequestsInOrder,
    /// The head's own device.
    head: ScriptedHead,
    /// Whether the clone's head destroy has gone.
    head_had_gone: Rc<Cell<bool>>,
    /// The GUID the pool answers for the clone,
    /// which is the plan's file name.
    the_pools_guid: DatasetGuid,
}

/// What:
///  The scene a reused name makes:
///  the pool answers another clone GUID,
///  and that clone's `origin` property answers a snapshot of its own.
/// Why:
///  The act's subject is the snapshot the live clone names,
///  so the record's own snapshot is on the checkout too and must never be asked for.
///
///  In TS you'd write (pseudocode):
/// ```ts
/// const scene = aSceneOverAReusedName('x', TheLiveOrigin.free());
/// ```
fn a_scene_over_a_reused_name(
    name: &str,
    live: TheLiveOrigin,
    origins: TheOriginsDataset,
) -> AScene {
    let fixture: RemovalFixture = a_fixture(name);
    let live_full: String = the_live_full_name(&origins);
    let pool: LivePool = LivePool {
        identities: vec![
            (
                String::from(POOL),
                DatasetIdentity {
                    stats: the_stats(POOL_GUID, false, 1, 0, ""),
                    properties: NvList::new(),
                },
            ),
            (
                String::from(CLONE),
                DatasetIdentity {
                    stats: the_stats(
                        THE_GUID_UNDER_A_REUSED_NAME,
                        false,
                        CLONE_CREATETXG,
                        0,
                        live_full.as_str(),
                    ),
                    properties: NvList::new(),
                },
            ),
            (
                origins.name.clone(),
                DatasetIdentity {
                    stats: the_stats(origins.guid.value(), false, 2, 1, ""),
                    properties: NvList::new(),
                },
            ),
            (
                live_full.clone(),
                DatasetIdentity {
                    stats: the_stats(
                        THE_LIVE_SNAPSHOT_GUID,
                        true,
                        ORIGIN_CREATETXG,
                        live.clones,
                        "",
                    ),
                    properties: origin_properties(Some(live.mark), Some(0)),
                },
            ),
            (
                the_origin_full_name(),
                DatasetIdentity {
                    stats: the_stats(ORIGIN_SNAPSHOT_GUID, true, ORIGIN_CREATETXG, 1, ""),
                    properties: origin_properties(Some(MARK_OFF), Some(0)),
                },
            ),
        ],
        lists: Rc::new(RefCell::new(vec![
            (
                String::from(CLONE),
                vec![
                    LiveObject {
                        kind: EntryKind::Snapshot,
                        name: String::from(OWN_SNAPSHOT),
                        guid: guid(OWN_GUID),
                        createtxg: OWN_CREATETXG,
                        owning_dataset: String::from(CLONE),
                        owning_dataset_guid: guid(THE_GUID_UNDER_A_REUSED_NAME),
                    },
                    LiveObject {
                        kind: EntryKind::Snapshot,
                        name: String::from(SANOID_SNAPSHOT),
                        guid: guid(SANOID_GUID),
                        createtxg: SANOID_CREATETXG,
                        owning_dataset: String::from(CLONE),
                        owning_dataset_guid: guid(THE_GUID_UNDER_A_REUSED_NAME),
                    },
                ],
            ),
            (
                origins.name.clone(),
                vec![
                    LiveObject {
                        kind: EntryKind::Snapshot,
                        name: String::from(THE_LIVE_OWN_NAME),
                        guid: guid(THE_LIVE_SNAPSHOT_GUID),
                        createtxg: ORIGIN_CREATETXG,
                        owning_dataset: origins.name.clone(),
                        owning_dataset_guid: origins.guid,
                    },
                    LiveObject {
                        kind: EntryKind::Snapshot,
                        name: String::from(ORIGIN_OWN_NAME),
                        guid: guid(ORIGIN_SNAPSHOT_GUID),
                        createtxg: ORIGIN_CREATETXG,
                        owning_dataset: String::from(ORIGIN_DATASET),
                        owning_dataset_guid: guid(ORIGIN_DATASET_GUID),
                    },
                ],
            ),
        ])),
        bookmarks: Rc::new(RefCell::new(Vec::new())),
    };
    let check: Pool = Pool::new(vec![
        (
            CLONE,
            Answer::of(
                the_stats(
                    THE_GUID_UNDER_A_REUSED_NAME,
                    false,
                    CLONE_CREATETXG,
                    0,
                    live_full.as_str(),
                ),
                NvList::new(),
            ),
        ),
        (
            origins.name.as_str(),
            Answer::of(
                the_stats(origins.guid.value(), false, 2, 1, ""),
                NvList::new(),
            ),
        ),
        (
            live_full.as_str(),
            Answer::of(
                the_stats(
                    THE_LIVE_SNAPSHOT_GUID,
                    true,
                    ORIGIN_CREATETXG,
                    live.clones,
                    "",
                ),
                origin_properties(Some(live.mark), Some(0)),
            ),
        ),
    ]);
    return a_scene_over(fixture, pool, check, guid(THE_GUID_UNDER_A_REUSED_NAME));
}

/// What:
///  The scene a clone the pool proves makes,
///  which is the healthy tuple of the removal's own controls.
/// Why:
///  A run with no force over a clone the pool proves still cleans its origin up by the record's own name,
///  and that arm must read the same after this change as it read before it.
///
///  In TS you'd write (pseudocode):
/// ```ts
/// const scene = aSceneOfACloneThePoolProves('x');
/// ```
fn a_scene_of_a_clone_the_pool_proves(name: &str) -> AScene {
    let fixture: RemovalFixture = a_fixture(name);
    return a_scene_over(
        fixture,
        LivePool::healthy(ORIGIN_OWN_NAME),
        the_checks_pool(),
        guid(crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_fixtures::CLONE_GUID),
    );
}

///  The four seams every scene shares,
///  made over the pool and the check a caller answered.
fn a_scene_over(
    fixture: RemovalFixture,
    pool: LivePool,
    check: Pool,
    the_pools_guid: DatasetGuid,
) -> AScene {
    let head_had_gone: Rc<Cell<bool>> = Rc::new(Cell::new(false));
    let device: TheRequestsInOrder = TheRequestsInOrder {
        inner: ClearingDevice::over(&pool),
        head_had_gone: Rc::clone(&head_had_gone),
        when: RefCell::new(Vec::new()),
    };
    let head: ScriptedHead = ScriptedHead::succeeding(
        fixture.plan_folder(),
        the_pools_guid,
        Rc::clone(&head_had_gone),
    );
    return AScene {
        fixture,
        pool,
        probe: EpochProbe {
            pool: check,
            hidden: Rc::clone(&head_had_gone),
        },
        device,
        head,
        head_had_gone,
        the_pools_guid,
    };
}

/// What:
///  Run one whole removal over a scene,
///  with the force count the arm states.
/// Why:
///  Every arm differs in the pool's answer or the count,
///  so the call itself is one place.
///
///  In TS you'd write (pseudocode):
/// ```ts
/// const done = runTheScene(scene, 2);
/// ```
fn run_the_scene(
    the: &AScene,
    force: RemovalForce,
) -> Result<TheRemovalDone, RemovalStop> {
    let staging: AStagingFolderAControlAnswers = AStagingFolderAControlAnswers::making_nothing();
    let unmount: ADoneUnmount = ADoneUnmount {
        clone_guid: the.the_pools_guid,
    };
    let holders: ScriptedHolders = ScriptedHolders::always(a_clear_scan());
    let settle: ScriptedSettle = ScriptedSettle::succeeding();
    return complete_with(
        &TheCompletion {
            fixture: &the.fixture,
            pool: &the.pool,
            check: &the.probe,
            probe: &the.probe,
            device: &the.device,
            head: &the.head,
            holders: &holders,
            settle: &settle,
            cancelling: None,
            budget: the_budget(),
        },
        NOW,
        &staging,
        &unmount,
        force,
    );
}

///  Whether the scene's device was asked for one name of the checkout.
fn asked_for(
    the: &AScene,
    name: &str,
) -> bool {
    return the
        .device
        .when
        .borrow()
        .iter()
        .any(|(asked, _)| return asked == name);
}

/// What:
///  Two forces over a reused name ask for the snapshot the live clone's `origin` property named,
///  after the clone's head went,
///  by that name,
///  and never for the snapshot the add's record holds.
/// Why:
///  The owner answered on 2026-11-28 that the removal destroys the snapshot the clone's origin property named,
///  and a reused name is the case where the record's own name is about another object,
///  so an act that read the record would destroy a snapshot nothing here owns.
#[test]
fn two_forces_destroy_the_snapshot_the_live_clones_origin_named() {
    let the: AScene = a_scene_over_a_reused_name(
        "the-live-origins-snapshot",
        TheLiveOrigin::free(),
        TheOriginsDataset::the_checkout(),
    );
    let live: String = the_live_full_name(&TheOriginsDataset::the_checkout());
    let done: TheRemovalDone = run_the_scene(&the, RemovalForce::of_count(2))
        .expect("two forces over a reused name reach the destroy");
    let said: String = done.text();
    assert_eq!(done.head, HeadWord::Gone, "the clone's head went: {said}");
    assert!(
        said.contains(format!("the origin cleanup destroyed the snapshot `{live}`").as_str()),
        "the report names the snapshot it destroyed: {said}"
    );
    assert!(
        done.records.plan_removed,
        "the removal's own records went, so it ended as a removal of the slot: {said}"
    );
    let asked: Vec<(String, bool)> = the.device.when.borrow().clone();
    assert_eq!(
        asked.len(),
        3,
        "the batch's two names and the origin snapshot's one, and nothing else: {asked:?}"
    );
    assert_eq!(
        asked
            .iter()
            .map(|(name, _)| return name.clone())
            .collect::<Vec<String>>(),
        vec![
            format!("{CLONE}@{SANOID_SNAPSHOT}"),
            format!("{CLONE}@{OWN_SNAPSHOT}"),
            live.clone(),
        ],
        "the clone's own names go first and the origin's one after them: {asked:?}"
    );
    assert!(
        asked[..2]
            .iter()
            .all(|(_, head_had_gone)| return !head_had_gone),
        "the clone's own names went before its head: {asked:?}"
    );
    assert!(
        asked[2].1,
        "the origin snapshot was asked for only after the clone's head went: {asked:?}"
    );
    assert!(
        !asked_for(&the, the_origin_full_name().as_str()),
        "the snapshot the add's record holds was never asked for: {asked:?}"
    );
}

/// What:
///  The sentence `SPEC.md` quotes for a snapshot another clone is still made from is the one this code prints.
/// Why:
///  The record quoted the design's words and not the code's,
///  so a person read a line no warning prints (the alpha.56 read's L3).
///  The comparison reads the SPEC's own text,
///  so a change to either side fails here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const printed = lineOfASnapshotThisRunLeft(theName, 'dependency', theCount(7));
/// expect(theQuoteOfSpec()).toBe(printed);
/// ```
#[test]
fn the_sentence_the_spec_quotes_is_the_one_this_code_prints() {
    // The two parts the caller states, and the SPEC writes as its own placeholders.
    const THE_NAME: &str = "zpcachyos/nosnap/checkout@git-worktree-clone-origin-0011223344556677";
    const THE_COUNT: u64 = 7;
    let printed: String = line_of_a_snapshot_this_run_left(
        THE_NAME,
        BlockReason::Dependency,
        crate::removing_a_worktree_clone_and_settling_what_it_leaves::reading_and_writing_the_record_of_an_owed_snapshot_cleanup::origin_cleanup_words::the_count_that_pins_it(
            THE_COUNT,
        )
        .as_str(),
    );
    let quoted: String = the_quote_of_the_pinned_snapshot();
    let filled: String = quoted
        .replace("<the snapshot>", THE_NAME)
        .replace("<the count>", THE_COUNT.to_string().as_str());
    assert_eq!(
        one_line(filled.as_str()),
        one_line(printed.as_str()),
        "the SPEC quotes the sentence this code prints, and the quotation is the code's own"
    );
}

/// What:
///  The quotation of the pinned snapshot's sentence,
///  as `SPEC.md` holds it.
/// Why:
///  The record's lines are broken at their semantic boundaries,
///  so the quotation is read between its own quotation marks and joined into one line before it is compared.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const quote = spec.slice(spec.indexOf(opens) + 1, spec.indexOf('"', spec.indexOf(opens) + 1));
/// ```
fn the_quote_of_the_pinned_snapshot() -> String {
    // The first line of the quotation, which is what finds it in the record: it holds the placeholder's own spelling.
    const THE_QUOTATION_OPENS: &str = "\"the snapshot `<the snapshot>` the destroyed clone's origin property named is still there:";
    let spec: &str = include_str!("../../../SPEC.md");
    let opens: usize = spec
        .find(THE_QUOTATION_OPENS)
        .expect("SPEC.md quotes the sentence of a snapshot another clone pins");
    let rest: &str = &spec[opens + THE_QUOTATION_OPENS.len()..];
    let closes: usize =
        opens + THE_QUOTATION_OPENS.len() + rest.find('"').expect("the quotation is closed");
    // The quotation marks are the record's, and the sentence is what stands between them.
    return String::from(&spec[opens + 1..closes]);
}

/// What:
///  A snapshot another clone still depends on is not asked for,
///  and the report names it and what pins it.
/// Why:
///  The owner's answer destroys the snapshot only "when no other clone depends on it",
///  so this arm is the one that decides the act does nothing here,
///  and a person has to read which snapshot stands and what keeps it.
#[test]
fn another_clones_dependence_keeps_the_snapshot_and_the_report_names_it() {
    let the: AScene = a_scene_over_a_reused_name(
        "a-dependant-clone",
        TheLiveOrigin {
            clones: 1,
            ..TheLiveOrigin::free()
        },
        TheOriginsDataset::the_checkout(),
    );
    let live: String = the_live_full_name(&TheOriginsDataset::the_checkout());
    let done: TheRemovalDone = run_the_scene(&the, RemovalForce::of_count(2))
        .expect("two forces reach the destroy even when the origin snapshot stays");
    let said: String = done.text();
    assert!(
        !asked_for(&the, live.as_str()),
        "the snapshot another clone depends on was not asked for: {:?}",
        the.device.when.borrow()
    );
    assert!(
        said.contains(format!("the snapshot `{live}`").as_str())
            && said.contains("is still there")
            && said.contains("it is still pinned")
            && said.contains("1 other clone(s) are made from it"),
        "the report names the snapshot and what pins it: {said}"
    );
    assert_eq!(
        done.head,
        HeadWord::Gone,
        "the clone itself still went: {said}"
    );
    assert!(
        done.records.plan_removed,
        "the removal ended as a removal of the slot: {said}"
    );
}

/// What:
///  A request the pool refuses leaves the snapshot standing,
///  names the refusal,
///  and the removal still ends as a removal of the slot.
/// Why:
///  The owner's answer is about a snapshot nothing keeps,
///  and a pool that refuses it is the last of the three states the answer does not ask the removal to stop for:
///  the clone,
///  its own snapshots and the registration still go.
#[test]
fn a_refused_request_leaves_the_snapshot_and_the_slot_is_still_removed() {
    let mut the: AScene = a_scene_over_a_reused_name(
        "a-refused-request",
        TheLiveOrigin::free(),
        TheOriginsDataset::the_checkout(),
    );
    let live: String = the_live_full_name(&TheOriginsDataset::the_checkout());
    the.device.inner.refuses = vec![live.clone()];
    let done: TheRemovalDone = run_the_scene(&the, RemovalForce::of_count(2))
        .expect("a refused origin destroy still ends as a removal of the slot");
    let said: String = done.text();
    assert!(
        asked_for(&the, live.as_str()),
        "the request was sent: {:?}",
        the.device.when.borrow()
    );
    assert!(
        said.contains(format!("the snapshot `{live}`").as_str())
            && said.contains("the pool refused the request"),
        "the report names the snapshot and the pool's refusal: {said}"
    );
    assert_eq!(done.head, HeadWord::Gone, "the clone went: {said}");
    assert!(
        done.records.plan_removed,
        "the removal ended as a removal of the slot: {said}"
    );
}

/// What:
///  A clone whose `origin` is a snapshot of another dataset of the pool loses that snapshot too,
///  and the report names it as destroyed.
/// Why:
///  The owner answered on 2026-11-28 that the removal destroys the snapshot the clone's origin property named "on whatever dataset of the pool it stands,
///  when no other clone depends on it",
///  knowing that a clone a person made by hand from a snapshot of their own loses that snapshot for good.
///  So an origin snapshot on a dataset this repository does not own is asked for like any other,
///  and the request names the pool that dataset's name fixes.
#[test]
fn an_origin_on_another_dataset_is_asked_for_and_the_report_names_it_destroyed() {
    let origins: TheOriginsDataset = TheOriginsDataset {
        name: String::from(ANOTHER_CHECKOUT_DATASET),
        guid: guid(ANOTHER_CHECKOUT_DATASET_GUID),
    };
    let live: String = the_live_full_name(&origins);
    let the: AScene =
        a_scene_over_a_reused_name("an-origin-off-the-checkout", TheLiveOrigin::free(), origins);
    let done: TheRemovalDone = run_the_scene(&the, RemovalForce::of_count(2))
        .expect("two forces destroy the clone and the snapshot its origin named");
    let said: String = done.text();
    assert!(
        asked_for(&the, live.as_str()),
        "the snapshot of another dataset was asked for: {:?}",
        the.device.when.borrow()
    );
    assert!(
        the.device
            .when
            .borrow()
            .iter()
            .filter(|(name, _)| return name == &live)
            .all(|(_, head_had_gone)| return *head_had_gone),
        "it was asked for only after the clone's head went: {:?}",
        the.device.when.borrow()
    );
    assert!(
        said.contains(format!("the origin cleanup destroyed the snapshot `{live}`").as_str()),
        "the report names the snapshot this run destroyed: {said}"
    );
    assert_eq!(
        done.head,
        HeadWord::Gone,
        "the clone itself still went: {said}"
    );
    assert!(
        done.records.plan_removed,
        "the removal ended as a removal of the slot: {said}"
    );
}

/// What:
///  One force over a reused name asks for no snapshot of the checkout,
///  which is what it did before the act was built.
/// Why:
///  One force refuses the clone itself,
///  so the origin snapshot is never reached and the refusal names the two forces a person needs.
#[test]
fn one_force_over_a_reused_name_asks_for_no_snapshot() {
    let the: AScene = a_scene_over_a_reused_name(
        "one-force-asks-nothing",
        TheLiveOrigin::free(),
        TheOriginsDataset::the_checkout(),
    );
    let stop: RemovalStop = run_the_scene(&the, RemovalForce::of_count(1))
        .expect_err("one force cannot prove the clone");
    let said: String = stop.message();
    assert!(
        said.contains(&format!(
            "`git worktree remove --force --force -- {}`",
            crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_fixtures::SLOT
        )),
        "the refusal names the two forces that pass it: {said}"
    );
    assert!(
        the.device.when.borrow().is_empty(),
        "no snapshot of the checkout was asked for: {:?}",
        the.device.when.borrow()
    );
    assert!(
        !the.head_had_gone.get(),
        "the clone's head was never destroyed"
    );
}

/// What:
///  A run with no force over a clone the pool proves cleans the record's own snapshot up,
///  which is what it did before the act was built.
/// Why:
///  The new act is about a clone nothing proved,
///  so the arm that must not change is the ordinary removal:
///  its origin cleanup destroys the snapshot the add recorded,
///  and the report's own line says so.
#[test]
fn no_force_over_a_proved_clone_destroys_the_records_own_snapshot() {
    let the: AScene = a_scene_of_a_clone_the_pool_proves("the-records-own-snapshot");
    let recorded: String = the_origin_full_name();
    let done: TheRemovalDone = run_the_scene(&the, RemovalForce::none())
        .expect("a clone the pool proves is removed without a force");
    let said: String = done.text();
    assert!(
        said.contains(format!("the origin cleanup destroyed the snapshot `{recorded}`").as_str()),
        "the report names the snapshot the record held: {said}"
    );
    let asked: Vec<String> = the
        .device
        .when
        .borrow()
        .iter()
        .map(|(name, _)| return name.clone())
        .collect();
    assert_eq!(
        asked.last().map(|name| return name.as_str()),
        Some(recorded.as_str()),
        "the last request is the record's own snapshot: {asked:?}"
    );
}
