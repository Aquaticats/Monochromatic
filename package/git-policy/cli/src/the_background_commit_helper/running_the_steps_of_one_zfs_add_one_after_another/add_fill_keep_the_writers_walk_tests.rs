//! Controls for the walk of a listed folder:
//! a folder that is gone gives no path and no error,
//! and a folder of nothing but folders holds nothing to keep.

use super::{
    holds_a_file,
    walk_a_listed_folder,
};
use crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_open::open_root;
use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::fixture;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove;
use std::path::PathBuf;

#[test]
fn a_listed_folder_that_is_gone_gives_no_path_and_no_error() {
    let root: PathBuf = fixture("walk-gone-folder");
    let opened = open_root(root.as_path()).expect("the clone root opens");
    let found: Vec<Vec<u8>> = walk_a_listed_folder(&opened, b"gone", &[])
        .expect("a listed folder that is gone is nothing to keep");
    assert!(found.is_empty(), "a folder that is gone gives no path");
    remove(root.as_path());
}

/// The checkout this program works on holds empty folders Git names as untracked (`.aws`):
/// set aside,
/// one of them stood in a cut-off add's trash and kept it from settling by itself.
#[test]
fn only_a_folder_with_a_file_or_a_link_below_it_holds_something_to_keep() {
    let root: PathBuf = fixture("walk-empty-folders");
    std::fs::create_dir_all(root.join("empty")).expect("an empty folder");
    std::fs::create_dir_all(root.join("nested/deep/deeper")).expect("folders of folders");
    std::fs::create_dir_all(root.join("written/deep")).expect("a folder with a file below");
    std::fs::write(root.join("written/deep/notes.txt"), b"notes\n").expect("a file");
    std::fs::create_dir_all(root.join("linked")).expect("a folder with a link");
    std::os::unix::fs::symlink("nowhere", root.join("linked/link")).expect("a link");
    std::fs::write(root.join("file.txt"), b"file\n").expect("a file of its own");
    let opened = open_root(root.as_path()).expect("the clone root opens");
    for (path, keeps) in [
        ("empty", false),
        ("nested", false),
        ("gone", false),
        ("written", true),
        ("linked", true),
        ("file.txt", true),
    ] {
        assert_eq!(
            holds_a_file(&opened, path.as_bytes()).expect("the look ends"),
            keeps,
            "{path}"
        );
    }
    remove(root.as_path());
}
