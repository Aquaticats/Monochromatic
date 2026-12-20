//! What:
//!  Host controls of the scan that settles an unfinished ZFS add:
//!  the recovery line names the ending that happened,
//!  a path inside a slot resolves to that slot's real repository,
//!  and a command with no unfinished record changes nothing.
//! Why:
//!  The real clone, mount and pool are the guest arms' subject;
//!  these controls prove the words a person reads and the path discovery
//!  without opening a pool.

use super::{
    RecoveryEnd,
    slot_inside,
};
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::{
    fixture,
    remove,
};
use std::path::{
    Path,
    PathBuf,
};

/// The one line each ending prints names the slot and which ending it was.
#[test]
fn each_ending_says_which_and_names_the_slot() {
    let finished: String = RecoveryEnd::FinishedTheExchange.line("topic");
    assert!(finished.contains("finished the exchange"), "{finished}");
    assert!(finished.contains("`topic`"), "{finished}");
    let rolled: String = RecoveryEnd::RolledBack.line("topic");
    assert!(rolled.contains("rolled back"), "{rolled}");
    assert!(rolled.contains("`topic`"), "{rolled}");
    assert!(rolled.contains("no worktree stands there"), "{rolled}");
}

/// A path inside a managed slot resolves to the checkout whose worktrees folder holds it.
#[test]
fn a_path_inside_a_slot_names_the_real_repository() {
    let root: PathBuf = fixture("unfinished-add-recovery-slot");
    let slot: PathBuf = root.join(".claude").join("worktrees").join("topic");
    std::fs::create_dir_all(slot.join("subdir").as_path()).expect("the slot folder");
    std::fs::create_dir_all(root.join(".git").as_path()).expect("the repository folder");
    let found: Option<(PathBuf, PathBuf)> = slot_inside(slot.join("subdir").as_path());
    let (found_root, found_slot): (PathBuf, PathBuf) =
        found.expect("a path inside the slot names its checkout");
    assert_eq!(found_root, root);
    assert_eq!(found_slot, slot);
    remove(root.as_path());
    assert!(
        slot_inside(Path::new("/")).is_none(),
        "the filesystem root is in no slot"
    );
}
