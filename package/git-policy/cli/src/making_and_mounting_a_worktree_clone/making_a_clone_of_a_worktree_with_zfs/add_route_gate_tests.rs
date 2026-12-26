//! Controls for the route's gate.

use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::control_home;
use super::{
    CheckoutMount,
    RouteFacts,
    decide_the_routes_add,
    destination_is_the_routes_slot,
    the_routes_add,
};
use crate::running_the_real_git_program::the_repository_locations_and_worktree_command_plans_of_one_command::worktree_identity::WorktreeIdentity;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::{
    home_folder,
    plans_folder,
};
use crate::making_and_mounting_a_worktree_clone::reading_the_datasets_zfs_mounts::mounted_dataset_instance::{
    MountHoldingAPath,
    MountedDatasetInstance,
    MountedDatasets,
};
use std::path::{
    Path,
    PathBuf,
};

/// A main checkout at `~/Monochromatic`.
fn a_main_checkout() -> WorktreeIdentity {
    return WorktreeIdentity::MainWorktree {
        common_dir: PathBuf::from(control_home("user", "Monochromatic/.git")),
        git_dir: PathBuf::from(control_home("user", "Monochromatic/.git")),
        worktree_root: PathBuf::from(control_home("user", "Monochromatic")),
    };
}

/// The design's checkout dataset.
fn the_designs_checkout() -> CheckoutMount {
    return CheckoutMount::TheDesigns {
        dataset: String::from("tank/ROOT/home/monochromatic-git-checkout"),
    };
}

/// The destination an add at the named slot uses.
fn a_slot(name: &str) -> PathBuf {
    return PathBuf::from(format!(
        "{}/.claude/worktrees/{name}",
        control_home("user", "Monochromatic")
    ));
}

#[test]
fn the_designs_dataset_and_slot_shape_is_the_routes() {
    let facts: RouteFacts = decide_the_routes_add(
        &a_main_checkout(),
        a_slot("add-cache-layer").as_path(),
        &the_designs_checkout(),
    )
    .expect("the design's own shape serves")
    .expect("the route serves");
    assert_eq!(facts.slot, "add-cache-layer");
    assert_eq!(
        facts.checkout_dataset,
        "tank/ROOT/home/monochromatic-git-checkout"
    );
    assert_eq!(
        facts.container_dataset,
        "tank/ROOT/home/monochromatic-git-worktree-clone-datasets"
    );
    assert_eq!(facts.pool, "tank");
    assert_eq!(
        facts.clone_dataset(),
        "tank/ROOT/home/monochromatic-git-worktree-clone-datasets/add-cache-layer"
    );
    assert_eq!(
        facts.worktrees_parent(),
        PathBuf::from(control_home("user", "Monochromatic/.claude/worktrees"))
    );
}

#[test]
fn every_other_filesystem_or_dataset_keeps_the_ordinary_add() {
    let cases: [CheckoutMount; 2] = [CheckoutMount::NotZfs, CheckoutMount::OtherDataset];
    for checkout in cases {
        assert_eq!(
            decide_the_routes_add(&a_main_checkout(), a_slot("topic").as_path(), &checkout)
                .expect("nothing refuses"),
            None,
            "{checkout:?} is no route source"
        );
    }
}

#[test]
fn a_linked_source_takes_the_main_checkout_and_a_destination_elsewhere_is_no_route_add() {
    let linked: WorktreeIdentity = WorktreeIdentity::LinkedWorktree {
        common_dir: PathBuf::from(control_home("user", "Monochromatic/.git")),
        git_dir: PathBuf::from(control_home("user", "Monochromatic/.git/worktrees/topic")),
        worktree_root: PathBuf::from(control_home(
            "user",
            "Monochromatic/.claude/worktrees/topic",
        )),
    };
    let linked_facts: RouteFacts = decide_the_routes_add(
        &linked,
        a_slot("another").as_path(),
        &the_designs_checkout(),
    )
    .expect("nothing refuses")
    .expect("a linked worktree takes the main checkout's snapshot and clones too");
    assert_eq!(
        linked_facts.source_root,
        PathBuf::from(control_home("user", "Monochromatic")),
        "the source is the main checkout, whose dataset holds the snapshot and the Git administration"
    );
    assert_eq!(
        linked_facts.git_dir,
        PathBuf::from(control_home("user", "Monochromatic/.git")),
        "the source check reads the main checkout's Git directory"
    );
    let inside_linked: PathBuf = PathBuf::from(control_home(
        "user",
        "Monochromatic/.claude/worktrees/topic/.claude/worktrees/another",
    ));
    assert_eq!(
        decide_the_routes_add(
            &linked,
            inside_linked.as_path(),
            &the_designs_checkout()
        )
        .expect("nothing refuses"),
        None,
        "a destination inside the linked worktree is not the main checkout's slot"
    );
    let elsewhere: PathBuf = PathBuf::from(control_home("user", "Monochromatic/scratch/topic"));
    assert_eq!(
        decide_the_routes_add(
            &a_main_checkout(),
            elsewhere.as_path(),
            &the_designs_checkout()
        )
        .expect("nothing refuses"),
        None
    );
    let one_deeper: PathBuf = PathBuf::from(control_home(
        "user",
        "Monochromatic/.claude/worktrees/one/two",
    ));
    assert_eq!(
        decide_the_routes_add(
            &a_main_checkout(),
            one_deeper.as_path(),
            &the_designs_checkout()
        )
        .expect("nothing refuses"),
        None
    );
}

