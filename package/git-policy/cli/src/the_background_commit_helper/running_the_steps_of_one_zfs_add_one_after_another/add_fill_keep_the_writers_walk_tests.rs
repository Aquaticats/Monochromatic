//! Controls for the walk of a listed folder:
//! a folder that is gone gives no path and no error.

use super::walk_a_listed_folder;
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
