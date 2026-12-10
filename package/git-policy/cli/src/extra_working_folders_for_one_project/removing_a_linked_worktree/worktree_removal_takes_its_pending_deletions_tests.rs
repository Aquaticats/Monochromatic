//! What:
//!  Controls for the names of the subvolumes this program leaves for its commit service to delete,
//!  which is what a walk below a worktree reads before it decides whether an entry is its own.
//! Why:
//!  A name is no proof of what stands at it,
//!  so the walk recognizes only the one shape `deleting_name` makes,
//!  and every other entry below the root is somebody's and is refused.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! expect(isALeavingName('cli-git-deleting-000000000001f5f7')).toBe(true);
//! ```

use super::*;
use crate::linux_file_and_disk_calls::fast_copies_and_swaps_on_linux::btrfs_folder_copy_calls::{
    subvolume_create_at,
    subvolume_id,
};
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::the_btrfs_fixture_root_a_run_states::btrfs_fixture;
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_holds_the_worktree::{
    Held,
    hold,
};
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_leaves_a_subvolume_for_the_service::deleting_name;
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_registry::Registration;
use std::fs::File;
use std::path::PathBuf;

/// What:
///  A name this program makes is recognized,
///  and every name that only looks like one is not.
/// Why:
///   A leftover is moved out of the worktree and recorded for the service,
/// and a name that is not exactly the one
///  `deleting_name` makes must stay a volume the removal refuses rather than one it moves
///  (a review finding,
/// F4).
#[test]
fn a_leaving_name_is_the_one_this_program_makes() {
    let mine: &str = "cli-git-deleting-000000000001f5f7";
    assert!(
        is_a_leaving_name(Path::new(mine)),
        "the name a hand-over makes is this program's"
    );
    assert!(
        is_a_leaving_name(Path::new(format!("/w/{mine}").as_str())),
        "the folder above it is no part of the name"
    );
    for other in [
        "cli-git-deleting-0000000000001f5f7",
        "cli-git-deleting-000000000001f5f",
        "cli-git-deleting-0000000000001f5g",
        "cli-git-deleting-",
        "cli-git-deleting-000000000001F5F7",
        "cli-git-deleted-000000000001f5f7",
        "removing-00000000-0000-0000-0000-000000000000",
    ] {
        assert!(
            !is_a_leaving_name(Path::new(other)),
            "{other} is not a name this program makes"
        );
    }
}

/// What:
///  A subvolume whose name is the shape a removal leaves,
///  and whose digits are another subvolume's id,
///  is somebody else's:
///  it is refused with every other volume below the root and named,
///  while this program's own leftover beside it is taken out of the tree.
/// Why:
///   A person can read a subvolume's id (`btrfs subvolume show`) and name a directory after it,
///  and nothing else about the name proves who renamed the directory.
///  A walk that took the name for proof renamed the person's subvolume into the registration's own
///  folder,
///  where the commit service destroys it,
///  and a destroy cannot be undone:
///  every file of theirs went with one line at most.
///  This program's own leftover is the one the name spells exactly,
///  and it is taken out of the tree as before,
///  so the control shows both answers of one walk.
#[test]
fn a_subvolume_whose_name_spells_another_id_is_left_where_it_stands() {
    let Some(root): Option<PathBuf> = btrfs_fixture("pending-deletions-another-id") else {
        return;
    };
    let common: PathBuf = root.join("common");
    std::fs::create_dir_all(common.join("worktrees/wt")).expect("the administrative directory");
    let target: PathBuf = root.join("wt");
    subvolume_create_at(target.as_path()).expect("the worktree's subvolume");
    // The person's own subvolume, named after a subvolume's id that is not its own.
    let elsewhere: PathBuf = root.join("elsewhere");
    subvolume_create_at(elsewhere.as_path()).expect("another subvolume");
    let other: File = File::open(elsewhere.as_path()).expect("the other subvolume");
    let other_id: u64 = subvolume_id(&other, elsewhere.as_path()).expect("its id");
    let theirs: PathBuf = target.join(format!("{DELETING_PREFIX}{other_id:016x}"));
    subvolume_create_at(theirs.as_path()).expect("a subvolume at a name of the leaving shape");
    std::fs::write(
        theirs.join("kept.txt"),
        b"every byte of it is the person's\n",
    )
    .expect("a file of theirs");
    // This program's own leftover: a subvolume whose name spells its own id.
    let mine_unnamed: PathBuf = target.join("not-yet-a-leaving-name");
    subvolume_create_at(mine_unnamed.as_path()).expect("this program's subvolume");
    let own: File = File::open(mine_unnamed.as_path()).expect("its handle");
    let own_id: u64 = subvolume_id(&own, mine_unnamed.as_path()).expect("its id");
    let mine: PathBuf = target.join(deleting_name(own_id));
    std::fs::rename(mine_unnamed.as_path(), mine.as_path()).expect("the name a hand-over gives it");
    let registration: Registration = Registration {
        id: std::ffi::OsString::from("wt"),
        admin: common.join("worktrees/wt"),
        worktrees: common.join("worktrees"),
        gitdir_text: Vec::new(),
    };
    let held: Held = hold(target.as_path(), &registration).expect("the worktree is held");
    let answer: VolumesBelow =
        take_the_pending_deletions_below(common.as_path(), &held, target.as_path())
            .expect("the walk answers");
    let VolumesBelow::Foreign(found) = answer else {
        panic!("the person's subvolume is refused with every other volume: {answer:?}");
    };
    assert_eq!(found.path, theirs, "the volume the walk refuses is theirs");
    assert_eq!(
        std::fs::read(theirs.join("kept.txt")).expect("their file is still there"),
        b"every byte of it is the person's\n",
        "nothing of their subvolume moved"
    );
    assert!(
        !mine.exists(),
        "this program's own leftover, whose name spells its own id, is taken out of the tree"
    );
    remove(root.as_path());
}
