//! What:
//!  Controls of the sweep that removes a cut-off add record whose clone,
//!  snapshot,
//!  registration,
//!  mount and folder are all gone.
//! Why:
//!  The real pool is the guest arms' subject;
//!  these controls prove the five proofs,
//!  the living claim,
//!  a kill half-way and two services at once without opening a pool.

use super::sweep_cut_off_adds_with_nothing_left;
use crate::the_background_commit_helper::running_the_steps_of_one_zfs_add_one_after_another::sweeping_the_cut_off_adds_with_nothing_left_pool::PoolLook;
use crate::converting_the_main_checkout::single_owner_claim::{
    ClaimOutcome,
    take_claim,
};
use crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::unfinished_add_attempt_record::{
    Attempt,
    AttemptState,
    write_attempt,
};
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::binding_words::Phase;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::fixture_zfs_binding_record::{
    common_directory_in,
    publish_under,
    record_naming,
};
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::leave_out_list_names::{
    LEAVE_OUT_LIST_TEMP_PREFIX,
    SnapshotIdentity,
    leave_out_list_file_name,
};
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::registration_home::{
    SWEPT_CUT_OFF_ADD_SUFFIX,
    claim_prefix,
    home_folder,
};
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::{
    fixture,
    remove,
};
use std::collections::BTreeSet;
use std::path::{
    Path,
    PathBuf,
};

/// A pool stand-in that names the objects it holds and whether it can be asked.
/// It is a stand-in,
/// not a capture of a real pool's reply.
struct FakePool {
    held: BTreeSet<String>,
    readable: bool,
}

impl PoolLook for FakePool {
    fn object_is_absent(
        &self,
        name: &str,
    ) -> Result<bool, String> {
        if !self.readable {
            return Err(String::from("the pool could not be asked"));
        }
        return Ok(!self.held.contains(name));
    }

    fn pool_is_readable(&self) -> Result<(), String> {
        if !self.readable {
            return Err(String::from("the pool could not be asked"));
        }
        return Ok(());
    }
}

/// A pool that answers nothing is left.
fn empty_pool() -> FakePool {
    return FakePool {
        held: BTreeSet::new(),
        readable: true,
    };
}

/// Plant one record file of one slot in the record folder.
fn plant_record(
    home: &Path,
    slot: &str,
    suffix: &str,
) {
    std::fs::create_dir_all(home).expect("the record folder");
    std::fs::write(home.join(format!("{slot}{suffix}")), b"record\n").expect("the record writes");
}

/// The real forms of the records the 25 cut-off add slots held.
const THE_REAL_RECORD_FORMS: &[&[&str]] = &[
    &[".capture"],
    &[".capture", ".settle"],
    &[".capture", ".capture.passed"],
    &[".fill-tree"],
    &[".attempt", ".fill-tree"],
    &[".capture", ".fill-tree", ".settle"],
];

/// Each real record form whose five proofs hold loses every record and prints one line.
#[test]
fn each_real_record_form_whose_five_proofs_hold_goes_with_one_line() {
    for (index, form) in THE_REAL_RECORD_FORMS.iter().enumerate() {
        let root: PathBuf = fixture(format!("sweep-cut-off-form-{index}").as_str());
        let common: PathBuf = common_directory_in(root.as_path());
        let home: PathBuf = home_folder(common.as_path());
        let slot: &str = "a-cut-off-add";
        for suffix in *form {
            plant_record(home.as_path(), slot, suffix);
        }
        let lines: Vec<String> =
            sweep_cut_off_adds_with_nothing_left(common.as_path(), &empty_pool());
        assert_eq!(lines.len(), 1, "{form:?}: {lines:?}");
        assert!(lines[0].contains(slot), "{lines:?}");
        for suffix in *form {
            assert!(
                !home.join(format!("{slot}{suffix}")).exists(),
                "{suffix} went"
            );
        }
        assert!(
            home.join(format!("{slot}{SWEPT_CUT_OFF_ADD_SUFFIX}"))
                .exists(),
            "the sweep left its mark in place of the records"
        );
        remove(root.as_path());
    }
}

