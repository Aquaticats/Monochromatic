//! What:
//!  The controls of the removal's own records:
//!  the inventories before the binding,
//!  the plan only after them,
//!  and a binding of another clone left alone.
//! Why:
//!  The plan is the last witness of a removal,
//!  so it goes only after the binding that names the same clone is proved gone,
//!  and a binding that names another clone is a new slot's work rather than this removal's leftover
//!  (`doc/planning/cli-git-zfs-removal-destruction-plan-record-design.md`,
//!  "When it is removed").
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const gone = removeTheRemovalRecords(commonDir, slot, plan);
//! expect(gone.planRemoved).toBe(true);
//! ```

use crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::add_capture_store::{
    clone_written_name,
    kept_path_name,
    left_out_changes_name,
    restore_changes_name,
    unanswered_proof_name,
};
use crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::unfinished_add_record_names::{
    attempt_name,
    clean_removes_name,
};
use crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::add_fill_tree_store::fill_tree_name;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::leave_out_list_names::{
    SnapshotIdentity,
    leave_out_list_file_name,
};
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::registration_home::{
    binding_name,
    clone_inventory_name,
    home_folder,
    origin_inventory_name,
    plans_folder,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::plan_publication::PlanFolder;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::plan_record::DestructionPlan;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_completion_fixtures::{
    ADoneUnmount,
    AStagingFolderAControlAnswers,
    ScriptedClock,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_entry::{
    RemovalEntry,
    enter_the_removal,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_fixtures::RemovalFixture;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_records_end::{
    RecordsGone,
    WhichCloneThisRunDestroyed,
    remove_the_binding_and_inventories_keeping_the_plan,
    remove_the_removal_records,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_stop::RemovalStop;
use std::path::PathBuf;

/// The slot every control removes.
const SLOT: &str = "fix-flaky-test";

/// One fixture with a plan written by a removal's own entry,
/// and the two inventories the add wrote.
fn a_fixture(name: &str) -> (RemovalFixture, DestructionPlan) {
    let fixture: RemovalFixture = RemovalFixture::healthy(name);
    let pool = fixture.healthy_pool();
    let recorded = fixture.recorded();
    let unmount: ADoneUnmount = ADoneUnmount {
        clone_guid: recorded.clone_guid,
    };
    let at: RemovalEntry<'_> = RemovalEntry {
        common_dir: fixture.common(),
        slot: SLOT,
    };
    let entered = enter_the_removal(
        &at,
        &pool,
        &unmount,
        &ScriptedClock,
        &AStagingFolderAControlAnswers::making_nothing(),
    )
    .expect("the entry writes the plan");
    let home: PathBuf = home_folder(fixture.common());
    std::fs::write(
        home.join(clone_inventory_name(SLOT)),
        b"# a clone inventory\n",
    )
    .expect("the clone inventory");
    return (fixture, entered.plan);
}

/// Whether one name stands in the wrapper's home or the plan folder.
fn stands(path: &std::path::Path) -> bool {
    return std::fs::symlink_metadata(path).is_ok();
}

#[test]
fn the_inventories_go_before_the_binding_and_the_plan_after_them() {
    let (fixture, plan) = a_fixture("records-end-healthy");
    let home: PathBuf = home_folder(fixture.common());
    let gone: RecordsGone = remove_the_removal_records(
        fixture.common(),
        SLOT,
        &plan,
        None,
        WhichCloneThisRunDestroyed::TheRecordsOwn,
    )
    .expect("the records go");
    let expected: Vec<String> = vec![
        origin_inventory_name(SLOT),
        clone_inventory_name(SLOT),
        kept_path_name(SLOT),
        fill_tree_name(SLOT),
        left_out_changes_name(SLOT),
        restore_changes_name(SLOT),
        unanswered_proof_name(SLOT),
        clone_written_name(SLOT),
        clean_removes_name(SLOT),
        attempt_name(SLOT),
        binding_name(SLOT),
    ];
    assert_eq!(
        gone.files, expected,
        "the inventories and proof records first and the binding last"
    );
    assert!(
        gone.plan_removed && gone.folder_removed,
        "the plan and its empty folder went"
    );
    for name in [
        origin_inventory_name(SLOT),
        clone_inventory_name(SLOT),
        binding_name(SLOT),
    ] {
        assert!(
            !stands(home.join(name.as_str()).as_path()),
            "`{name}` is gone"
        );
    }
    assert!(
        !stands(plans_folder(fixture.common()).as_path()),
        "the plan folder is gone"
    );
}

#[test]
fn a_binding_of_another_clone_is_left_and_the_plan_with_it() {
    let (fixture, plan) = a_fixture("records-end-other");
    let home: PathBuf = home_folder(fixture.common());
    let binding: PathBuf = home.join(binding_name(SLOT));
    let text: String = std::fs::read_to_string(binding.as_path()).expect("the binding reads");
    let changed: String = text.replace(
        &format!("cloneGuid={}", plan.facts.clone_guid.file_name()),
        "cloneGuid=1",
    );
    std::fs::write(binding.as_path(), changed).expect("the binding names another clone");
    let stop: RemovalStop = remove_the_removal_records(
        fixture.common(),
        SLOT,
        &plan,
        None,
        WhichCloneThisRunDestroyed::TheRecordsOwn,
    )
    .expect_err("another clone's binding is not this removal's");
    assert!(matches!(stop, RemovalStop::TheRecordsCouldNotGo { .. }));
    assert!(stands(binding.as_path()), "the binding stands");
    assert!(
        stands(home.join(origin_inventory_name(SLOT)).as_path()),
        "and its inventories stand"
    );
    assert!(
        stands(
            plans_folder(fixture.common())
                .join(plan.facts.clone_guid.file_name())
                .as_path()
        ),
        "the plan stands as the last witness"
    );
}

/// The explicit removal ends every proof record the slot left,
/// including the record that a proof got no answer from the root handler.
#[test]
fn the_removal_ends_every_proof_record_the_slot_left() {
    let (fixture, plan) = a_fixture("records-end-proof-records");
    let home: PathBuf = home_folder(fixture.common());
    let names: [String; 5] = [
        kept_path_name(SLOT),
        fill_tree_name(SLOT),
        left_out_changes_name(SLOT),
        restore_changes_name(SLOT),
        unanswered_proof_name(SLOT),
    ];
    for name in &names {
        std::fs::write(home.join(name.as_str()), b"a proof record\n")
            .expect("the proof record stands");
    }
    remove_the_removal_records(
        fixture.common(),
        SLOT,
        &plan,
        None,
        WhichCloneThisRunDestroyed::TheRecordsOwn,
    )
    .expect("the records go");
    for name in &names {
        assert!(
            !stands(home.join(name.as_str()).as_path()),
            "`{name}` is gone"
        );
    }
}

/// Write one kept leave-out list of `slot` into the wrapper's home and give its path.
fn a_kept_list(
    home: &std::path::Path,
    slot: &str,
) -> PathBuf {
    let path: PathBuf = home.join(leave_out_list_file_name(
        slot,
        SnapshotIdentity {
            guid: 7,
            creation_txg: 11,
        },
    ));
    std::fs::write(path.as_path(), b"a kept leave-out list\n").expect("the kept list");
    return path;
}

#[test]
fn both_ends_of_a_removal_take_the_slots_kept_leave_out_list_and_no_other_slots() {
    let (fixture, plan) = a_fixture("records-end-kept-list");
    let home: PathBuf = home_folder(fixture.common());
    let own: PathBuf = a_kept_list(home.as_path(), SLOT);
    let other: PathBuf = a_kept_list(home.as_path(), "another-slot");
    remove_the_removal_records(
        fixture.common(),
        SLOT,
        &plan,
        None,
        WhichCloneThisRunDestroyed::TheRecordsOwn,
    )
    .expect("the records go");
    assert!(
        !stands(own.as_path()),
        "the removed slot's list is gone, so no sweep reads it as a cut-off add"
    );
    assert!(stands(other.as_path()), "another slot's list stands");

    let (keeping, kept_plan) = a_fixture("records-end-kept-list-with-the-plan");
    let keeping_home: PathBuf = home_folder(keeping.common());
    let its_own: PathBuf = a_kept_list(keeping_home.as_path(), SLOT);
    remove_the_binding_and_inventories_keeping_the_plan(keeping.common(), SLOT, &kept_plan)
        .expect("the binding and inventories go");
    assert!(
        !stands(its_own.as_path()),
        "the way that keeps the plan takes the list too"
    );
}

#[test]
fn the_plan_folder_is_made_by_the_entry_and_read_by_this_step() {
    let (fixture, _plan) = a_fixture("records-end-folder");
    let folder: PlanFolder =
        PlanFolder::open_or_create(fixture.common()).expect("the folder opens");
    assert_eq!(folder.path(), plans_folder(fixture.common()));
}