#[test]
fn a_slot_name_the_route_cannot_key_refuses_with_a_way_forward() {
    let bad: PathBuf = PathBuf::from(control_home(
        "user",
        "Monochromatic/.claude/worktrees/.hidden",
    ));
    let refusal: String =
        decide_the_routes_add(&a_main_checkout(), bad.as_path(), &the_designs_checkout())
            .expect_err("a leading dot is no slot name");
    assert!(refusal.contains("cannot key a record"), "{refusal}");
    assert!(refusal.contains("Ways forward:"), "{refusal}");
}

/// What:
///  An add on the clone route to a destination named `a;b` is refused,
///  and the refusal comes before the add writes a record or a plan.
/// Why:
///  The clone the route makes is the dataset `<container>/<slot>`,
///  and OpenZFS refuses `;` in a dataset name,
///  so such an add would reach the step that asks the pool for the clone,
///  and stop there with its claim already written.
///  The gate is the whole of what an add runs first,
///  so a refusal there is a refusal before any record,
///  and the two folders an add writes into are asked for after it answers.
#[test]
fn an_add_to_a_slot_a_dataset_name_cannot_hold_is_refused_before_any_record_is_written() {
    // What: the fixture root is one empty folder of this test's own.
    let root: PathBuf = crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::fixture(
        "route-gate-a-slot-a-dataset-name-cannot-hold",
    );
    // What: `common_dir` is the fixture's Git common directory,
    //       which is where the route's records and plans live.
    let common_dir: PathBuf = root.join(".git");
    // What: `create_dir_all` makes that folder so a later write into it would show.
    // Why:  a folder that never existed cannot say whether the refused add wrote into it.
    std::fs::create_dir_all(common_dir.as_path()).expect("the fixture's common directory is made");
    // What: the identity says this fixture is a main checkout whose common directory is the one above.
    let identity: WorktreeIdentity = WorktreeIdentity::MainWorktree {
        common_dir: common_dir.clone(),
        git_dir: common_dir.clone(),
        worktree_root: root.clone(),
    };
    // What: the destination is the last name `a;b` in the route's own worktrees folder.
    let destination: PathBuf = root.join(".claude").join("worktrees").join("a;b");
    // What: `expect_err` takes the refusal out of the `Result`.
    // Why:  the control has to fail when a `;` slot is served,
    //       and that panic is the failing assertion.
    let refusal: String =
        decide_the_routes_add(&identity, destination.as_path(), &the_designs_checkout())
            .expect_err("a `;` is no character a ZFS dataset name holds");
    // What: `contains` asks the sentence for the character, its code point and the way forward.
    assert!(refusal.contains("`;`"), "{refusal}");
    assert!(refusal.contains("U+003B"), "{refusal}");
    assert!(
        refusal.contains("a ZFS dataset name cannot hold"),
        "{refusal}"
    );
    assert!(refusal.contains("The add wrote nothing"), "{refusal}");
    assert!(refusal.contains("Ways forward:"), "{refusal}");
    // What: the record home the claim and the binding are written into is absent after the refusal.
    assert!(
        !home_folder(common_dir.as_path()).exists(),
        "the refused add wrote a record into {}",
        home_folder(common_dir.as_path()).display()
    );
    // What: the folder the removal's plans are filed in is absent after the refusal too.
    assert!(
        !plans_folder(common_dir.as_path()).exists(),
        "the refused add wrote a plan into {}",
        plans_folder(common_dir.as_path()).display()
    );
    monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove(root.as_path());
}

