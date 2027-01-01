//! What:
//!  Controls of one whole run:
//!  a clone that refused does not stop the run,
//!  a listing that stopped says where,
//!  the counts and lines are the run's own,
//!  and an identity returned with a name saves a second read.
//! Why:
//!  One malformed clone must not leave every later clone unmounted,
//!  a run that stopped mid-listing must not read as a finished one,
//!  and a read the listing already made must not be made twice.
//!  The fixtures belong to root inside a user namespace.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! if (!inARootNamespace(...)) return;
//! const run = sweep(context); expect(run.attached()).toBe(1);
//! ```

use super::{
    SweepRun,
    sweep,
};
#[cfg(target_os = "linux")]
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::root_namespace_test_support::in_a_root_namespace;
use crate::making_and_mounting_a_worktree_clone::attaching_a_zfs_clone_folder::{
    CloneFolderIdentity,
    publish_parent_identity_under_root_control,
};
use crate::making_and_mounting_a_worktree_clone::attaching_a_zfs_clone_folder::{
    MountIdentity,
    SlotIdentityStore,
};
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::per_slot_root_claim::SlotClaimDirectory;
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::sweep_attach_step_answers::{
    AttachRequest,
    AttachStepOutcome,
};
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::sweep_attach_step_calls::CloneAttachStep;
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::sweep_dataset_facts::{
    DEVICES_PROPERTY,
    DMU_OBJECT_SET_FILESYSTEM,
    ENCRYPTION_PROPERTY,
    ENCRYPTION_ROOT_PROPERTY,
    KEY_STATUS_PROPERTY,
    MOUNTPOINT_PROPERTY,
    SETUID_PROPERTY,
};
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::sweep_dataset_reader::ReadFailure;
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::sweep_dataset_reader::{
    DatasetReader,
    ListedChild,
};
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::sweep_turn_context_and_outcome::{
    CloneOutcome,
    SweepContext,
};
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::{
    DESIRED_STATE_PROPERTY,
    MOUNT_WORD,
    ReceiptsFolder,
};
use monochromatic_zfs_request_to_openzfs_kernel_device::{
    DatasetIdentity,
    DmuObjsetStats,
    NvList,
};
use std::cell::{
    Cell,
    RefCell,
};
use std::os::unix::fs::PermissionsExt;
use std::path::{
    Path,
    PathBuf,
};

/// The variable the inner half of a control sets.
const INSIDE: &str = "CLI_GIT_ZFS_SWEEP_RUN_ROOT";

/// The pinned clone parent.
const PARENT: &str = "zpcachyos/nosnap/clones";

/// The checkout dataset a clone's origin is a snapshot of.
const CHECKOUT_DATASET: &str = "zpcachyos/nosnap/checkout";

/// The child that asks for its mount.
const MOUNTING: &str = "zpcachyos/nosnap/clones/mounting";

/// The child that asks for nothing.
const QUIET: &str = "zpcachyos/nosnap/clones/quiet";

/// The child whose intent is malformed.
const MALFORMED: &str = "zpcachyos/nosnap/clones/malformed";

/// The nonce the mounting child asks under.
const NONCE: &str = "fedcba9876543210fedcba9876543210";

/// The boot the receipts name.
const BOOT: &str = "00000000-0000-4000-8000-000000000000";

/// The time every receipt carries.
const TIME: &str = "2026-11-21T20:00:00-05:00";

/// One property as OpenZFS writes it.
fn pair_number(
    value: u64,
    source: &str,
) -> NvList {
    let mut pair: NvList = NvList::new();
    pair.add_u64("value", value);
    pair.add_str("source", source);
    return pair;
}

/// One text property in the same shape.
fn pair_text(
    value: &str,
    source: &str,
) -> NvList {
    let mut pair: NvList = NvList::new();
    pair.add_str("value", value);
    pair.add_str("source", source);
    return pair;
}

