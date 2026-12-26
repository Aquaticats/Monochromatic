//! An add records its cleanup job before asking for package work.
//! Another wake can reach the repository's service in the middle of that request.
//! These controls use the real queue and an absent service.
//! No scheduler timing is assumed.

use super::{
    PendingTrash,
    WorkItem,
    WorkKind,
    git_context,
    no_service,
    nothing_to_set_up,
    pending_of,
    reach,
    record_of,
    remove,
    work_directory,
    worktree_with_planted_trash,
};
use super::super::{
    record_the_trash,
    repair_and_hand_over_with,
};
use crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_claim_taking::claim_next_of;
use crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::claim_every_pending_record_for_controls::claim_all_of;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::claim_time::ClaimTime;
use std::cell::RefCell;
use std::path::Path;

/// A repair may be interrupted.
/// Its cleanup must already have a durable record.
/// The first wake for cleanup must give repair the chance to queue higher priority work.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// repairAndHandOver({ repair: () => { readRecord(); events.push("repair"); }, wake: () => events.push("wake") });
/// expect(events).toEqual(["repair", "wake"]);
/// ```
#[test]
fn the_add_records_trash_before_repair_and_wakes_for_it_after_repair() {
    let name: String = "8".repeat(40);
    let (root, worktree, common, manifest) =
        worktree_with_planted_trash("repair-before-cleanup", name.as_str(), 1);
    let pending: PendingTrash = pending_of(worktree.as_path(), common.as_path(), manifest.clone());
    // The route lookup is the first attempt to contact the service.
    let events: RefCell<Vec<&str>> = RefCell::new(Vec::new());
    let router = |_git: &Path, _common: &Path| {
        events.borrow_mut().push("wake");
        return None;
    };
    let repair = || {
        let item: WorkItem = record_of(common.as_path(), &manifest);
        assert_eq!(item.repository, worktree);
        assert_eq!(item.kind, WorkKind::Trash);
        events.borrow_mut().push("repair");
    };
    let reason: String = repair_and_hand_over_with(
        &git_context(),
        Some(&pending),
        &mut Vec::new(),
        &reach(&router, &nothing_to_set_up),
        repair,
    )
    .expect_err("the absent service still needs a diagnostic");
    assert!(reason.contains("no commit service can be started"));
    let observed: Vec<&str> = events.into_inner();
    remove(root.as_path());
    assert_eq!(observed, ["repair", "wake"]);
}

/// What:
///  A service round during package repair can take a different worktree's cleanup.
/// Why:
///  A wake names a common Git directory.
///  Holding all its cleanup would delay independent adds.
///  The claim after repair must find the same job without a retry.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// repairAndHandOver({ repair: () => expect(claimAll()).toEqual([other]) });
/// expect(claimNext()).toEqual(ours);
/// ```
#[test]
fn a_round_during_repair_can_take_only_another_worktrees_trash() {
    let (root, worktree, common, manifest) =
        worktree_with_planted_trash("other-cleanup", &"9".repeat(40), 1);
    let pending = pending_of(&worktree, &common, manifest.clone());
    let work = work_directory(&common);
    let other = root.join("neighbour");
    // Only the queue reads the other item.
    // The service never deletes either folder.
    let mut second = pending_of(&other, &common, manifest.clone());
    second.manifest.name = "a".repeat(40);
    record_the_trash(&second).expect("record the other cleanup");
    let repair = || {
        let group = claim_all_of(&work, &[WorkKind::Trash]).expect("the service checks this queue");
        assert_eq!(group.claimed.len(), 1, "only the other worktree can run");
        assert_eq!(group.claimed[0].item.repository, other);
        let next = claim_next_of(&work, &ClaimTime::read(), &[WorkKind::Trash])
            .expect("a second consumer checks the same queue");
        assert!(
            next.is_none(),
            "the active repair keeps its cleanup waiting"
        );
        assert_eq!(record_of(&common, &manifest).tries, 0);
    };
    repair_and_hand_over_with(
        &git_context(),
        Some(&pending),
        &mut Vec::new(),
        &reach(&no_service, &nothing_to_set_up),
        repair,
    )
    .expect_err("the test starts no service");
    let next = claim_next_of(&work, &ClaimTime::read(), &[WorkKind::Trash])
        .expect("read the queue when repair is over")
        .expect("the pending cleanup can run immediately");
    assert_eq!(next.item.repository, worktree);
    assert_eq!(next.item.tries, 0);
    remove(root.as_path());
}

/// A missing cleanup or a failure recording it cannot suppress package repair.
#[test]
fn a_missing_or_unwritable_cleanup_still_allows_one_repair() {
    let (root, worktree, common, manifest) =
        worktree_with_planted_trash("repair-without-cleanup", &"b".repeat(40), 1);
    let pending = pending_of(&worktree, &common, manifest);
    let work = work_directory(&common);
    let parent = work
        .parent()
        .expect("the work directory is below the common directory");
    std::fs::create_dir_all(parent).expect("the queue parent");
    std::fs::write(&work, b"occupied").expect("block the queue directory");
    let mut repairs: usize = 0;
    for trash in [None, Some(&pending)] {
        let result = repair_and_hand_over_with(
            &git_context(),
            trash,
            &mut Vec::new(),
            &reach(&no_service, &nothing_to_set_up),
            || repairs += 1,
        );
        if trash.is_some() {
            let said = result.expect_err("the refusal to save cleanup is reported");
            assert!(said.contains("no record names them"), "{said}");
        } else {
            result.expect("an ordinary add needs no cleanup");
        }
    }
    assert_eq!(repairs, 2);
    remove(root.as_path());
}
