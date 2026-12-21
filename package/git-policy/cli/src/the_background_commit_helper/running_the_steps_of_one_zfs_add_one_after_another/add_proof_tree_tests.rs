//! Controls for the settle's tree digest:
//! a write into a tree changes it,
//! a file added and then removed restores it,
//! and the kept-tree refusal names the slot,
//! the clone,
//! the snapshot and both ways out.

use super::{
    digest_of_the_tree,
    the_tree_is_kept_line,
};
use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::fixture;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove;
use std::path::PathBuf;

#[test]
fn a_write_changes_the_tree_digest_and_adding_then_removing_a_file_restores_it() {
    let root: PathBuf = fixture("proof-tree-digest");
    std::fs::create_dir_all(root.join("nested")).expect("the nested folder");
    std::fs::write(root.join("plain.txt"), b"plain\n").expect("the tracked file");
    let baseline: String = digest_of_the_tree(root.as_path()).expect("the tree digests");
    std::fs::write(root.join("extra.txt"), b"written by a person\n").expect("the added file");
    let added: String = digest_of_the_tree(root.as_path()).expect("the changed tree digests");
    assert_ne!(added, baseline, "a file added changes the tree's digest");
    std::fs::remove_file(root.join("extra.txt")).expect("the added file goes");
    let restored: String = digest_of_the_tree(root.as_path()).expect("the restored tree digests");
    assert_eq!(
        restored, baseline,
        "a file added and removed leaves the add's own tree"
    );
    std::thread::sleep(std::time::Duration::from_millis(5));
    std::fs::write(root.join("nested").join("plain.txt"), b"changed\n").expect("a written file");
    let written: String = digest_of_the_tree(root.as_path()).expect("the changed tree digests");
    assert_ne!(written, baseline, "a write changes the tree's digest");
    remove(root.as_path());
}

#[test]
fn the_kept_tree_refusal_names_the_slot_the_clone_the_snapshot_and_both_ways_out() {
    let slot: &str = "topic";
    let line: String = the_tree_is_kept_line(
        slot,
        PathBuf::from("/checkout/.claude/worktrees/topic").as_path(),
        "tank/clones/topic",
        "tank/checkout@git-worktree-clone-origin-0123456789abcdef0123456789abcdef",
        "the tree digest differs",
    );
    assert!(line.contains("/checkout/.claude/worktrees/topic"), "{line}");
    assert!(line.contains("tank/clones/topic"), "{line}");
    assert!(line.contains("tank/checkout@"), "{line}");
    assert!(line.contains("are kept"), "{line}");
    assert!(
        line.contains(&format!("run the add again at `{slot}`")),
        "{line}"
    );
    assert!(line.contains("modification time and change time"), "{line}");
    assert!(
        line.contains(&format!("git worktree remove --force -- {slot}")),
        "{line}"
    );
}
