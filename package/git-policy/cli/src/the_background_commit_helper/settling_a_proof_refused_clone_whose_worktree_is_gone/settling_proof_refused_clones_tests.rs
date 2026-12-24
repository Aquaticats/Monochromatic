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
            .join(format!("{}.settling-notice-shown", fixture.slot))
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
