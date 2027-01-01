//! Controls for one path moved into the trash:
//! a path gone between the list and the move is passed over and the next is moved.

use super::set_aside_one;
use crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_directory_chain::DirectoryChain;
use crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_identity::ObjectId;
use crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_open::{
    open_directory_at,
    open_root,
};
use crate::linux_file_and_disk_calls::the_names_a_trash_shares_and_the_manifest_it_records::worktree_trash_manifest::TrashManifest;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove;
use std::ffi::OsStr;
use std::path::PathBuf;

#[test]
fn a_path_gone_between_the_list_and_the_move_is_passed_over_and_the_next_moves_to_set_aside() {
    let root: PathBuf = fixture("move-gone-path");
    let clone: PathBuf = root.join("clone");
    let trash_path: PathBuf = clone.join(".claude").join("cli-git-trash").join("t");
    std::fs::create_dir_all(trash_path.as_path()).expect("the trash folder");
    std::fs::write(clone.join("b.txt"), b"next bytes\n").expect("the next file");
    let opened = open_root(clone.as_path()).expect("the clone root opens");
    let claude = open_directory_at(&opened, OsStr::new(".claude")).expect("the claude folder");
    let parent = open_directory_at(&claude, OsStr::new("cli-git-trash")).expect("the trash parent");
    let trash = open_directory_at(&parent, OsStr::new("t")).expect("the trash folder");
    let mut manifest: TrashManifest = TrashManifest {
        name: String::from("t"),
        trash: ObjectId {
            device: 0,
            inode: 0,
            birth: None,
        },
        entries: Vec::new(),
        kept: true,
        copied_git: None,
        inherited: 0,
        written_indices: Box::default(),
    };
    let Ok(mut chain) = DirectoryChain::new(&opened) else {
        panic!("the clone root is walked");
    };
    let gone: bool = set_aside_one(
        (&trash, &mut manifest),
        &mut chain,
        clone.as_path(),
        b"a.txt",
    )
    .expect("a path that is gone is no failure");
    assert!(!gone, "a path that is gone is not moved");
    let moved: bool = set_aside_one(
        (&trash, &mut manifest),
        &mut chain,
        clone.as_path(),
        b"b.txt",
    )
    .expect("the next path moves");
    assert!(moved, "the next path is moved");
    assert_eq!(manifest.entries.len(), 1, "one entry for the moved path");
    assert!(
        !clone.join("b.txt").exists(),
        "the next path left the worktree"
    );
    assert_eq!(
        std::fs::read(trash_path.join("d0")).expect("the moved bytes"),
        b"next bytes\n"
    );
    let manifest_text: String =
        std::fs::read_to_string(trash_path.join(".manifest")).expect("the trash's manifest");
    assert!(
        manifest_text.split(';').any(|part| return part == "w0"),
        "the manifest names the moved path's entry as a writer's: {manifest_text}"
    );
    remove(root.as_path());
}
