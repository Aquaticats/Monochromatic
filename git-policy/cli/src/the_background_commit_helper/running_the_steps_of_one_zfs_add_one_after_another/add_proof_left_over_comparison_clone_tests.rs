//! Controls of what an add does with a second clone that stayed:
//!  it ends with everything kept while the root handler has not answered,
//!  and hands the clone to the service otherwise.
//!
//! The pool is stood in for,
//!  because the decision asks it two things only;
//!  the folder of unanswered requests and the record folder are the real ones,
//!  in a fixture of each control's own.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! expect(() => handOverWith(record, 'ends-the-add', unansweredPool)).toThrow('has not answered');
//! ```

use super::{
    AnUnansweredHandler,
    TheSecondCloneOnThePool,
    hand_over_with,
};
use super::super::add_proof_compare_clone_record::compare_clone_name;
use crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::add_capture_store::LEFT_OVER_FOLDER;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::clone_mount_intent::MountOperation;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::dataset_guid::DatasetGuid;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::request_nonce::RequestNonce;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::unanswered_request_entry::{
    RequestEntry,
    RequestOutcome,
};
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::unanswered_requests_folder::UnansweredRequests;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::binding_record::BindingRecord;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::binding_words::Phase;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::fixture_zfs_binding_record::{
    common_directory_in,
    publish_under,
    record_naming,
};
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::registration_home::home_folder;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::{
    fixture,
    remove,
};
use std::path::{
    Path,
    PathBuf,
};

/// The slot every control's add is at.
const SLOT: &str = "topic";

/// The reason a removal gives when no receipt came in time.
const NO_ANSWER: &str = "no result for this request was filed within the deadline";

/// The GUID of the second clone every control leaves.
fn second_clone() -> DatasetGuid {
    return DatasetGuid::parse("1234567890123456789").expect("the control GUID is canonical");
}

/// A pool whose second clone stays.
struct ACloneThatStays;

impl TheSecondCloneOnThePool for ACloneThatStays {
    fn remove(
        &self,
        _common_dir: &Path,
        _home: &Path,
        _slot: &str,
        _worktrees_parent: &Path,
    ) -> Result<(), String> {
        return Err(String::from(NO_ANSWER));
    }

    fn guid(
        &self,
        _home: &Path,
        _slot: &str,
    ) -> Option<DatasetGuid> {
        return Some(second_clone());
    }
}

/// What one control works in:
/// the fixture,
/// the repository's common folder and the add's record.
struct AnAddWithASecondClone {
    root: PathBuf,
    common: PathBuf,
    record: BindingRecord,
}

/// An add that left a second clone,
/// with its record folder as the comparison leaves it.
fn an_add_with_a_second_clone(name: &str) -> AnAddWithASecondClone {
    let root: PathBuf = fixture(name);
    let common: PathBuf = common_directory_in(root.as_path());
    let slot: PathBuf = root.join("worktrees").join(SLOT);
    let mut record: BindingRecord = record_naming(
        Phase::Settling,
        slot.as_path(),
        common.join("worktrees").join(SLOT).as_path(),
        None,
    );
    record.repository = common.as_os_str().as_encoded_bytes().to_vec();
    publish_under(common.as_path(), &record, SLOT);
    std::fs::write(
        home_folder(common.as_path()).join(compare_clone_name(SLOT)),
        b"the second clone\n",
    )
    .expect("the second clone's record writes");
    return AnAddWithASecondClone {
        root,
        common,
        record,
    };
}

/// File the request a wait leaves standing until the root handler answers it.
fn file_a_request(common: &Path) {
    let entry: RequestEntry = RequestEntry {
        guid: second_clone(),
        nonce: RequestNonce::fresh().expect("the control's request has a nonce"),
        operation: MountOperation::Unmount,
        written_at: String::from("2026-12-25T02:00:00.000Z"),
        outcome: RequestOutcome::Waiting,
        dataset: String::from("tank/clones/topic-recovery"),
    };
    let _name = UnansweredRequests::in_the_common_dir(common)
        .record_the_request(&entry)
        .expect("the control's request is filed");
}

/// Whether the second clone's record still stands where the add's next run looks for it.
fn the_record_stands(add: &AnAddWithASecondClone) -> bool {
    return home_folder(add.common.as_path())
        .join(compare_clone_name(SLOT))
        .exists();
}

/// Whether the second clone was handed to the service.
fn the_service_has_it(add: &AnAddWithASecondClone) -> bool {
    return home_folder(add.common.as_path())
        .join(LEFT_OVER_FOLDER)
        .join(add.record.nonce.as_str())
        .join(compare_clone_name(SLOT))
        .exists();
}

/// What:
///  A root handler that has not answered ends the add,
///  and nothing is handed over,
///  so the add is not finished by Git's own checkout.
/// Why:
///  A late handler is no reason to leave the ZFS route (issue 7309).
#[test]
fn a_handler_that_has_not_answered_ends_the_add_and_keeps_the_second_clone() {
    let add: AnAddWithASecondClone = an_add_with_a_second_clone("second-clone-unanswered");
    file_a_request(add.common.as_path());
    let answered: Result<bool, String> = hand_over_with(
        &add.record,
        AnUnansweredHandler::EndsTheAdd,
        &ACloneThatStays,
    );
    let refusal: String = answered.expect_err("an unanswered request ends the add");
    assert!(
        refusal.contains("the root handler has not answered") && refusal.contains(NO_ANSWER),
        "{refusal}"
    );
    assert!(the_record_stands(&add), "the next run reads the record");
    assert!(!the_service_has_it(&add), "nothing was handed over");
    remove(add.root.as_path());
}

/// What:
///  A clone that stays with every request answered goes to the service as before.
/// Why:
///  A clone that will not go is a reason that still holds.
#[test]
fn a_clone_the_handler_answered_about_that_stays_goes_to_the_service() {
    let add: AnAddWithASecondClone = an_add_with_a_second_clone("second-clone-answered");
    let answered: Result<bool, String> = hand_over_with(
        &add.record,
        AnUnansweredHandler::EndsTheAdd,
        &ACloneThatStays,
    );
    assert_eq!(answered, Ok(true));
    assert!(the_service_has_it(&add));
    remove(add.root.as_path());
}

/// What:
///  An add that already finishes with Git's own checkout hands the clone over,
///  answered or not.
/// Why:
///  Ending it would not put it back on the ZFS route.
#[test]
fn an_add_already_on_gits_own_checkout_hands_an_unanswered_clone_over() {
    let add: AnAddWithASecondClone = an_add_with_a_second_clone("second-clone-fallback");
    file_a_request(add.common.as_path());
    let answered: Result<bool, String> = hand_over_with(
        &add.record,
        AnUnansweredHandler::LeavesTheCloneToTheService,
        &ACloneThatStays,
    );
    assert_eq!(answered, Ok(true));
    assert!(the_service_has_it(&add));
    remove(add.root.as_path());
}