/// The reply one managed clone answers with,
/// whose intent is local to `name` when one is given.
fn reply(
    name: &str,
    intent: Option<&str>,
) -> NvList {
    let mut reply: NvList = NvList::new();
    reply.add_nvlist(MOUNTPOINT_PROPERTY, pair_text("legacy", PARENT));
    reply.add_nvlist(SETUID_PROPERTY, pair_number(0, PARENT));
    reply.add_nvlist(DEVICES_PROPERTY, pair_number(0, PARENT));
    reply.add_nvlist(ENCRYPTION_PROPERTY, pair_number(0, PARENT));
    reply.add_nvlist(ENCRYPTION_ROOT_PROPERTY, pair_text("zpcachyos", PARENT));
    reply.add_nvlist(KEY_STATUS_PROPERTY, pair_number(0, PARENT));
    if let Some(value) = intent {
        reply.add_nvlist(DESIRED_STATE_PROPERTY, pair_text(value, name));
    }
    return reply;
}

/// The statistics of one child,
/// whose origin is a snapshot of the parent.
fn stats(guid: u64) -> DmuObjsetStats {
    let origin: String = format!("{CHECKOUT_DATASET}@git-worktree-clone-origin-00112233445566");
    let mut bytes: [u8; 256] = [0; 256];
    bytes[..origin.len()].copy_from_slice(origin.as_bytes());
    return DmuObjsetStats {
        dds_num_clones: 0,
        dds_creation_txg: 9,
        dds_guid: guid,
        dds_type: DMU_OBJECT_SET_FILESYSTEM,
        dds_is_snapshot: 0,
        dds_inconsistent: 0,
        dds_redacted: 0,
        dds_origin: bytes,
        dds_flags: 0,
    };
}

/// A pool holding the children one listing gives,
/// with an optional stop at one cursor,
/// and a note of every dataset it was asked to identify.
struct ScriptedPool {
    /// The children the listing gives.
    children: Vec<String>,
    /// The replies by child.
    replies: Vec<(String, DmuObjsetStats, NvList)>,
    /// The identity of each child the listing gives one with,
    /// by child:
    /// a child absent here is listed without an observation,
    /// which is what a reader that fills none answers.
    observations: Vec<(String, DmuObjsetStats, NvList)>,
    /// The cursor the listing refuses at,
    /// or nothing.
    fail_at: Option<u64>,
    /// Every dataset the reader was asked to identify,
    /// in the order it was asked.
    identity_asks: RefCell<Vec<String>>,
}

impl ScriptedPool {
    /// How many times the pool was asked to identify `dataset`.
    fn identity_asks_for(
        &self,
        dataset: &str,
    ) -> usize {
        return self
            .identity_asks
            .borrow()
            .iter()
            .filter(|asked| return asked.as_str() == dataset)
            .count();
    }
}

impl DatasetReader for ScriptedPool {
    fn identity(
        &self,
        dataset: &str,
    ) -> Result<DatasetIdentity, ReadFailure> {
        self.identity_asks.borrow_mut().push(String::from(dataset));
        let Some((_name, stats, properties)) = self
            .replies
            .iter()
            .find(|(name, _, _)| return name == dataset)
        else {
            return Err(ReadFailure::at(format!(
                "this scripted pool holds no `{dataset}`"
            )));
        };
        return Ok(DatasetIdentity {
            stats: *stats,
            properties: properties.clone(),
        });
    }

    fn next_child(
        &self,
        _parent: &str,
        cursor: u64,
    ) -> Result<Option<ListedChild>, String> {
        if self.fail_at == Some(cursor) {
            return Err(String::from("the device answered EIO"));
        }
        let index: usize = usize::try_from(cursor).unwrap_or(usize::MAX);
        let Some(name) = self.children.get(index) else {
            return Ok(None);
        };
        let observation: Option<DatasetIdentity> = self
            .observations
            .iter()
            .find(|(child, _, _)| return child == name)
            .map(|(_child, stats, properties)| {
                return DatasetIdentity {
                    stats: *stats,
                    properties: properties.clone(),
                };
            });
        return Ok(Some(ListedChild {
            name: name.clone(),
            cursor: cursor + 1,
            identity: observation,
        }));
    }
}

/// An attach step that says the mount landed at the slot.
struct MountingAttach {
    /// How many times it was asked.
    asked: Cell<usize>,
}

