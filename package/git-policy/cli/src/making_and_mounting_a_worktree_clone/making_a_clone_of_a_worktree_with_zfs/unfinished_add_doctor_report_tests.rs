//! What:
//!  Controls of what `doctor` says about an unfinished add that stays.
//! Why:
//!  A short line sends a person here for the reason,
//!  so the whole reason must be here,
//!  and a reason of another add or of a finished one must not.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! test('doctor prints the whole reason of an add that stays', ...);
//! ```

use super::{
    doctor_unfinished_adds_report,
    the_command_that_removes,
};
use super::super::unfinished_add_attempt_record::{
    Attempt,
    AttemptState,
    write_attempt,
};
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::binding_words::Phase;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::fixture_zfs_binding_record::{
    NONCE,
    common_directory_in,
    publish_under,
    record_naming,
};
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::registration_home::{
    claim_prefix,
    home_folder,
};
use crate::converting_the_main_checkout::single_owner_claim::{
    ClaimOutcome,
    take_claim,
};
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::{
    fixture,
    remove,
};
use std::path::PathBuf;

/// The report holds the whole reason and the removal command for an add that stays,
/// and nothing for a try still running,
/// for a try of another add and for an add that finished.
#[test]
fn doctor_says_the_whole_reason_of_an_add_that_stays() {
    let root: PathBuf = fixture("unfinished-add-doctor-report");
    let common: PathBuf = common_directory_in(root.as_path());
    let slot: PathBuf = root.join(".claude").join("worktrees").join("topic");
    let registration: PathBuf = common.join("worktrees").join("topic");
    let home: PathBuf = home_folder(common.as_path());
    // A binding of a mounted or finished add holds the slot's saved pointer.
    let pointer: Vec<u8> = b"gitdir: /fixture/.git/worktrees/topic\n".to_vec();
    assert_eq!(
        doctor_unfinished_adds_report(common.as_path()),
        "",
        "no record folder"
    );
    publish_under(
        common.as_path(),
        &record_naming(
            Phase::Mounted,
            slot.as_path(),
            registration.as_path(),
            Some(pointer.clone()),
        ),
        "topic",
    );
    let reason: String = String::from("the first half of the reason,\nand the second half");
    let mut attempt: Attempt = Attempt {
        state: AttemptState::Running,
        pid: 1,
        seen: String::new(),
        said: reason.clone(),
        tries: 0,
    };
    write_attempt(home.as_path(), "topic", NONCE, &attempt).expect("the record writes");
    assert_eq!(
        doctor_unfinished_adds_report(common.as_path()),
        "",
        "a running try"
    );
    attempt.state = AttemptState::Stays;
    write_attempt(home.as_path(), "topic", "another-add", &attempt).expect("the record writes");
    assert_eq!(
        doctor_unfinished_adds_report(common.as_path()),
        "",
        "a try of another add"
    );
    write_attempt(home.as_path(), "topic", NONCE, &attempt).expect("the record writes");
    let said: String = doctor_unfinished_adds_report(common.as_path());
    assert!(said.contains(reason.as_str()), "{said}");
    assert!(
        said.contains(the_command_that_removes(common.as_path(), slot.as_path()).as_str()),
        "{said}"
    );
    publish_under(
        common.as_path(),
        &record_naming(
            Phase::Filled,
            slot.as_path(),
            registration.as_path(),
            Some(pointer),
        ),
        "topic",
    );
    assert_eq!(
        doctor_unfinished_adds_report(common.as_path()),
        "",
        "a finished add"
    );
    remove(root.as_path());
}

/// A slot whose claim a live process holds is not reported as an add that stays,
/// nor as a cut-off add,
/// and each is reported once the claim is gone.
#[test]
fn doctor_says_nothing_about_a_slot_whose_claim_a_live_process_holds() {
    let root: PathBuf = fixture("unfinished-add-doctor-live-claim");
    let common: PathBuf = common_directory_in(root.as_path());
    let slot: PathBuf = root.join(".claude").join("worktrees").join("topic");
    let registration: PathBuf = common.join("worktrees").join("topic");
    let home: PathBuf = home_folder(common.as_path());
    let reason: String = String::from("the add cannot be settled yet");
    let pointer: Vec<u8> = b"gitdir: /fixture/.git/worktrees/topic\n".to_vec();
    publish_under(
        common.as_path(),
        &record_naming(
            Phase::Mounted,
            slot.as_path(),
            registration.as_path(),
            Some(pointer.clone()),
        ),
        "topic",
    );
    let attempt: Attempt = Attempt {
        state: AttemptState::Stays,
        pid: 1,
        seen: String::new(),
        said: reason.clone(),
        tries: 0,
    };
    write_attempt(home.as_path(), "topic", NONCE, &attempt).expect("the record writes");
    let mut claim_while_mounted =
        match take_claim(home.as_path(), claim_prefix("topic").as_os_str()) {
            Ok(ClaimOutcome::Held(claim)) => claim,
            _ => panic!("the test takes the slot claim"),
        };
    assert_eq!(
        doctor_unfinished_adds_report(common.as_path()),
        "",
        "a live slot claim is not reported as an add that stays"
    );
    claim_while_mounted
        .release()
        .expect("the test gives the slot claim back");
    let said_while_mounted: String = doctor_unfinished_adds_report(common.as_path());
    assert!(
        said_while_mounted.contains(reason.as_str()),
        "{said_while_mounted}"
    );
    publish_under(
        common.as_path(),
        &record_naming(Phase::Claimed, slot.as_path(), registration.as_path(), None),
        "topic",
    );
    let mut claim_while_cut_off =
        match take_claim(home.as_path(), claim_prefix("topic").as_os_str()) {
            Ok(ClaimOutcome::Held(claim)) => claim,
            _ => panic!("the test takes the slot claim"),
        };
    assert_eq!(
        doctor_unfinished_adds_report(common.as_path()),
        "",
        "a live slot claim is not reported as a cut-off add"
    );
    claim_while_cut_off
        .release()
        .expect("the test gives the slot claim back");
    let said_while_cut_off: String = doctor_unfinished_adds_report(common.as_path());
    assert!(
        said_while_cut_off.contains(reason.as_str()),
        "{said_while_cut_off}"
    );
    remove(root.as_path());
}