/// What:
///  A slot whose only record is an ask of a command that ended,
///  with its claim released,
///  loses that record and gains the sweep's mark.
/// Why:
///  No add stands behind such a record,
///  so it must neither keep `doctor` reporting an unknown record for ever
///  nor leave the slot unclear after the sweep.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// writeAttempt(home, slot, nonce, { state: 'asked', pid: endedPid, ... });
/// claim.release();
/// const lines = sweepCutOffAddsWithNothingLeft(common, emptyPool());
/// expect(lines.length).toBe(1);
/// expect(exists(attempt)).toBe(false);
/// expect(exists(mark)).toBe(true);
/// ```
#[test]
fn a_slot_whose_only_record_is_an_ask_and_a_released_claim_is_cleared() {
    let root: PathBuf = fixture("sweep-cut-off-asked-only");
    let common: PathBuf = common_directory_in(root.as_path());
    let home: PathBuf = home_folder(common.as_path());
    std::fs::create_dir_all(home.as_path()).expect("the record folder");
    let slot: &str = "asked-without-an-add";
    // What: every Linux process number is below the largest value of the number's type,
    //  so no running process answers to this one.
    // Why:  the recorded asking command is one that has ended.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const endedPid = Number.MAX_SAFE_INTEGER;
    // ```
    let ended_pid: u32 = u32::MAX;
    // What: an attempt record whose asking command ended and that tried nothing yet.
    // Why:  this is the only record the slot holds.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const asked = { state: 'asked', pid: endedPid, seen: '', said: '', tries: 0 };
    // ```
    let asked: Attempt = Attempt {
        state: AttemptState::Asked,
        pid: ended_pid,
        seen: String::new(),
        said: String::new(),
        tries: 0,
    };
    write_attempt(home.as_path(), slot, "asked-without-an-add-nonce", &asked)
        .expect("the ask record writes");
    let prefix: std::ffi::OsString = claim_prefix(slot);
    // What: the slot's claim, released as a command that ended leaves it.
    // Why:  a released claim keeps its generation file beside the records.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const claim = takeClaim(home, claimPrefix(slot));
    // await claim.release();
    // ```
    let mut claim = match take_claim(home.as_path(), prefix.as_os_str()).expect("the slot claim") {
        ClaimOutcome::Held(claim) => claim,
        ClaimOutcome::Busy(_) => panic!("the slot started free"),
    };
    claim.release().expect("the claim releases");
    let lines: Vec<String> = sweep_cut_off_adds_with_nothing_left(common.as_path(), &empty_pool());
    assert_eq!(lines.len(), 1, "{lines:?}");
    assert!(lines[0].contains(slot), "{lines:?}");
    assert!(
        !home.join(format!("{slot}.attempt")).exists(),
        "the ask record is gone"
    );
    assert!(
        home.join(format!("{slot}{SWEPT_CUT_OFF_ADD_SUFFIX}"))
            .exists(),
        "the sweep left its mark in place of the record"
    );
    let claim_prefix_text: String = format!("{slot}.claim.");
    let released_claim: bool = std::fs::read_dir(home.as_path())
        .expect("the record folder")
        .flatten()
        .any(|entry| {
            let name: String = entry.file_name().to_string_lossy().into_owned();
            return name.starts_with(claim_prefix_text.as_str())
                && std::fs::read_to_string(entry.path())
                    .is_ok_and(|text| return text.contains("released"));
        });
    assert!(released_claim, "a released claim stays after the sweep");
    let again: Vec<String> = sweep_cut_off_adds_with_nothing_left(common.as_path(), &empty_pool());
    assert!(again.is_empty(), "no second line: {again:?}");
    remove(root.as_path());
}