impl CloneAttachStep for MountingAttach {
    fn attach(
        &self,
        request: &AttachRequest<'_>,
    ) -> AttachStepOutcome {
        self.asked.set(self.asked.get() + 1);
        return AttachStepOutcome::Attached {
            mount: MountIdentity {
                mount_id: 41,
                parent_mount_id: 40,
                mount_point: PathBuf::from(format!(
                    "/fixture/checkout/.claude/worktrees/{}",
                    request.slot
                )),
                source: String::from(request.clone),
                file_system_type: String::from("zfs"),
                device: 57,
                inode: 1_337,
                observed_path: PathBuf::from(format!(
                    "/fixture/checkout/.claude/worktrees/{}",
                    request.slot
                )),
            },
        };
    }
}

/// What one run's first attach answers:
/// nothing,
/// because this control proves the run's counts and its lines.
struct SilentFirstAttach;

impl crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::sweep_first_attach::FirstAttachRecorder
    for SilentFirstAttach
{
    fn claim(&self) -> Option<crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_start_probe::first_attach_record::FirstAttachClaim>{
        return None;
    }

    fn record(
        &self,
        _claim: &crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_start_probe::first_attach_record::FirstAttachClaim,
        _outcome: &crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_start_probe::first_attach_record_text::FirstAttachOutcome,
    ) {
    }
}

/// What the canonical slot holds before an attach:
/// nothing,
/// because each slot in this fixture is unmounted.
struct NoStandingMount;

impl crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::sweep_standing_mounts::StandingMounts
    for NoStandingMount
{
    fn standing_mount_of(
        &self,
        _request: &crate::making_and_mounting_a_worktree_clone::attaching_a_zfs_clone_folder::LookAgainAtSlotRequest<'_>,
        _clone: &str,
    ) -> Option<MountIdentity> {
        return None;
    }
}

/// One fixture:
/// a checkout with three slots and a root-owned store.
struct Fixture {
    /// The checkout.
    checkout: PathBuf,
    /// The store.
    store: PathBuf,
    /// The claims folder.
    claims: PathBuf,
    /// The receipts folder.
    receipts: PathBuf,
}

impl Fixture {
    /// Build the fixture under this run's own temporary root.
    fn build(name: &str) -> Self {
        let root: PathBuf =
            monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture(format!("sweep-run-{name}").as_str());
        let checkout: PathBuf = root.join("checkout");
        let parent: PathBuf = checkout.join(".claude").join("worktrees");
        for slot in ["mounting", "quiet", "malformed"] {
            std::fs::create_dir_all(parent.join(slot)).expect("the slot folder is made");
            let pointer: String = format!(
                "gitdir: {}\n",
                checkout.join(".git").join("worktrees").join(slot).display()
            );
            std::fs::write(parent.join(slot).join(".git"), pointer)
                .expect("the slot's Git pointer is written");
        }
        let store: PathBuf = root.join("store");
        std::fs::create_dir(store.as_path()).expect("the store folder is made");
        std::fs::set_permissions(store.as_path(), std::fs::Permissions::from_mode(0o755))
            .expect("the store is root's");
        let identity: CloneFolderIdentity = CloneFolderIdentity::capture(
            &std::fs::File::open(parent.as_path()).expect("the parent opens"),
        )
        .expect("the identity reads");
        publish_parent_identity_under_root_control(store.as_path(), &identity, &identity)
            .expect("the parent record is published");
        let claims: PathBuf = root.join("claims");
        let receipts: PathBuf = root.join("receipts");
        return Fixture {
            checkout,
            store,
            claims,
            receipts,
        };
    }

    /// The context a run sweeps with.
    fn context<'a>(
        &'a self,
        pool: &'a ScriptedPool,
        attach: &'a MountingAttach,
        receipts: &'a ReceiptsFolder,
        claims: &'a SlotClaimDirectory,
    ) -> SweepContext<'a> {
        return SweepContext {
            parent_dataset: PARENT,
            checkout: self.checkout.as_path(),
            checkout_dataset: CHECKOUT_DATASET,
            store: self.store.as_path(),
            claims,
            receipts,
            boot: BOOT,
            time: &|| return String::from(TIME),
            reader: pool,
            attach,
            first_attach: &SilentFirstAttach,
            standing: &NoStandingMount,
        };
    }
}

