//! Controls of the one listing a look makes of each folder of claims:
//! a look over many waiting records lists as often as a look over one,
//! and it still sees which claims live.

use super::ClaimOwnersOfOneLook;
use crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::claiming_a_batch_of_pending_records::{
    claim_batch_of,
    unfinished_add_wait_in_pending,
};
use crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_claim_taking::ClaimsOfALook;
use crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_enqueue::enqueue_unfinished_add_try_again;
use crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_record::{
    WorkItem,
    work_directory,
};
use crate::converting_the_main_checkout::single_owner_claim::{
    ClaimOutcome,
    OwnerClaim,
    take_claim,
};
use crate::converting_the_main_checkout::single_owner_claim_files::folders_listed_by_this_thread;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::given_up_clone_records::given_up_folder;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::registration_home::{
    claim_prefix,
    home_folder,
};
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_ids_and_names::UNFINISHED_ADD_REFERENCE;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_kinds_and_their_names::WorkKind;
use std::path::{
    Path,
    PathBuf,
};

/// More records than any constant number of listings can hide:
/// a listing per record shows as a difference of this size.
const MANY_RECORDS: usize = 12;

/// The name of the worktree the record of this number is about.
fn slot_of(number: usize) -> String {
    return format!("worktree-{number}");
}

/// Take the claim of one worktree and hold it for as long as the answer lives.
fn hold(
    home: &Path,
    slot: &str,
) -> OwnerClaim {
    return match take_claim(home, claim_prefix(slot).as_os_str()).expect("the claim is taken") {
        ClaimOutcome::Held(claim) => claim,
        ClaimOutcome::Busy(_) => panic!("nobody else holds the claim of {slot}"),
    };
}

/// Queue one unfinished add per number,
/// each waiting for a claim this process holds,
/// and answer how often one look over them lists a folder of claims,
/// once for the claims and once for the next moment to look.
fn listings_of_a_look_over(records: usize) -> (usize, usize) {
    let root: PathBuf = fixture(format!("one-listing-per-look-{records}").as_str());
    let common: PathBuf = root.join(".git");
    let home: PathBuf = home_folder(common.as_path());
    std::fs::create_dir_all(given_up_folder(common.as_path())).expect("the record folders");
    let work: PathBuf = work_directory(common.as_path());
    let mut held: Vec<OwnerClaim> = Vec::new();
    for number in 0..records {
        let slot: String = slot_of(number);
        held.push(hold(home.as_path(), slot.as_str()));
        let item: WorkItem = WorkItem {
            kind: WorkKind::Maintenance,
            repository: root.clone(),
            git_dir: common.clone(),
            branch_ref: String::from(UNFINISHED_ADD_REFERENCE),
            oid: format!("{number:040x}"),
            parent: slot,
            created: String::from("2026-12-31T00:00:00.000Z"),
            tries: 0,
            transport: false,
        };
        enqueue_unfinished_add_try_again(work.as_path(), &item, None)
            .expect("the record is queued");
    }
    let before_the_claims: usize = folders_listed_by_this_thread();
    let look: ClaimsOfALook = claim_batch_of(
        work.as_path(),
        &[WorkKind::Relink],
        &[WorkKind::Maintenance],
        records,
    )
    .expect("the look lists the queue");
    let for_the_claims: usize = folders_listed_by_this_thread() - before_the_claims;
    assert!(look.claimed.is_empty(), "every record waits for its claim");
    assert_eq!(look.waiting_for_slot.len(), records);
    let before_the_moment: usize = folders_listed_by_this_thread();
    assert!(
        unfinished_add_wait_in_pending(work.as_path()).is_some(),
        "the look names a moment to come back"
    );
    let for_the_moment: usize = folders_listed_by_this_thread() - before_the_moment;
    drop(held);
    return (for_the_claims, for_the_moment);
}

/// A look over many waiting records lists the folders of claims as often as a look over one.
#[test]
fn a_look_over_many_records_lists_the_claims_as_often_as_a_look_over_one() {
    assert_eq!(
        listings_of_a_look_over(MANY_RECORDS),
        listings_of_a_look_over(1)
    );
}

/// One look tells a claim a command holds from one it gave back,
/// from the newest of several claims of one item,
/// and from an item nobody ever claimed.
#[test]
fn one_look_still_sees_which_claims_live() {
    let home: PathBuf = fixture("one-look-sees-live-claims");
    let given_back: String = slot_of(1);
    drop(hold(home.as_path(), given_back.as_str()));
    let taken_again: String = slot_of(2);
    drop(hold(home.as_path(), taken_again.as_str()));
    let _second: OwnerClaim = hold(home.as_path(), taken_again.as_str());
    let mut owners: ClaimOwnersOfOneLook = ClaimOwnersOfOneLook::before_any_question();
    assert!(
        !owners.a_live_command_holds(
            home.as_path(),
            claim_prefix(given_back.as_str()).as_os_str()
        ),
        "a claim given back is free"
    );
    assert!(
        owners.a_live_command_holds(
            home.as_path(),
            claim_prefix(taken_again.as_str()).as_os_str()
        ),
        "the newest claim of the item is held"
    );
    assert!(
        !owners.a_live_command_holds(
            home.as_path(),
            claim_prefix(slot_of(3).as_str()).as_os_str()
        ),
        "an item nobody claimed is free"
    );
    assert!(
        !owners.a_live_command_holds(
            home.join("no-such-folder").as_path(),
            claim_prefix(taken_again.as_str()).as_os_str()
        ),
        "a folder that is missing names no owner"
    );
}
