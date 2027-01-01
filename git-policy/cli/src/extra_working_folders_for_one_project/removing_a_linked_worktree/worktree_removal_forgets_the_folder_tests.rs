//! What:
//!  Controls of the one question asked before chromapm forgets a folder:
//!  whether a worktree stands there again.
//! Why:
//!  A removal the service ends late must not take the record of a worktree made since.

use super::a_worktree_stands_there_again;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::{
    fixture,
    remove,
};
use std::path::PathBuf;

/// A folder that is gone,
/// one with files a removal left,
/// and one a new worktree stands in.
#[test]
fn only_a_folder_with_a_git_entry_counts_as_a_worktree_again() {
    let parent: PathBuf = fixture("forget-a-folder-made-again");
    let folder: PathBuf = parent.join("topic");
    assert!(
        !a_worktree_stands_there_again(folder.as_path()),
        "a folder that is gone is forgotten"
    );
    std::fs::create_dir(folder.as_path()).expect("the folder");
    std::fs::write(folder.join("left.txt"), b"left\n").expect("a file a removal left");
    assert!(
        !a_worktree_stands_there_again(folder.as_path()),
        "a folder a removal left files in is forgotten"
    );
    std::fs::write(folder.join(".git"), b"gitdir: elsewhere\n").expect("the new worktree");
    assert!(
        a_worktree_stands_there_again(folder.as_path()),
        "a worktree made there since keeps its record"
    );
    remove(parent.as_path());
}