/// The pool holding one mounting child,
/// one quiet child and one malformed child,
/// each listed without an observation of its own.
fn three_children() -> ScriptedPool {
    let intent: String = format!("v1:{NONCE}:{MOUNT_WORD}");
    return ScriptedPool {
        children: vec![
            String::from(MOUNTING),
            String::from(QUIET),
            String::from(MALFORMED),
        ],
        replies: vec![
            (
                String::from(MOUNTING),
                stats(3),
                reply(MOUNTING, Some(intent.as_str())),
            ),
            (String::from(QUIET), stats(4), reply(QUIET, None)),
            (
                String::from(MALFORMED),
                stats(5),
                reply(MALFORMED, Some("v1:nothex:mount")),
            ),
        ],
        observations: Vec::new(),
        fail_at: None,
        identity_asks: RefCell::new(Vec::new()),
    };
}

/// What:
///  Every child of the parent takes its turn,
///  a refused child does not stop the run,
///  and the counts are the run's own.
/// Why:
///  One malformed clone must not leave the clones after it unmounted,
///  and a run that stopped at the first refusal would look complete.
#[test]
fn every_child_takes_its_turn_and_a_refusal_does_not_stop_the_run() {
    if !in_a_root_namespace(
        INSIDE,
        "removing_a_worktree_clone_and_settling_what_it_leaves::running_the_root_handler_and_the_sweep_it_begins::sweep_run::tests::every_child_takes_its_turn_and_a_refusal_does_not_stop_the_run",
    ) {
        return;
    }
    let fixture: Fixture = Fixture::build("three");
    let pool: ScriptedPool = three_children();
    let attach: MountingAttach = MountingAttach {
        asked: Cell::new(0),
    };
    let receipts: ReceiptsFolder = ReceiptsFolder::at(fixture.receipts.clone(), 0);
    let claims: SlotClaimDirectory = SlotClaimDirectory::at(fixture.claims.clone(), 0);
    let run: SweepRun = sweep(&fixture.context(&pool, &attach, &receipts, &claims));
    assert!(run.completed(), "the listing reached the end");
    assert_eq!(run.children, 3);
    assert_eq!(run.reached.len(), 3);
    assert_eq!(run.attached(), 1);
    assert_eq!(run.nothing_asked(), 1);
    assert_eq!(run.refused(), 1);
    assert_eq!(run.failed(), 0);
    assert_eq!(run.held(), 0);
    assert_eq!(
        attach.asked.get(),
        1,
        "only the child that asked for a mount was attached"
    );
    let summary: String = run.summary();
    assert!(summary.contains("1 attached"), "{summary}");
    assert!(summary.contains("1 refused"), "{summary}");
    assert!(summary.contains("reached the end"), "{summary}");
    assert!(
        summary.contains(&format!("of the {} children of", run.children))
            && !summary.contains("total unknown"),
        "a complete listing has a known total: {summary}"
    );
    assert!(
        run.report().contains(MALFORMED),
        "the refused child's own line is in the report: {}",
        run.report()
    );
    let store: SlotIdentityStore =
        SlotIdentityStore::open_under_root_control(fixture.store.as_path())
            .expect("the store opens");
    assert!(
        store.slot("mounting").is_ok(),
        "the attached clone's slot is recorded"
    );
    assert!(
        matches!(
            store.slot("quiet"),
            Err(crate::making_and_mounting_a_worktree_clone::attaching_a_zfs_clone_folder::StoreRefusal::NoSlotRecord { .. })
        ),
        "a clone that asked for nothing records nothing"
    );
}

/// What:
///  A listing that stopped says where it stopped,
///  keeps the clone it attached,
///  and reads as incomplete.
/// Why:
///  Clones already attached keep their mounts,
///  and a run that could not finish must not be counted as one that did.
#[test]
fn a_listing_that_stopped_says_where_and_keeps_what_it_attached() {
    if !in_a_root_namespace(
        INSIDE,
        "removing_a_worktree_clone_and_settling_what_it_leaves::running_the_root_handler_and_the_sweep_it_begins::sweep_run::tests::a_listing_that_stopped_says_where_and_keeps_what_it_attached",
    ) {
        return;
    }
    let fixture: Fixture = Fixture::build("stopped");
    let mut pool: ScriptedPool = three_children();
    pool.fail_at = Some(1);
    pool.children.truncate(1);
    let attach: MountingAttach = MountingAttach {
        asked: Cell::new(0),
    };
    let receipts: ReceiptsFolder = ReceiptsFolder::at(fixture.receipts.clone(), 0);
    let claims: SlotClaimDirectory = SlotClaimDirectory::at(fixture.claims.clone(), 0);
    let run: SweepRun = sweep(&fixture.context(&pool, &attach, &receipts, &claims));
    assert!(!run.completed(), "a listing that refused did not finish");
    assert_eq!(run.children, 1);
    assert_eq!(
        run.attached(),
        1,
        "the clone the listing did reach was attached"
    );
    let summary: String = run.summary();
    assert!(summary.contains("The listing stopped"), "{summary}");
    assert!(
        summary.contains("listed children") && summary.contains("total unknown"),
        "an interrupted listing cannot supply the parent's total: {summary}"
    );
    assert!(
        summary.contains("EIO"),
        "the stop names what the read answered: {summary}"
    );
    let _path: &Path = fixture.checkout.as_path();
}

