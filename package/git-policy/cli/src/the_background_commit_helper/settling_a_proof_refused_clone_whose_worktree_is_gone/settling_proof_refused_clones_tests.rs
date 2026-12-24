//! What:
//!  The controls of a proof-refused clone whose worktree is gone.
//! Why:
//!  The first control is the state issue 7259 found:
//!  a settling binding,
//!  its settle marker,
//!  a fill tree record and hourly snapshots growing.
//!  The second shows the notice reaches a person once and not once per service pass.
//!  The third shows how the code knows an hourly snapshot is the clone's own,
//!  and what it does when it cannot.

use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::settling_clone_notices::{
    settling_clone_notices,
    settling_notice_folder,
};
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::whether_the_recorded_worktree_is_gone::the_worktree_is_gone;
use super::settling_clone_pool::{
    CloneAtName,
    ListedSnapshot,
    SettlingClonePool,
    TheSettleProofRequest,
};
use super::settling_proof_refused_clone_words::the_words_name_the_recorded_guid;
use super::settling_proof_refused_clone_steps::{
    SettledCloneEnd,
    proof_refused_slots_whose_worktree_is_gone,
};
use super::settling_proof_refused_clones::settle_proof_refused_clones_with_the_worktree_gone;
use crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::add_fill_tree_store::{
    fill_tree_name,
    publish_fill_tree,
};
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::binding_record::BindingRecord;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::binding_words::{
    Phase,
    SettleReason,
};
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::fixture_zfs_binding_record::{
    common_directory_in,
    publish_under,
    record_naming,
};
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::record_publication::read_binding;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::registration_home::{
    binding_name,
    home_folder,
};
use crate::the_background_commit_helper::running_the_steps_of_one_zfs_add_one_after_another::add_proof_retry::{
    SettleNext,
    write_settle_marker,
};
use std::cell::RefCell;
/// Import the runner that waits for a command no longer than a bound.
/// What:
///     `output_of_within_bound` starts a command and answers what it printed.
/// Why:
///     A control never waits without an end.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { execFile } from 'node:child_process';
/// ```
use monochromatic_starting_and_watching_programs::starting_programs_catching_signals_and_keeping_their_output::captured_child_run_to_its_end::output_of_within_bound;
/// Import the borrowed path type.
/// What:
///     `Path` is the borrowed sibling of the owned `PathBuf`.
/// Why:
///     A helper only reads the path it is lent.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a string.
/// ```
use std::path::Path;
/// Import the removal under control,
/// the pointer's text and a folder's identity.
/// What:
///     `put_the_private_slot_folder_away` is the step under control,
///     `the_recovery_pointer` the text it expects,
///     `ObjectId` and `identity_of` a folder's identity on disk.
/// Why:
///     The control plants a folder as a proof leaves it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { putThePrivateSlotFolderAway } from './settling-proof-mounted-at-a-private-slot';
/// ```
use super::putting_the_private_proof_slot_away::put_the_private_slot_folder_away;
use crate::the_background_commit_helper::running_the_steps_of_one_zfs_add_one_after_another::add_proof_recovery_slot_cleanup::the_recovery_pointer;
use crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_identity::{
    ObjectId,
    identity_of,
};
/// Import the owned form of the operating system's text.
/// What:
///     `OsString` is the owned sibling of `OsStr`.
/// Why:
///     The settling command's parser takes its arguments as a list of these.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a string.
/// ```
use std::ffi::OsString;
/// Import the settling command's own parser,
/// record reader,
/// check and first words.
/// What:
///     `parse_settling_arguments` reads the words typed after the command,
///     `read_the_record` reads the slot's binding,
///     `confirm_the_record` compares the two,
///     and `SETTLING_COMMAND_WORDS` is the command as a person types it.
/// Why:
///     The notice prints that command,
/// so the control asks the command itself.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { parseSettlingArguments, readTheRecord, confirmTheRecord } from './settling';
/// ```
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::settling_the_records_of_a_zfs_clone::settling_request::{
    SettlingRequest,
    parse_settling_arguments,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::settling_the_records_of_a_zfs_clone::settling_record::{
    TheRecord,
    confirm_the_record,
    read_the_record,
};
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::add_state_commands::SETTLING_COMMAND_WORDS;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::dataset_guid::DatasetGuid;
/// Import the types that carry a path's exact bytes.
/// What:
///     `OsStr` is borrowed text as the operating system holds it;
///     `OsStrExt` adds its byte views on Unix,
///     and `as _` brings the methods in without a name.
/// Why:
///     A control records a path that is not UTF-8.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `Buffer` holds the bytes of a path.
/// ```
use std::ffi::OsStr;
use std::os::unix::ffi::OsStrExt as _;
use std::path::PathBuf;

/// One scripted pool answering the settle's questions without a real pool.
struct ScriptedSettlingPool {
    live: Option<CloneAtName>,
    proof: Result<(), String>,
    snapshots: Vec<ListedSnapshot>,
    /// The slot whose clone the pool refuses to destroy,
    /// if any.
    refused_clone: Option<String>,
    calls: RefCell<Vec<String>>,
}

impl ScriptedSettlingPool {
    fn calls(&self) -> Vec<String> {
        return self.calls.borrow().clone();
    }

    fn position(&self, call: &str) -> Option<usize> {
        return self.calls().iter().position(|one| return one == call);
    }
}

impl SettlingClonePool for ScriptedSettlingPool {
    fn clone_at_name(
        &self,
        name: &str,
    ) -> Result<Option<CloneAtName>, String> {
        self.calls.borrow_mut().push(format!("clone-at-name:{name}"));
        return Ok(self.live.clone());
    }

    fn prove_the_clone_holds_only_the_adds_changes(
        &self,
        request: TheSettleProofRequest<'_>,
    ) -> Result<(), String> {
        self.calls
            .borrow_mut()
            .push(format!("prove:{}", request.slot));
        return self.proof.clone();
    }

    fn listed_snapshots(
        &self,
        clone: &str,
    ) -> Result<Vec<ListedSnapshot>, String> {
        self.calls
            .borrow_mut()
            .push(format!("listed-snapshots:{clone}"));
        return Ok(self.snapshots.clone());
    }

    fn destroy_snapshots(
        &self,
        pool: &str,
        names: &[String],
    ) -> Result<(), String> {
        self.calls
            .borrow_mut()
            .push(format!("destroy-snapshots:{pool}:{}", names.join(",")));
        return Ok(());
    }

    fn destroy_clone(
        &self,
        record: &BindingRecord,
    ) -> Result<(), String> {
        self.calls
            .borrow_mut()
            .push(format!("destroy-clone:{}", record.clone_dataset));
        // `Err(...)` is the failure variant, here only for the slot a control names.
        if record.slot_name() == self.refused_clone {
            return Err(String::from("the pool refused the destroy"));
        }
        return Ok(());
    }

    fn destroy_origin_snapshot(
        &self,
        record: &BindingRecord,
    ) -> Result<(), String> {
        self.calls.borrow_mut().push(format!(
            "destroy-origin-snapshot:{}",
            record.origin_snapshot
        ));
        return Ok(());
    }
}

/// The repository a control plants records under.
struct CloneFixture {
    root: PathBuf,
    common: PathBuf,
    slot: String,
    slot_path: PathBuf,
    registration: PathBuf,
    record: BindingRecord,
}

impl CloneFixture {
    fn new(name: &str) -> CloneFixture {
        let root: PathBuf = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("target")
            .join("test-fixtures")
            .join(format!("settling-proof-refused-{name}"));
        let _old = std::fs::remove_dir_all(root.as_path());
        let common: PathBuf = common_directory_in(root.as_path());
        let slot: String = String::from("pi-port-branch-verification-for-git-6360");
        let slot_path: PathBuf = root.join("worktrees").join(slot.as_str());
        std::fs::create_dir_all(
            slot_path.parent().expect("the worktrees folder"),
        )
        .expect("the worktrees folder");
        let registration: PathBuf = common.join("worktrees").join(slot.as_str());
        let mut record: BindingRecord = record_naming(
            Phase::Settling,
            slot_path.as_path(),
            registration.as_path(),
            Some(b"gitdir: ../.git/worktrees/pi-port-branch-verification-for-git-6360\n".to_vec()),
        );
        record.settle_reason = Some(SettleReason::Proof);
        return CloneFixture {
            root,
            common,
            slot,
            slot_path,
            registration,
            record,
        };
    }

    fn plant_records(&self) {
        publish_under(
            self.common.as_path(),
            &self.record,
            self.slot.as_str(),
        );
        let home: PathBuf = home_folder(self.common.as_path());
        assert!(
            read_binding(home.as_path(), self.slot.as_str()).is_ok(),
            "the planted binding is readable by the settle"
        );
        write_settle_marker(
            home.as_path(),
            self.slot.as_str(),
            &self.record.nonce,
            SettleNext::Fallback,
            2,
            "package/ide/app/Cargo.lock differs in its modification time",
            Some("the-settled-tree-digest"),
        )
        .expect("the settle marker writes");
        publish_fill_tree(
            home.as_path(),
            self.slot.as_str(),
            &self.record.nonce,
            "the-settled-tree-digest",
        )
        .expect("the fill tree record writes");
    }

    /// Put the record,
    /// as it stands now,
    /// in place of the planted binding.
    fn plant_records_again(&self) {
        let home: PathBuf = home_folder(self.common.as_path());
        std::fs::remove_file(home.join(binding_name(self.slot.as_str())))
            .expect("the old binding is removed");
        publish_under(self.common.as_path(), &self.record, self.slot.as_str());
    }

    fn cleanup(&self) {
        let _removed: std::io::Result<()> = std::fs::remove_dir_all(self.root.as_path());
    }

    fn live_clone(&self) -> CloneAtName {
        return CloneAtName {
            guid: self.record.clone_guid.expect("the fixture records the clone GUID"),
            createtxg: self
                .record
                .clone_createtxg
                .expect("the fixture records the clone group"),
            origin: self.record.origin_snapshot.clone(),
        };
    }

    fn hourly(&self, name: &str, createtxg: u64) -> ListedSnapshot {
        return ListedSnapshot {
            name: String::from(name),
            createtxg,
        };
    }
}

/// A slot path that cannot be read is not known gone,
/// so the clone stays.
#[test]
fn a_slot_that_cannot_be_read_is_not_gone() {
    let fixture: CloneFixture = CloneFixture::new("slot-cannot-be-read");
    fixture.plant_records();
    let slot_parent: PathBuf = fixture
        .slot_path
        .parent()
        .expect("the slot parent")
        .to_path_buf();
    std::fs::remove_dir_all(slot_parent.as_path()).expect("the slot parent is removed");
    std::fs::write(slot_parent.as_path(), b"not a folder\n").expect("a file at the slot parent");
    assert!(
        !the_worktree_is_gone(&fixture.record),
        "ENOTDIR on the slot path is not absence"
    );
    assert!(
        proof_refused_slots_whose_worktree_is_gone(fixture.common.as_path())
            .expect("the slots list")
            .is_empty(),
        "the clone stays in settling"
    );
    let pool: ScriptedSettlingPool = ScriptedSettlingPool {
        live: Some(fixture.live_clone()),
        proof: Ok(()),
        snapshots: Vec::new(),
        refused_clone: None,
        calls: RefCell::new(Vec::new()),
    };
    let ends: Vec<SettledCloneEnd> =
        settle_proof_refused_clones_with_the_worktree_gone(fixture.common.as_path(), &pool)
            .expect("the settle runs");
    assert!(
        ends.is_empty(),
        "no settle runs while the slot is unreadable"
    );
    assert!(pool.calls().is_empty(), "the pool is not asked to destroy");
    fixture.cleanup();
}

/// A registration path that cannot be read is not known gone,
/// so the clone stays.
#[test]
fn a_registration_that_cannot_be_read_is_not_gone() {
    let fixture: CloneFixture = CloneFixture::new("registration-cannot-be-read");
    fixture.plant_records();
    let registration_parent: PathBuf = fixture
        .registration
        .parent()
        .expect("the registration parent")
        .to_path_buf();
    std::fs::write(
        registration_parent.as_path(),
        b"not a folder\n",
    )
    .expect("a file at the registration parent");
    assert!(
        !the_worktree_is_gone(&fixture.record),
        "ENOTDIR on the registration path is not absence"
    );
    assert!(
        proof_refused_slots_whose_worktree_is_gone(fixture.common.as_path())
            .expect("the slots list")
            .is_empty(),
        "the clone stays in settling"
    );
    let pool: ScriptedSettlingPool = ScriptedSettlingPool {
        live: Some(fixture.live_clone()),
        proof: Ok(()),
        snapshots: Vec::new(),
        refused_clone: None,
        calls: RefCell::new(Vec::new()),
    };
    let ends: Vec<SettledCloneEnd> =
        settle_proof_refused_clones_with_the_worktree_gone(fixture.common.as_path(), &pool)
            .expect("the settle runs");
    assert!(
        ends.is_empty(),
        "no settle runs while the registration is unreadable"
    );
    assert!(pool.calls().is_empty(), "the pool is not asked to destroy");
    fixture.cleanup();
}

/// What:
///     A recorded path that is not UTF-8 text is looked at by its exact bytes,
///     for the slot and for the registration.
///     `OsStr::from_bytes` views raw bytes as a path's text without decoding them;
///     `.as_os_str().as_bytes()` is the way back to the bytes.
/// Why:
///     A path that cannot be decoded was taken for an absent one,
///     and the settle destroys what an absent worktree left.
///     Each path hangs under a plain file,
///     so looking at it answers "not a folder",
///     which is not absence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a path that is not UTF-8 is not gone unless looking at it says so', () => {});
/// ```
#[test]
fn a_recorded_path_that_is_not_utf_8_is_not_taken_for_gone() {
    for which in ["slot", "registration"] {
        let mut fixture: CloneFixture = CloneFixture::new(format!("not-utf-8-{which}").as_str());
        let file: PathBuf = fixture.root.join("plain-file");
        std::fs::write(file.as_path(), b"not a folder\n").expect("a plain file");
        // `b"\xff"` is one byte that no UTF-8 text holds.
        let under_the_file: PathBuf = file.join(OsStr::from_bytes(b"name-\xff"));
        // `.to_vec()` copies the borrowed bytes into an owned list, which the record keeps.
        let bytes: Vec<u8> = under_the_file.as_os_str().as_bytes().to_vec();
        if which == "slot" {
            fixture.record.slot = bytes;
        } else {
            // `Some(...)` is the "a registration is recorded" variant.
            fixture.record.registration = Some(bytes);
        }
        fixture.plant_records();
        assert!(
            !the_worktree_is_gone(&fixture.record),
            "the {which} path was looked at and is not absent"
        );
        assert!(
            proof_refused_slots_whose_worktree_is_gone(fixture.common.as_path())
                .expect("the slots list")
                .is_empty(),
            "the clone stays in settling"
        );
        fixture.cleanup();
    }
}

/// The state found on 2026-12-23:
/// worktree and registration gone,
/// settling proof binding with its settle marker and fill tree,
/// and hourly snapshots of the clone made in the meantime.
#[test]
fn the_clone_found_in_settling_on_2026_12_23_settles_through_its_hourly_snapshots() {
    let fixture: CloneFixture = CloneFixture::new("hourly-snapshots");
    fixture.plant_records();
    assert!(
        !fixture.slot_path.exists() && !fixture.registration.exists(),
        "the worktree and its registration are gone"
    );
    let clone_createtxg: u64 = fixture
        .record
        .clone_createtxg
        .expect("the fixture records the clone group");
    let pool: ScriptedSettlingPool = ScriptedSettlingPool {
        live: Some(fixture.live_clone()),
        proof: Ok(()),
        snapshots: vec![
            fixture.hourly("autosnap_2026-12-23_14:00:02_hourly", clone_createtxg + 5),
            fixture.hourly("autosnap_2026-12-23_15:00:01_hourly", clone_createtxg + 9),
        ],
        refused_clone: None,
        calls: RefCell::new(Vec::new()),
    };
    assert_eq!(
        proof_refused_slots_whose_worktree_is_gone(fixture.common.as_path())
            .expect("the slots list"),
        vec![fixture.slot.clone()]
    );
    let ends: Vec<SettledCloneEnd> =
        settle_proof_refused_clones_with_the_worktree_gone(
            fixture.common.as_path(),
            &pool,
        )
        .expect("the settle runs");
    assert_eq!(
        ends,
        vec![SettledCloneEnd::Settled {
            slot: fixture.slot.clone(),
            snapshots: 2,
        }]
    );
    let calls: Vec<String> = pool.calls();
    assert_eq!(
        calls,
        vec![
            format!("clone-at-name:{}", fixture.record.clone_dataset),
            format!("prove:{}", fixture.slot),
            format!("listed-snapshots:{}", fixture.record.clone_dataset),
            "destroy-snapshots:tank:autosnap_2026-12-23_14:00:02_hourly,autosnap_2026-12-23_15:00:01_hourly".to_string(),
            format!("clone-at-name:{}", fixture.record.clone_dataset),
            format!("destroy-clone:{}", fixture.record.clone_dataset),
            format!("destroy-origin-snapshot:{}", fixture.record.origin_snapshot),
        ],
        "the own snapshots go before the clone, and the origin snapshot last"
    );
    let snapshots_at = pool
        .position("destroy-snapshots:tank:autosnap_2026-12-23_14:00:02_hourly,autosnap_2026-12-23_15:00:01_hourly")
        .expect("the snapshot destroy ran");
    let clone_at = pool
        .position(format!("destroy-clone:{}", fixture.record.clone_dataset).as_str())
        .expect("the clone destroy ran");
    assert!(snapshots_at < clone_at, "{calls:?}");
    let home: PathBuf = home_folder(fixture.common.as_path());
    assert!(
        !home.join(binding_name(fixture.slot.as_str())).exists(),
        "the binding is removed last"
    );
    assert!(
        !home.join(fill_tree_name(fixture.slot.as_str())).exists(),
        "the fill tree record is removed"
    );
    assert!(
        settling_clone_notices(fixture.common.as_path()).is_empty(),
        "a settled clone writes no notice"
    );
    assert!(
        proof_refused_slots_whose_worktree_is_gone(fixture.common.as_path())
            .expect("the slots list")
            .is_empty(),
        "a second pass finds nothing to settle"
    );
    fixture.cleanup();
}

/// When the proof cannot be given,
/// no object is destroyed,
/// the notice names what is missing and the action,
/// and it is shown once even across later service passes.
#[test]
fn a_proof_that_cannot_be_given_is_said_once_where_a_person_sees_it() {
    let fixture: CloneFixture = CloneFixture::new("proof-once");
    fixture.plant_records();
    let pool: ScriptedSettlingPool = ScriptedSettlingPool {
        live: Some(fixture.live_clone()),
        proof: Err(String::from(
            "the tree at the slot differs from the tree recorded by the add",
        )),
        snapshots: Vec::new(),
        refused_clone: None,
        calls: RefCell::new(Vec::new()),
    };
    let ends: Vec<SettledCloneEnd> =
        settle_proof_refused_clones_with_the_worktree_gone(
            fixture.common.as_path(),
            &pool,
        )
        .expect("the settle answers the refusal");
    let SettledCloneEnd::LeftInSettling {
        slot,
        reason,
    } = ends.first().expect("one ending")
    else {
        panic!("the proof failure is left in settling: {ends:?}");
    };
    assert_eq!(slot, &fixture.slot);
    assert!(reason.contains("could not prove"), "{reason}");
    assert!(reason.contains("holds nothing beyond the main checkout"), "{reason}");
    assert!(reason.contains("Ways forward"), "{reason}");
    assert!(
        reason.contains("settle-worktree-clone-record"),
        "{reason}"
    );
    assert!(reason.contains("`zfs destroy -r -- "), "{reason}");
    assert!(!reason.contains("add again"), "{reason}");
    assert!(
        the_words_name_the_recorded_guid(reason.as_str(), &fixture.record),
        "the sentence names the recorded GUID: {reason}"
    );
    assert!(
        pool.calls()
            .iter()
            .all(|call| return !call.starts_with("destroy-")),
        "nothing is destroyed: {:?}",
        pool.calls()
    );
    let home: PathBuf = home_folder(fixture.common.as_path());
    assert!(
        home.join(binding_name(fixture.slot.as_str())).exists(),
        "the binding stays"
    );
    let notices = settling_clone_notices(fixture.common.as_path());
    assert_eq!(notices.len(), 1, "one notice stands");
    let second: Vec<SettledCloneEnd> =
        settle_proof_refused_clones_with_the_worktree_gone(
            fixture.common.as_path(),
            &pool,
        )
        .expect("the second pass runs");
    assert!(matches!(
        second.first(),
        Some(SettledCloneEnd::LeftInSettling { .. })
    ));
    assert_eq!(
        settling_clone_notices(fixture.common.as_path()).len(),
        1,
        "a second pass does not write a second notice"
    );
    let mut written: Vec<u8> = Vec::new();
    for notice in settling_clone_notices(fixture.common.as_path()) {
        notice.show(&mut written).expect("the notice is shown");
    }
    let shown: String = String::from_utf8(written).expect("the notice is text");
    assert!(shown.contains("could not prove"), "{shown}");
    assert!(shown.contains("Ways forward"), "{shown}");
    assert!(
        settling_clone_notices(fixture.common.as_path()).is_empty(),
        "the shown notice is removed"
    );
    let third: Vec<SettledCloneEnd> =
        settle_proof_refused_clones_with_the_worktree_gone(
            fixture.common.as_path(),
            &pool,
        )
        .expect("the third pass runs");
    assert!(matches!(
        third.first(),
        Some(SettledCloneEnd::LeftInSettling { .. })
    ));
    assert!(
        settling_clone_notices(fixture.common.as_path()).is_empty(),
        "the reason is said once, not once per service pass"
    );
    assert!(
        settling_notice_folder(fixture.common.as_path())
            .join(format!(
                "{}.{}.settling-notice-shown",
                fixture.slot,
                fixture.record.clone_guid.expect("a GUID").file_name()
            ))
            .exists(),
        "the shown marker keeps the one saying"
    );
    fixture.cleanup();
}

/// A snapshot at or below the clone's own creation group belongs to the history it inherited:
/// the code cannot show it holds nothing the clone did not,
/// so the settle refuses before destroying any snapshot or the clone.
#[test]
fn an_inherited_snapshot_refuses_before_any_destroy() {
    let fixture: CloneFixture = CloneFixture::new("inherited-snapshot");
    fixture.plant_records();
    let clone_createtxg: u64 = fixture
        .record
        .clone_createtxg
        .expect("the fixture records the clone group");
    let pool: ScriptedSettlingPool = ScriptedSettlingPool {
        live: Some(fixture.live_clone()),
        proof: Ok(()),
        snapshots: vec![fixture.hourly("inherited-snapshot", clone_createtxg)],
        refused_clone: None,
        calls: RefCell::new(Vec::new()),
    };
    let ends: Vec<SettledCloneEnd> =
        settle_proof_refused_clones_with_the_worktree_gone(
            fixture.common.as_path(),
            &pool,
        )
        .expect("the settle answers the refusal");
    let SettledCloneEnd::LeftInSettling {
        reason,
        ..
    } = ends.first().expect("one ending")
    else {
        panic!("the inherited snapshot is refused: {ends:?}");
    };
    assert!(
        reason.contains("belongs to the history the clone inherited"),
        "{reason}"
    );
    assert!(
        reason.contains("cannot be shown to hold nothing the clone did not"),
        "{reason}"
    );
    assert!(
        pool.calls()
            .iter()
            .all(|call| return !call.starts_with("destroy-")),
        "no snapshot and no clone is destroyed: {:?}",
        pool.calls()
    );
    assert_eq!(settling_clone_notices(fixture.common.as_path()).len(), 1);
    fixture.cleanup();
}

/// What:
///     Settle once with a proof that fails,
///     and answer the sentence the pass left.
///     `&CloneFixture` lends the fixture;
///     the answer is an owned `String`.
/// Why:
///     The controls of the notice each start from a clone left in settling.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function leaveInSettling(fixture): string
/// ```
fn leave_the_clone_in_settling(fixture: &CloneFixture) -> String {
    let pool: ScriptedSettlingPool = ScriptedSettlingPool {
        live: Some(fixture.live_clone()),
        // `Err(...)` is the failure variant: this proof always refuses.
        proof: Err(String::from("a file differs")),
        snapshots: Vec::new(),
        refused_clone: None,
        calls: RefCell::new(Vec::new()),
    };
    // `.expect(...)` takes the value out of a `Result` and ends the test with this text on an error.
    let ends: Vec<SettledCloneEnd> =
        settle_proof_refused_clones_with_the_worktree_gone(fixture.common.as_path(), &pool)
            .expect("the settle runs");
    // `let Some(..) = ... else` takes the one ending apart or ends the test.
    let Some(SettledCloneEnd::LeftInSettling { reason, .. }) = ends.first() else {
        panic!("the clone is left in settling: {ends:?}");
    };
    // `.clone()` copies the borrowed text into one the caller owns.
    return reason.clone();
}

/// Show every standing notice,
/// and answer what a person would have read.
fn show_the_notices(fixture: &CloneFixture) -> String {
    // `Vec<u8>` is a growable byte list that stands in for the terminal.
    let mut written: Vec<u8> = Vec::new();
    for notice in settling_clone_notices(fixture.common.as_path()) {
        // `&mut` lends the list so the notice can write into it.
        notice.show(&mut written).expect("the notice is shown");
    }
    return String::from_utf8(written).expect("the notice is text");
}

/// What:
///     The command the notice prints is handed to the settling command's own parser and check.
///     The line is split into words by `/bin/sh`,
///     as a person's shell would split it.
/// Why:
///     The notice once printed a whole GUID where the command takes its last digits,
///     and only the command itself can say that the two agree.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('the printed command is accepted by the command', () => {});
/// ```
#[test]
fn the_command_the_notice_prints_is_one_the_settling_command_accepts() {
    let fixture: CloneFixture = CloneFixture::new("printed-command");
    fixture.plant_records();
    let reason: String = leave_the_clone_in_settling(&fixture);
    // `.split('`')` cuts the sentence at each backquote; `.find(...)` takes the first piece that is the command.
    let line: &str = reason
        .split('`')
        .find(|piece| return piece.starts_with(SETTLING_COMMAND_WORDS))
        .expect("the sentence prints the settling command");
    // `&line[n..]` is the text from byte `n` on: the words after the command's own.
    let rest: &str = &line[SETTLING_COMMAND_WORDS.len()..];
    let mut shell: std::process::Command = std::process::Command::new("/bin/sh");
    // `printf` writes each word the shell made, each ended by a zero byte.
    shell.arg("-c").arg(format!("printf '%s\\0' {rest}"));
    // `&mut` lends the command to the runner, which gives up after the bound.
    let split: std::process::Output = output_of_within_bound(&mut shell, THE_SHELLS_BOUND)
        .expect("the shell splits the words");
    assert!(split.status.success(), "the shell accepts the line: {line}");
    // `.split(...)`, `.filter(...)`, `.map(...)`, `.collect()` turn the bytes back into a list of words.
    let arguments: Vec<OsString> = split
        .stdout
        .split(|byte| return *byte == 0)
        .filter(|word| return !word.is_empty())
        .map(|word| return OsStr::from_bytes(word).to_os_string())
        .collect();
    let request: SettlingRequest =
        parse_settling_arguments(arguments.as_slice()).expect("the parser reads the line");
    let record: TheRecord = read_the_record(fixture.common.as_path(), fixture.slot.as_str())
        .expect("the command reads the record");
    assert_eq!(confirm_the_record(&record.recorded, &request), Ok(()), "{line}");
    fixture.cleanup();
}

/// What:
///     A shown reason silences no later clone at the same slot,
///     however the first settling ended.
/// Why:
///     The mark was named by the slot alone,
///     so a new add at the slot was never told anything.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a mark never silences another clone', () => {});
/// ```
#[test]
fn a_shown_reason_does_not_silence_another_clone_at_the_slot() {
    // `mut` lets the record be changed to another clone's.
    let mut fixture: CloneFixture = CloneFixture::new("mark-of-another-clone");
    fixture.plant_records();
    leave_the_clone_in_settling(&fixture);
    assert!(!show_the_notices(&fixture).is_empty(), "the first reason is said");
    // A new add at the slot records its own clone in place of the old binding.
    fixture.record.clone_guid =
        Some(DatasetGuid::parse("1234567890123456789").expect("a GUID"));
    fixture.plant_records_again();
    leave_the_clone_in_settling(&fixture);
    assert!(
        show_the_notices(&fixture).contains("could not prove"),
        "the second clone's reason is said"
    );
    fixture.cleanup();
}

/// What:
///     A notice not yet shown is dropped once the binding it is about is gone or has left settling.
///     `for ... in [a, b]` runs the body once for each way of ending.
/// Why:
///     The settling command and `git worktree remove` remove the binding,
///     a resumed add moves it on,
///     and the words "left in settling" are then untrue.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a notice ends with its settling', () => {});
/// ```
#[test]
fn a_notice_ends_with_the_settling_it_is_about() {
    for ending in ["binding-removed", "binding-moved-on"] {
        let mut fixture: CloneFixture = CloneFixture::new(format!("notice-{ending}").as_str());
        fixture.plant_records();
        leave_the_clone_in_settling(&fixture);
        if ending == "binding-removed" {
            let home: PathBuf = home_folder(fixture.common.as_path());
            std::fs::remove_file(home.join(binding_name(fixture.slot.as_str())))
                .expect("the binding is removed");
        } else {
            fixture.record.phase = Phase::Filled;
            fixture.record.settle_reason = None;
            fixture.plant_records_again();
        }
        assert_eq!(show_the_notices(&fixture), "", "nothing is said after {ending}");
        let left: usize = std::fs::read_dir(settling_notice_folder(fixture.common.as_path()))
            .expect("the notice folder lists")
            .count();
        assert_eq!(left, 0, "no notice and no mark stands after {ending}");
        fixture.cleanup();
    }
}

/// What:
///     A slot whose settle fails after its proof is said,
///     and the next slot is still served.
/// Why:
///     One refusal once ended the whole pass,
///     so every later slot waited for ever.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('an error at one slot does not stop the others', () => {});
/// ```
#[test]
fn an_error_at_one_slot_leaves_the_others_served() {
    let fixture: CloneFixture = CloneFixture::new("one-slot-errors");
    fixture.plant_records();
    // A second clone whose slot sorts before the first one's.
    let first: &str = "a-slot-the-pool-refuses";
    let mut record: BindingRecord = record_naming(
        Phase::Settling,
        fixture.root.join("worktrees").join(first).as_path(),
        fixture.common.join("worktrees").join(first).as_path(),
        Some(b"gitdir: elsewhere\n".to_vec()),
    );
    record.settle_reason = Some(SettleReason::Proof);
    publish_under(fixture.common.as_path(), &record, first);
    let pool: ScriptedSettlingPool = ScriptedSettlingPool {
        live: Some(fixture.live_clone()),
        proof: Ok(()),
        snapshots: Vec::new(),
        // `Some(...)` names the one slot the pool refuses.
        refused_clone: Some(String::from(first)),
        calls: RefCell::new(Vec::new()),
    };
    let ends: Vec<SettledCloneEnd> =
        settle_proof_refused_clones_with_the_worktree_gone(fixture.common.as_path(), &pool)
            .expect("the pass runs to its end");
    assert_eq!(
        ends,
        vec![
            SettledCloneEnd::Refused {
                slot: String::from(first),
                reason: String::from("the pool refused the destroy"),
            },
            SettledCloneEnd::Settled {
                slot: fixture.slot.clone(),
                snapshots: 0,
            },
        ]
    );
    fixture.cleanup();
}

/// A private slot folder as a proof leaves it:
/// the pointer written,
/// and the identity it was prepared with.
fn a_private_slot(fixture: &CloneFixture) -> (PathBuf, ObjectId, BindingRecord) {
    let mut record: BindingRecord = fixture.record.clone();
    // The record's repository is the fixture's, so the pointer names the fixture's own checkout.
    record.repository = fixture.common.as_os_str().as_bytes().to_vec();
    let private_path: PathBuf = fixture.root.join("worktrees").join("cli-git-settle-control");
    std::fs::create_dir(private_path.as_path()).expect("the private slot folder");
    std::fs::write(
        private_path.join(".git"),
        the_recovery_pointer(fixture.root.as_path(), "cli-git-settle-control"),
    )
    .expect("the pointer writes");
    let identity: ObjectId = the_identity_of(private_path.as_path());
    return (private_path, identity, record);
}

/// The identity of the folder at `path`.
fn the_identity_of(path: &Path) -> ObjectId {
    let folder: std::fs::File = std::fs::File::open(path).expect("the folder opens");
    return identity_of(&folder).expect("the folder has an identity");
}

/// What:
///     The private slot folder goes only after the handler ended its record,
///     only as the folder that was prepared,
///     and only while it holds nothing but the pointer written for it.
///     `|_slot| return false` is a closure that answers `false` whatever it is asked.
/// Why:
///     The folder was once removed with whatever stood in its `.git`,
///     without asking the handler.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('the private slot folder is removed only as SPEC.md says', () => {});
/// ```
#[test]
fn the_private_slot_folder_goes_only_as_the_specification_says() {
    // The handler has not ended its record: the folder and its pointer stay, and that is said.
    let fixture: CloneFixture = CloneFixture::new("private-slot-record-stands");
    let (private_path, identity, record) = a_private_slot(&fixture);
    let said: Result<(), String> = put_the_private_slot_folder_away(
        private_path.as_path(),
        &identity,
        &record,
        &|_slot| return false,
    );
    assert!(said.is_err(), "the standing record is said");
    assert!(private_path.join(".git").exists(), "the folder stays with its pointer");
    // Another folder stands at the path than the one prepared: nothing in it is touched.
    let other: ObjectId = the_identity_of(fixture.root.as_path());
    put_the_private_slot_folder_away(private_path.as_path(), &other, &record, &|_slot| return true)
        .expect("another folder is left");
    assert!(private_path.join(".git").exists(), "another folder's file stays");
    // A `.git` this program did not write stays.
    std::fs::write(private_path.join(".git"), b"gitdir: somewhere a person put it\n")
        .expect("the person's file writes");
    put_the_private_slot_folder_away(private_path.as_path(), &identity, &record, &|_slot| return true)
        .expect("the folder is left");
    assert!(private_path.join(".git").exists(), "a person's file stays");
    // The prepared folder with its own pointer goes, asked about by its own name.
    std::fs::write(
        private_path.join(".git"),
        the_recovery_pointer(fixture.root.as_path(), "cli-git-settle-control"),
    )
    .expect("the pointer writes");
    put_the_private_slot_folder_away(private_path.as_path(), &identity, &record, &|slot| {
        return slot == "cli-git-settle-control";
    })
    .expect("the folder goes");
    assert!(!private_path.exists(), "the empty private slot is gone");
    fixture.cleanup();
}

/// How long the shell may take to split one line into words.
const THE_SHELLS_BOUND: std::time::Duration = std::time::Duration::from_secs(60);