/// The five proofs each missing in turn keep the record and write one reason for doctor.
#[test]
fn each_of_the_five_proofs_missing_keeps_the_record_and_says_why() {
    let root: PathBuf = fixture("sweep-cut-off-five-proofs");
    let common: PathBuf = common_directory_in(root.as_path());
    let home: PathBuf = home_folder(common.as_path());
    let slot: &str = "pending-add";
    let slot_path: PathBuf = root.join(".claude").join("worktrees").join(slot);
    let registration: PathBuf = common.join("worktrees").join(slot);
    // The binding of a real pending add, phase registered.
    let record = record_naming(
        Phase::Registered,
        slot_path.as_path(),
        registration.as_path(),
        Some(b"gitdir: /fixture/.git/worktrees/pending-add\n".to_vec()),
    );
    publish_under(common.as_path(), &record, slot);

    // A clone still in the pool.
    let with_clone: FakePool = FakePool {
        held: BTreeSet::from([record.clone_dataset.clone()]),
        readable: true,
    };
    let with_clone_lines: Vec<String> =
        sweep_cut_off_adds_with_nothing_left(common.as_path(), &with_clone);
    assert!(
        with_clone_lines.is_empty(),
        "clone left: {with_clone_lines:?}"
    );
    assert!(home.join(format!("{slot}.binding")).exists());
    let doctor: String = crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::unfinished_add_doctor_report::doctor_unfinished_adds_report(common.as_path());
    assert!(doctor.contains("still stands in the pool"), "{doctor}");

    // A snapshot still in the pool.
    let with_snapshot: FakePool = FakePool {
        held: BTreeSet::from([record.origin_snapshot.clone()]),
        readable: true,
    };
    let with_snapshot_lines: Vec<String> =
        sweep_cut_off_adds_with_nothing_left(common.as_path(), &with_snapshot);
    assert!(
        with_snapshot_lines.is_empty(),
        "snapshot left: {with_snapshot_lines:?}"
    );
    assert!(home.join(format!("{slot}.binding")).exists());

    // A pool that cannot be asked is no proof.
    let unreadable: FakePool = FakePool {
        held: BTreeSet::new(),
        readable: false,
    };
    let unreadable_lines: Vec<String> =
        sweep_cut_off_adds_with_nothing_left(common.as_path(), &unreadable);
    assert!(
        unreadable_lines.is_empty(),
        "pool unreadable: {unreadable_lines:?}"
    );
    assert!(home.join(format!("{slot}.binding")).exists());

    // A folder standing at the slot.
    std::fs::create_dir_all(slot_path.as_path()).expect("the slot folder");
    let folder_lines: Vec<String> =
        sweep_cut_off_adds_with_nothing_left(common.as_path(), &empty_pool());
    assert!(folder_lines.is_empty(), "folder stands: {folder_lines:?}");
    assert!(home.join(format!("{slot}.binding")).exists());
    std::fs::remove_dir(slot_path.as_path()).expect("the slot folder goes");

    // A Git registration standing.
    std::fs::create_dir_all(registration.as_path()).expect("the registration");
    let registration_lines: Vec<String> =
        sweep_cut_off_adds_with_nothing_left(common.as_path(), &empty_pool());
    assert!(
        registration_lines.is_empty(),
        "registration stands: {registration_lines:?}"
    );
    assert!(home.join(format!("{slot}.binding")).exists());
    std::fs::remove_dir(registration.as_path()).expect("the registration goes");

    // With all five proofs the record goes and one line says so.
    let gone_lines: Vec<String> =
        sweep_cut_off_adds_with_nothing_left(common.as_path(), &empty_pool());
    assert_eq!(gone_lines.len(), 1, "{gone_lines:?}");
    assert!(
        gone_lines[0].contains("no clone, no snapshot, no registration, no mount and no folder"),
        "{gone_lines:?}"
    );
    assert!(!home.join(format!("{slot}.binding")).exists());
    remove(root.as_path());
}

/// A finished worktree's record is left alone:
/// no line,
/// no claim file and no note beside it,
/// since a repository holds many of them.
#[test]
fn a_finished_worktree_gets_no_claim_and_no_note() {
    let root: PathBuf = fixture("sweep-cut-off-finished-worktree");
    let common: PathBuf = common_directory_in(root.as_path());
    let home: PathBuf = home_folder(common.as_path());
    let slot: &str = "finished-worktree";
    let record = record_naming(
        Phase::Filled,
        root.join(".claude").join("worktrees").join(slot).as_path(),
        common.join("worktrees").join(slot).as_path(),
        Some(b"gitdir: /fixture/.git/worktrees/finished-worktree\n".to_vec()),
    );
    publish_under(common.as_path(), &record, slot);
    let before: BTreeSet<std::ffi::OsString> = names_in(home.as_path());
    let lines: Vec<String> = sweep_cut_off_adds_with_nothing_left(common.as_path(), &empty_pool());
    assert!(lines.is_empty(), "{lines:?}");
    assert_eq!(names_in(home.as_path()), before, "nothing was written");
    remove(root.as_path());
}