/// The statistics and the reply the pool answers the quiet child with,
/// which are also the identity a listing of that child carries:
/// the two listings of the control below read this one child,
/// so they differ only in who answers.
fn the_quiet_childs_identity() -> (DmuObjsetStats, NvList) {
    return (stats(4), reply(QUIET, None));
}

/// One listing of the quiet child,
/// carrying that child's own identity when `observation` gives one.
fn one_quiet_child(observation: Option<(DmuObjsetStats, NvList)>) -> ScriptedPool {
    let (statistics, properties): (DmuObjsetStats, NvList) = the_quiet_childs_identity();
    let listed: Vec<(String, DmuObjsetStats, NvList)> = match observation {
        Some((listed_statistics, listed_properties)) => {
            vec![(String::from(QUIET), listed_statistics, listed_properties)]
        }
        None => Vec::new(),
    };
    return ScriptedPool {
        children: vec![String::from(QUIET)],
        replies: vec![(String::from(QUIET), statistics, properties)],
        observations: listed,
        fail_at: None,
        identity_asks: RefCell::new(Vec::new()),
    };
}

/// What one sweep of one listing of the quiet child answered,
/// and what its pool and its attach step were asked for.
struct QuietRun {
    /// The run the listing produced.
    run: SweepRun,
    /// How often the pool was asked to identify the quiet child.
    identity_asks: usize,
    /// How often the attach step was asked to attach.
    attaches: usize,
}

/// Sweep one listing of the quiet child under a fixture of its own.
fn sweep_one_quiet_child(
    fixture_name: &str,
    observation: Option<(DmuObjsetStats, NvList)>,
) -> QuietRun {
    let fixture: Fixture = Fixture::build(fixture_name);
    let pool: ScriptedPool = one_quiet_child(observation);
    let attach: MountingAttach = MountingAttach {
        asked: Cell::new(0),
    };
    let receipts: ReceiptsFolder = ReceiptsFolder::at(fixture.receipts.clone(), 0);
    let claims: SlotClaimDirectory = SlotClaimDirectory::at(fixture.claims.clone(), 0);
    let run: SweepRun = sweep(&fixture.context(&pool, &attach, &receipts, &claims));
    return QuietRun {
        run,
        identity_asks: pool.identity_asks_for(QUIET),
        attaches: attach.asked.get(),
    };
}

/// What:
///  The same child reaches the same outcome with or without a listed identity.
/// Why:
///  Without an identity the sweep must query the pool once.
///  With one it can make its first decision directly.
///  The child requests no action,
///  so the counter cannot include a claim check.
#[test]
fn a_listed_identity_answers_the_first_decision() {
    if !in_a_root_namespace(
        INSIDE,
        "removing_a_worktree_clone_and_settling_what_it_leaves::running_the_root_handler_and_the_sweep_it_begins::sweep_run::tests::a_listed_identity_answers_the_first_decision",
    ) {
        return;
    }
    // The control first: a listing that carries no observation is answered by the reader, so the count the second arm
    // reads as nothing is shown to move here.
    let unobserved: QuietRun = sweep_one_quiet_child("listed-without-an-observation", None);
    assert_eq!(
        unobserved.run.reached.len(),
        1,
        "the listing gave one child, so the run reached one"
    );
    assert!(
        matches!(
            &unobserved.run.reached[0],
            CloneOutcome::NothingAsked { .. }
        ),
        "a child that asks for nothing is answered as one: {}",
        unobserved.run.report()
    );
    assert_eq!(
        unobserved.attaches, 0,
        "a child that asks for nothing is attached for nothing"
    );
    assert_eq!(
        unobserved.identity_asks, 1,
        "a listing without an observation leaves the child's first read to the pool"
    );
    // Then the listing that carries the identity the kernel's own reply fills: the same run, one read fewer.
    let observed: QuietRun = sweep_one_quiet_child(
        "listed-with-an-observation",
        Some(the_quiet_childs_identity()),
    );
    assert_eq!(
        observed.run, unobserved.run,
        "the observation changes no answer of the run, only the read that answers it"
    );
    assert_eq!(
        observed.attaches, 0,
        "the observation attaches nothing a listing without one would not"
    );
    assert_eq!(
        observed.identity_asks, 0,
        "the listing's own observation answered the first decision, so the pool was not read for `{QUIET}`"
    );
}

