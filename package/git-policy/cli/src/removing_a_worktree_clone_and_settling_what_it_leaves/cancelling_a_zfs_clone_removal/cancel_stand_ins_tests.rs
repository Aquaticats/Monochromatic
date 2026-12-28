//! What:
//!  The stand-ins and fixtures the cancel command's controls share:
//!  a request writer that records what it was asked to file,
//!  a staging folder that records its settlements,
//!  a slot claim that records its takes,
//!  a slot claim that rewrites the binding as it takes the claim,
//!  a pool that answers a second clone once that claim is held,
//!  a reader no control needs,
//!  one recorded binding and one plan writer,
//!  and one throwaway repository with the slot's pointer.
//! Why:
//!  The design's order is the fact the controls must prove,
//!  and a helper two controls need lives here rather than in both
//!  (`doc/how-to-write-this-packages-code-and-tests.md`,
//!  "Write less code").
//!  Every control takes its own fixture folder,
//!  so the name a helper builds is the test's own name and no two tests share one folder.
//!  Never part of the release executable.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const order: string[] = []; const request = new RecordingMountRequest(order, answer);
//! ```

use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::binding_encoding::FolderIdentity;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::registration_home::{
    binding_name,
    home_folder,
    plans_folder,
};
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::sweep_dataset_reader::{
    DatasetReader,
    ListedChild,
    ReadFailure,
};
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::clone_mount_intent::{
    MountIntent,
    MountOperation,
    intent_text,
};
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::clone_mount_property_names::DESIRED_STATE_PROPERTY;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::clone_mount_receipt::ReceiptOutcome;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::dataset_guid::DatasetGuid;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::request_nonce::RequestNonce;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::cancelling_a_zfs_clone_removal::cancel_refusal::CancelRefusal;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::cancelling_a_zfs_clone_removal::the_removal_claim::{
    HeldClaim,
    TheRemovalClaim,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::cancelling_a_zfs_clone_removal::the_reversing_request::{
    MountAnswer,
    MountIdentity,
    TheMountRequest,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::cancelling_a_zfs_clone_removal::the_staged_state::{
    StagedSettlement,
    TheStagedFolder,
};
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::slot_state_mounts::CloneMount;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::cancelling_a_zfs_clone_removal::the_slot_mount::TheSlotMount;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::plan_record::DestructionPlan;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_fixtures::{
    CLONE,
    CLONE_CREATETXG,
    CLONE_GUID,
    ORIGIN_SNAPSHOT,
    RemovalFixture,
    SLOT,
    ScriptedPool,
    guid,
    the_stats,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_identities::RecordedBinding;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_inventory::LiveObject;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_reads::RemovalPoolReads;
use monochromatic_zfs_request_to_openzfs_kernel_device::{
    DatasetIdentity,
    NvList,
};
use std::cell::{
    Cell,
    RefCell,
};
use std::path::{
    Path,
    PathBuf,
};
use std::rc::Rc;

/// What one seam was asked for,
/// in the order the callers asked.
pub type TheOrder = Rc<RefCell<Vec<String>>>;

/// The nonce the controls' clone carries.
pub const THE_NONCE: &str = "3f2a0000000000000000000003f2a000";

/// One fresh order.
pub fn an_order() -> TheOrder {
    return Rc::new(RefCell::new(Vec::new()));
}

/// One order's steps,
/// as the control reads them.
pub fn steps(order: &TheOrder) -> Vec<String> {
    return order.borrow().clone();
}

/// A nonce of the shape a request needs.
pub fn a_nonce() -> RequestNonce {
    return RequestNonce::parse(THE_NONCE).expect("a nonce");
}

/// One folder identity,
/// written from its own grammar so a control needs no folder to answer it.
pub fn an_identity() -> FolderIdentity {
    return FolderIdentity::decode("2:3:4").expect("the grammar reads one identity");
}

/// One add's recorded identities,
/// over the removal fixtures' own sample values.
pub fn a_recorded_binding() -> RecordedBinding {
    return RecordedBinding {
        slot: String::from(SLOT),
        slot_path: PathBuf::from("/fixture/repo/.claude/worktrees/fix-flaky-test"),
        pool: String::from("tank"),
        pool_guid: guid(1_234_567_890_123_456_789),
        clone_dataset: String::from(CLONE),
        clone_guid: guid(CLONE_GUID),
        clone_createtxg: CLONE_CREATETXG,
        origin_dataset: String::from("tank/mono-checkout"),
        origin_dataset_guid: guid(4_815_162_342_109_876_543),
        origin_snapshot: String::from(ORIGIN_SNAPSHOT),
        origin_snapshot_guid: guid(11_050_373_805_378_911_967),
        origin_snapshot_createtxg: 15,
        registration_id: Vec::from(SLOT.as_bytes()),
        registration_identity: an_identity(),
    };
}

/// What:
///  One plan written where the removal writes one.
/// Why:
///  The plan's folder is the common directory's own `0700` folder,
///  and a control that made it any other way would test the reader's folder check.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const path = aPlanThatStands(common, plan);
/// ```
pub fn a_plan_that_stands(
    common: &Path,
    plan: &DestructionPlan,
) -> PathBuf {
    let folder: PathBuf = plans_folder(common);
    crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::a_record_or_folder_the_account_alone_may_read_and_write::create_private_directory_all(folder.as_path())
        .expect("the plan folder");
    let path: PathBuf = folder.join(plan.facts.clone_guid.file_name());
    std::fs::write(path.as_path(), plan.encode().expect("the plan encodes"))
        .expect("the plan file");
    return path;
}

/// What:
///  One throwaway repository with the removal's records and a `.git` pointer naming its own registration.
/// Why:
///  The proof reads a real binding and a real pointer,
///  and the checkout the pointer is proved against is the fixture's own,
///  so a control changes one record and nothing else.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const [fixture, checkout] = aRepositoryWithItsPointer('a-control');
/// ```
pub fn a_repository_with_its_pointer(name: &str) -> (RemovalFixture, PathBuf) {
    let fixture: RemovalFixture = RemovalFixture::healthy(name);
    let checkout: PathBuf = fixture
        .common_dir
        .parent()
        .expect("the common directory is inside the checkout")
        .to_path_buf();
    let registration: PathBuf = checkout.join(".git").join("worktrees").join(SLOT);
    std::fs::write(
        fixture.slot_path.join(".git").as_path(),
        format!("gitdir: {}\n", registration.display()),
    )
    .expect("the slot's pointer");
    return (fixture, checkout);
}

/// What:
///  One clone's own request in the shape the kernel's reply carries it:
///  the property name mapped to a nested list with `value` and `source`.
/// Why:
///  The reader judges exactly this shape,
///  and a bare value would be a reply the kernel never sends;
///  the source is the dataset's own name,
///  which is what a local value's source is.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const properties = (intent) => new NvList([[DESIRED_STATE_PROPERTY, { value: intentText(...), source: 'tank/wt/fix-flaky-test' }]]);
/// ```
pub fn an_intent_property(intent: &MountIntent) -> NvList {
    let mut inner: NvList = NvList::new();
    inner.add_str(
        "value",
        intent_text(intent.operation, &intent.nonce).as_str(),
    );
    inner.add_str("source", CLONE);
    let mut properties: NvList = NvList::new();
    properties.add_nvlist(DESIRED_STATE_PROPERTY, inner);
    return properties;
}

/// One clone's own request as the pool's reply.
pub fn a_pool_carrying(
    fixture: &RemovalFixture,
    operation: MountOperation,
) -> ScriptedPool {
    let intent: MountIntent = MountIntent {
        operation,
        nonce: a_nonce(),
    };
    return fixture.healthy_pool().with(
        CLONE,
        DatasetIdentity {
            stats: the_stats(CLONE_GUID, false, CLONE_CREATETXG, 0, ORIGIN_SNAPSHOT),
            properties: an_intent_property(&intent),
        },
    );
}

/// What:
///  One handler answer about this fixture's clone,
///  put back at the slot it was given and observed under one mount number.
/// Why:
///  The answer's fields are what the request's verification reads,
///  and every control wants the same answer with its own mount number and slot.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const answer = anWholeAnswer(slotPath, 11);
/// ```
pub fn an_whole_answer(
    slot_path: &Path,
    mount_id: u64,
) -> MountAnswer {
    return MountAnswer {
        dataset: guid(CLONE_GUID),
        operation: MountOperation::Mount,
        nonce: a_nonce(),
        outcome: ReceiptOutcome::Done,
        mount: Some(MountIdentity {
            mount_id,
            source: String::from(CLONE),
            canonical_path: slot_path.display().to_string(),
        }),
        failed_step: None,
        errno: None,
    };
}

/// What:
///  A mount table that answers the same state on every read.
/// Why:
///  No control on a person's machine may read that machine's mounts,
///  and a control names the one state the command's decision rests on.
///
pub struct AScriptedMount {
    /// The state every read answers.
    pub state: CloneMount,
}

impl TheSlotMount for AScriptedMount {
    fn where_the_clone_stands(
        &self,
        _clone_dataset: &str,
        _slot_path: &Path,
    ) -> CloneMount {
        return self.state.clone();
    }
}

/// A mount table whose clone always stands at its slot.
pub struct ATableAtItsSlot;

impl TheSlotMount for ATableAtItsSlot {
    fn where_the_clone_stands(
        &self,
        _clone_dataset: &str,
        _slot_path: &Path,
    ) -> CloneMount {
        return CloneMount::AtItsSlot;
    }
}

/// The one mount table of a proof that reads no machine's mounts.
pub static AT_ITS_SLOT: ATableAtItsSlot = ATableAtItsSlot;

/// What:
///  A reader the records' proof never needs,
///  which answers every read with a refusal a control's failure names.
/// Why:
///  A control that reached it would otherwise read a machine's pool,
///  and the refusal says which read surprised the control.
pub struct NeverRead;

impl DatasetReader for NeverRead {
    fn identity(
        &self,
        dataset: &str,
    ) -> Result<DatasetIdentity, ReadFailure> {
        return Err(ReadFailure {
            said: format!("the control does not read `{dataset}`"),
            errno: None,
        });
    }

    fn next_child(
        &self,
        _parent: &str,
        _cursor: u64,
    ) -> Result<Option<ListedChild>, String> {
        return Err(String::from("the control does not walk the parent"));
    }
}

/// What:
///  A request writer that records the intent it was handed and answers with a scripted value.
/// Why:
///  The control must prove the writer sent a `mount` under a fresh nonce and nothing else,
///  and a refusal must leave the steps after it undone.
pub struct RecordingMountRequest {
    /// The order every seam appends to.
    pub order: TheOrder,
    /// The answer the handler gives,
    /// or the refusal it returns instead.
    pub answer: Result<MountAnswer, CancelRefusal>,
}

impl TheMountRequest for RecordingMountRequest {
    fn request_the_mount(
        &self,
        intent: &MountIntent,
    ) -> Result<MountAnswer, CancelRefusal> {
        self.order.borrow_mut().push(format!(
            "request:{}:{}",
            intent.operation.word(),
            intent.nonce.as_str()
        ));
        return match &self.answer {
            // A handler answers under the request's own nonce, so the stand-in does too.
            Ok(answer) => Ok(MountAnswer {
                nonce: intent.nonce.clone(),
                ..answer.clone()
            }),
            Err(refusal) => Err(refusal.clone()),
        };
    }
}

/// What:
///  A staging folder that records its settlement and answers with a scripted one.
/// Why:
///  The control proves the settlement happens after the answer,
///  and that a retained folder is the state the command refuses on.
pub struct ScriptedStaged {
    /// The order every seam appends to.
    pub order: TheOrder,
    /// What the settlement is.
    pub settlement: StagedSettlement,
}

impl TheStagedFolder for ScriptedStaged {
    fn settle(
        &self,
        _clone_guid: DatasetGuid,
    ) -> StagedSettlement {
        self.order.borrow_mut().push(String::from("staged"));
        return self.settlement.clone();
    }
}

/// What:
///  A slot claim that records its take and answers with a scripted one.
/// Why:
///  A caller's mistake must leave the claim untouched,
///  and a live command must refuse before anything is read.
pub struct ScriptedClaim {
    /// The order every seam appends to.
    pub order: TheOrder,
    /// The refusal the take returns,
    /// or nothing when the claim is held.
    pub refusal: Option<CancelRefusal>,
}

impl TheRemovalClaim for ScriptedClaim {
    fn take(
        &self,
        slot: &str,
    ) -> Result<HeldClaim, CancelRefusal> {
        self.order.borrow_mut().push(format!("claim:{slot}"));
        return match &self.refusal {
            Some(refusal) => Err(refusal.clone()),
            None => Ok(HeldClaim::AControl),
        };
    }
}

/// What:
///  A slot claim that rewrites one slot's binding record as it is taken,
///  which is a record rewritten between the two proofs the command makes.
/// Why:
///  The command proves the records before the claim and again under it,
///  and the GUID it claimed by is the first proof's,
///  so a rewrite in between is the one state the second proof's comparison exists for.
///  A control can reach it no other way:
///  every deciding read happens under the claim.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const claim = { take: (slot) => { writeFileSync(binding, rewritten); switched.value = true; return { kind: 'a-control' }; } };
/// ```
pub struct RewritingClaim {
    /// The order every seam appends to.
    pub order: TheOrder,
    /// The binding file the take rewrites.
    pub binding_path: PathBuf,
    /// The lines the file holds once the claim is taken.
    pub lines: Vec<String>,
    /// Whether the rewrite has happened,
    /// which is what the pool's own change follows.
    pub switched: Rc<Cell<bool>>,
}

impl TheRemovalClaim for RewritingClaim {
    fn take(
        &self,
        slot: &str,
    ) -> Result<HeldClaim, CancelRefusal> {
        self.order.borrow_mut().push(format!("claim:{slot}"));
        let mut text: String = String::new();
        for line in &self.lines {
            text.push_str(line.as_str());
            text.push('\n');
        }
        std::fs::write(self.binding_path.as_path(), text).expect("the rewritten binding");
        self.switched.set(true);
        return Ok(HeldClaim::AControl);
    }
}

/// What:
///  The pool that answers one clone before a rewrite and another one after it,
///  which is what a second act at the same slot leaves.
/// Why:
///  The command proves the live clone's GUID against the binding's twice,
///  so a rewrite that the pool did not follow would refuse at the live read
///  instead of at the comparison the control is about.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const pool = { identity: (name) => (switched.value ? after : before).identity(name) };
/// ```
pub struct TwoClones<'a> {
    /// The pool the reads answer from before the rewrite.
    pub before: &'a ScriptedPool,
    /// The pool the reads answer from once the binding names another clone.
    pub after: &'a ScriptedPool,
    /// Whether the rewrite has happened.
    pub switched: Rc<Cell<bool>>,
}

impl RemovalPoolReads for TwoClones<'_> {
    fn pool_guid(
        &self,
        pool: &str,
    ) -> Result<DatasetGuid, String> {
        return match self.switched.get() {
            true => self.after.pool_guid(pool),
            false => self.before.pool_guid(pool),
        };
    }

    fn identity(
        &self,
        name: &str,
    ) -> Result<DatasetIdentity, String> {
        return match self.switched.get() {
            true => self.after.identity(name),
            false => self.before.identity(name),
        };
    }

    fn snapshots_of(
        &self,
        dataset: &str,
        dataset_guid: DatasetGuid,
    ) -> Result<Vec<LiveObject>, String> {
        return match self.switched.get() {
            true => self.after.snapshots_of(dataset, dataset_guid),
            false => self.before.snapshots_of(dataset, dataset_guid),
        };
    }

    fn bookmarks_of(
        &self,
        dataset: &str,
        dataset_guid: DatasetGuid,
    ) -> Result<Vec<LiveObject>, String> {
        return match self.switched.get() {
            true => self.after.bookmarks_of(dataset, dataset_guid),
            false => self.before.bookmarks_of(dataset, dataset_guid),
        };
    }
}

/// What:
///  One slot's binding lines,
///  with the clone GUID line naming the value the control gives,
///  which is a record rewritten to another clone.
/// Why:
///  The binding is the record the two proofs read,
///  and every other line stays as the add wrote it,
///  so the rewrite changes the one field the comparison reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const lines = readFileSync(binding, 'utf8').split('\n').map((line) => line.startsWith('cloneGuid=') ? `cloneGuid=${other}` : line);
/// ```
pub fn the_binding_naming_another_clone(
    common: &Path,
    slot: &str,
    clone_guid: u64,
) -> Vec<String> {
    let path: PathBuf = home_folder(common).join(binding_name(slot));
    let text: String = std::fs::read_to_string(path.as_path()).expect("the fixture's binding");
    let renamed: String = format!("cloneGuid={}", guid(clone_guid).file_name());
    return text
        .lines()
        .map(|line| {
            return match line.starts_with("cloneGuid=") {
                true => renamed.clone(),
                false => String::from(line),
            };
        })
        .collect();
}