/// The names in one folder.
fn names_in(folder: &Path) -> BTreeSet<std::ffi::OsString> {
    let mut names: BTreeSet<std::ffi::OsString> = BTreeSet::new();
    for entry in std::fs::read_dir(folder).expect("the record folder") {
        names.insert(entry.expect("an entry").file_name());
    }
    return names;
}

/// A living command holding the slot's claim keeps the record untouched,
/// and no note is written over what that command records about its own tries.
#[test]
fn a_living_claim_keeps_the_record_untouched() {
    let root: PathBuf = fixture("sweep-cut-off-living-claim");
    let common: PathBuf = common_directory_in(root.as_path());
    let home: PathBuf = home_folder(common.as_path());
    let slot: &str = "living-add";
    plant_record(home.as_path(), slot, ".capture");
    let slot_path: PathBuf = root.join(".claude").join("worktrees").join(slot);
    let registration: PathBuf = common.join("worktrees").join(slot);
    let record = record_naming(
        Phase::Claimed,
        slot_path.as_path(),
        registration.as_path(),
        Some(b"gitdir: /fixture/.git/worktrees/living-add\n".to_vec()),
    );
    publish_under(common.as_path(), &record, slot);
    let prefix = claim_prefix(slot);
    let _claim = match take_claim(home.as_path(), prefix.as_os_str()).expect("the claim") {
        ClaimOutcome::Held(claim) => claim,
        ClaimOutcome::Busy(_) => panic!("the slot started free"),
    };
    let lines: Vec<String> = sweep_cut_off_adds_with_nothing_left(common.as_path(), &empty_pool());
    assert!(lines.is_empty(), "{lines:?}");
    assert!(
        home.join(format!("{slot}.capture")).exists(),
        "the record stays"
    );
    assert!(
        home.join(format!("{slot}.binding")).exists(),
        "the binding of an add that just took the claim stays"
    );
    assert!(
        !home
            .join(format!("{slot}{SWEPT_CUT_OFF_ADD_SUFFIX}"))
            .exists(),
        "no swept mark stands for a living add"
    );
    assert!(
        !home.join(format!("{slot}.attempt")).exists(),
        "no note beside a living command's record"
    );
    remove(root.as_path());
}

/// A kill between the first and the last record removal leaves a state the next sweep finishes,
/// and prints its line only once.
#[test]
fn a_kill_half_way_through_the_removal_is_finished_by_the_next_sweep() {
    let root: PathBuf = fixture("sweep-cut-off-kill-half-way");
    let common: PathBuf = common_directory_in(root.as_path());
    let home: PathBuf = home_folder(common.as_path());
    let slot: &str = "killed-settle";
    plant_record(home.as_path(), slot, ".capture");
    plant_record(home.as_path(), slot, ".fill-tree");
    // What a kill after removing the capture leaves.
    std::fs::remove_file(home.join(format!("{slot}.capture"))).expect("the capture went");
    let lines: Vec<String> = sweep_cut_off_adds_with_nothing_left(common.as_path(), &empty_pool());
    assert_eq!(lines.len(), 1, "{lines:?}");
    assert!(!home.join(format!("{slot}.fill-tree")).exists());
    let again: Vec<String> = sweep_cut_off_adds_with_nothing_left(common.as_path(), &empty_pool());
    assert!(again.is_empty(), "no second line: {again:?}");
    remove(root.as_path());
}