/// What:
///  A clone whose slot holds a person's file is refused,
///  and a later clone in the same run still attaches.
/// Why:
///  One slot's entries belong to one clone's turn and must not stop the sweep for the other clones.
#[test]
fn a_slot_holding_foreign_entries_does_not_stop_the_run() {
    if !in_a_root_namespace(
        INSIDE,
        "removing_a_worktree_clone_and_settling_what_it_leaves::running_the_root_handler_and_the_sweep_it_begins::sweep_run::tests::a_slot_holding_foreign_entries_does_not_stop_the_run",
    ) {
        return;
    }
    const AFTER: &str = "zpcachyos/nosnap/clones/after";
    let fixture: Fixture = Fixture::build("foreign-then-good");
    let parent: PathBuf = fixture.checkout.join(".claude").join("worktrees");
    let after_slot: PathBuf = parent.join("after");
    std::fs::create_dir_all(after_slot.as_path()).expect("the later slot folder");
    std::fs::write(
        after_slot.join(".git"),
        format!(
            "gitdir: {}\n",
            fixture
                .checkout
                .join(".git")
                .join("worktrees")
                .join("after")
                .display()
        ),
    )
    .expect("the later slot's Git pointer");
    std::fs::write(parent.join("mounting").join("notes.txt"), b"my notes\n")
        .expect("the person's file in the first slot");
    let intent: String = format!("v1:{NONCE}:{MOUNT_WORD}");
    let pool: ScriptedPool = ScriptedPool {
        children: vec![String::from(MOUNTING), String::from(AFTER)],
        replies: vec![
            (
                String::from(MOUNTING),
                stats(3),
                reply(MOUNTING, Some(intent.as_str())),
            ),
            (
                String::from(AFTER),
                stats(6),
                reply(AFTER, Some(intent.as_str())),
            ),
        ],
        observations: Vec::new(),
        fail_at: None,
        identity_asks: RefCell::new(Vec::new()),
    };
    let attach: MountingAttach = MountingAttach {
        asked: Cell::new(0),
    };
    let receipts: ReceiptsFolder = ReceiptsFolder::at(fixture.receipts.clone(), 0);
    let claims: SlotClaimDirectory = SlotClaimDirectory::at(fixture.claims.clone(), 0);
    let run: SweepRun = sweep(&fixture.context(&pool, &attach, &receipts, &claims));
    assert!(run.completed(), "the listing reached the end");
    assert_eq!(run.children, 2);
    assert_eq!(
        run.attached(),
        1,
        "the later clone attached: {}",
        run.report()
    );
    assert_eq!(run.refused(), 1, "the dirty slot refused: {}", run.report());
    assert_eq!(
        attach.asked.get(),
        1,
        "only the later clone reached the mount call"
    );
    let report: String = run.report();
    assert!(
        report.contains("refused zpcachyos/nosnap/clones/mounting slot=mounting step=slot-entries"),
        "{report}"
    );
    assert!(
        report.contains("slot=mounting"),
        "the refusal names the slot: {report}"
    );
    assert!(
        report.contains("notes.txt"),
        "the refusal names the person's entry: {report}"
    );
    assert!(
        report.contains("Ways forward"),
        "the report names the way forward: {report}"
    );
    assert!(
        report.contains("attached zpcachyos/nosnap/clones/after slot=after"),
        "the later clone's line is in the report: {report}"
    );
}