#[test]
fn the_slot_shape_is_the_worktrees_folder() {
    assert!(destination_is_the_routes_slot(
        Path::new(control_home("user", "Monochromatic")),
        Path::new(control_home(
            "user",
            "Monochromatic/.claude/worktrees/topic"
        ))
    ));
    assert!(!destination_is_the_routes_slot(
        Path::new(control_home("user", "Monochromatic")),
        Path::new(control_home("user", "Monochromatic/.claude/worktrees"))
    ));
    assert!(!destination_is_the_routes_slot(
        Path::new(control_home("user", "Monochromatic")),
        Path::new(control_home("user", "other/topic"))
    ));
}

/// A table that answers one mount for the checkout and nothing else.
struct OneMount {
    /// The dataset the checkout is on.
    dataset: String,
    /// The checkout's path.
    root: PathBuf,
}

impl MountedDatasets for OneMount {
    fn mounted_datasets(&self) -> Result<Vec<MountedDatasetInstance>, String> {
        return Ok(vec![MountedDatasetInstance {
            dataset: self.dataset.clone(),
            mount_point: self.root.clone(),
            root: PathBuf::from("/"),
        }]);
    }

    fn mount_holding(
        &self,
        path: &Path,
    ) -> Result<Option<MountHoldingAPath>, String> {
        return Ok(Some(MountHoldingAPath {
            dataset: if path.starts_with(self.root.as_path()) {
                Some(self.dataset.clone())
            } else {
                None
            },
            filesystem_type: String::from("zfs"),
            mount_point: self.root.clone(),
        }));
    }
}

#[test]
fn the_host_reads_reach_the_same_decision() {
    // The gate's own host reads need a real ZFS mount, so this control makes
    // the one answer a host test can make: a checkout on this test machine's
    // filesystem is not ZFS, and the route leaves the add to Git.
    let mounts: OneMount = OneMount {
        dataset: String::from("tank/ROOT/home/monochromatic-git-checkout"),
        root: PathBuf::from("/nonexistent-checkout-of-the-control"),
    };
    assert_eq!(
        the_routes_add(&a_main_checkout(), a_slot("topic").as_path(), &mounts)
            .expect("a tmpfs or ext4 checkout answers nothing"),
        None,
        "the control's own checkout is not on ZFS, so the route does not serve it"
    );
}

/// A mount table no control may read:
/// asking it for one fails the test.
/// Why:
///  A destination outside the route's own slot is no add this route serves,
///  and a table that fails when read proves the gate decided that before it read the machine.
struct ATableNoControlReads;

impl MountedDatasets for ATableNoControlReads {
    fn mounted_datasets(&self) -> Result<Vec<MountedDatasetInstance>, String> {
        panic!("the gate read the mount table before it compared the destination's shape");
    }

    fn mount_holding(
        &self,
        _path: &Path,
    ) -> Result<Option<MountHoldingAPath>, String> {
        panic!(
            "the gate read the mount at the destination before it compared the destination's shape"
        );
    }
}

/// What:
///  An add whose destination is outside the route's slot answers nothing
///  without a `statfs` and without reading the mount table.
/// Why:
///  Every add at any other path is this case,
///  and the checkout's filesystem kind costs a syscall that no destination outside the route can need.
///  On a fixture root that is no ZFS dataset this control passes without exercising the order,
///  because the filesystem kind answers first in that arm;
///  on this host's ZFS root it fails before the fix.
#[test]
fn an_add_outside_the_routes_slot_reads_no_mount_table() {
    let root: PathBuf =
        crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::fixture("route-gate-outside-the-slot");
    let identity: WorktreeIdentity = WorktreeIdentity::MainWorktree {
        common_dir: root.join(".git"),
        git_dir: root.join(".git"),
        worktree_root: root.clone(),
    };
    let destination: PathBuf = root.join("somewhere").join("topic");
    assert_eq!(
        the_routes_add(&identity, destination.as_path(), &ATableNoControlReads)
            .expect("a destination outside the route answers nothing"),
        None,
        "an add outside the route's slot is no add of this route"
    );
    monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove(root.as_path());
}