/// A temporary kept-list file left by a killed writer goes with the sweep,
/// while a live slot claim keeps it,
/// and a swept slot carries its kept list too.
#[test]
fn temporary_kept_lists_go_with_the_sweep_and_stay_while_a_writer_claims_its_slot() {
    let root: PathBuf = fixture("sweep-cut-off-list-temp");
    let common: PathBuf = common_directory_in(root.as_path());
    let home: PathBuf = home_folder(common.as_path());
    std::fs::create_dir_all(home.as_path()).expect("the record folder");
    let temp: PathBuf = home.join(format!(
        "{LEAVE_OUT_LIST_TEMP_PREFIX}0123456789abcdef0123456789abcdef"
    ));
    std::fs::write(temp.as_path(), b"half a list").expect("a temporary list");
    let slot: &str = "living-writer";
    let prefix = claim_prefix(slot);
    let mut claim = match take_claim(home.as_path(), prefix.as_os_str()).expect("the claim") {
        ClaimOutcome::Held(claim) => claim,
        ClaimOutcome::Busy(_) => panic!("the slot started free"),
    };
    let kept: Vec<String> = sweep_cut_off_adds_with_nothing_left(common.as_path(), &empty_pool());
    assert!(kept.is_empty(), "{kept:?}");
    assert!(temp.exists(), "a live claim keeps the temporary list");
    claim.release().expect("the claim releases");
    let swept: Vec<String> = sweep_cut_off_adds_with_nothing_left(common.as_path(), &empty_pool());
    assert!(swept.is_empty(), "{swept:?}");
    assert!(
        !temp.exists(),
        "the next sweep removes the dead writer's file"
    );
    let slot_record: &str = "swept-with-list";
    plant_record(home.as_path(), slot_record, ".capture");
    let list: PathBuf = home.join(leave_out_list_file_name(
        slot_record,
        SnapshotIdentity {
            guid: 11,
            creation_txg: 22,
        },
    ));
    std::fs::write(list.as_path(), b"kept list").expect("a kept list");
    let lines: Vec<String> = sweep_cut_off_adds_with_nothing_left(common.as_path(), &empty_pool());
    assert_eq!(lines.len(), 1, "{lines:?}");
    assert!(!list.exists(), "the slot's kept list goes with its records");
    remove(root.as_path());
}

/// A pool stand-in in front of which a second service sweeps the same repository,
/// once,
/// while the first one is asked about its first slot.
struct PoolBesideASecondService {
    common: PathBuf,
    second: std::cell::RefCell<Option<Vec<String>>>,
}

impl PoolLook for PoolBesideASecondService {
    fn object_is_absent(
        &self,
        _name: &str,
    ) -> Result<bool, String> {
        return Ok(true);
    }

    fn pool_is_readable(&self) -> Result<(), String> {
        if self.second.borrow().is_none() {
            let lines: Vec<String> =
                sweep_cut_off_adds_with_nothing_left(self.common.as_path(), &empty_pool());
            self.second.replace(Some(lines));
        }
        return Ok(());
    }
}

/// A record that another service removed after this one listed it is not reported a second time.
#[test]
fn a_record_another_service_removed_since_the_listing_is_reported_once() {
    let root: PathBuf = fixture("sweep-cut-off-gone-since-listed");
    let common: PathBuf = common_directory_in(root.as_path());
    let home: PathBuf = home_folder(common.as_path());
    plant_record(home.as_path(), "first-slot", ".capture");
    plant_record(home.as_path(), "second-slot", ".capture");
    let pool: PoolBesideASecondService = PoolBesideASecondService {
        common: common.clone(),
        second: std::cell::RefCell::new(None),
    };
    let own: Vec<String> = sweep_cut_off_adds_with_nothing_left(common.as_path(), &pool);
    let other: Vec<String> = pool
        .second
        .into_inner()
        .expect("the second service swept in between");
    assert_eq!(other.len(), 1, "{other:?}");
    assert!(other[0].contains("second-slot"), "{other:?}");
    assert_eq!(own.len(), 1, "{own:?} {other:?}");
    assert!(own[0].contains("first-slot"), "{own:?}");
    remove(root.as_path());
}

/// Two services sweeping the same repository at once both finish and the record goes once.
#[test]
fn two_services_at_once_both_finish_and_the_record_goes_once() {
    let root: PathBuf = fixture("sweep-cut-off-two-services");
    let common: PathBuf = common_directory_in(root.as_path());
    let home: PathBuf = home_folder(common.as_path());
    let slot: &str = "two-services";
    plant_record(home.as_path(), slot, ".capture");
    let first_common: PathBuf = common.clone();
    let second_common: PathBuf = common.clone();
    let first = std::thread::spawn(move || {
        return sweep_cut_off_adds_with_nothing_left(first_common.as_path(), &empty_pool());
    });
    let second = std::thread::spawn(move || {
        return sweep_cut_off_adds_with_nothing_left(second_common.as_path(), &empty_pool());
    });
    let first_lines: Vec<String> = first.join().expect("the first service ended");
    let second_lines: Vec<String> = second.join().expect("the second service ended");
    let said: usize = first_lines.len() + second_lines.len();
    assert_eq!(said, 1, "{first_lines:?} {second_lines:?}");
    assert!(!home.join(format!("{slot}.capture")).exists());
    remove(root.as_path());
}
