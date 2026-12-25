// What:     Tests of which listed folder the saved song's folder is.
//
// In TS you'd write (pseudocode):
// ```ts
// // restore_page_plan.test.ts
// ```
use super::listed_as;
use crate::refresh_test_support::TempTree;
use std::path::PathBuf;

/// The drive decides that two spellings are one folder.
#[test]
fn a_folder_saved_in_other_letters_is_the_listed_one() {
    let tree = TempTree::new("listed-in-other-letters");
    let listed: PathBuf = tree.path("music/Album");
    let other: PathBuf = tree.path("music/Other");
    std::fs::create_dir_all(&listed).expect("the folder is made");
    std::fs::create_dir_all(&other).expect("the folder is made");
    let saved: PathBuf = tree.path("music/ALBUM");
    // A drive that minds letter case has no such folder, so a link stands in for one that does not.
    #[cfg(unix)]
    if !saved.exists() {
        std::os::unix::fs::symlink(&listed, &saved).expect("the link is made");
    }
    let subdirs: Vec<PathBuf> = vec![other, listed.clone()];
    assert_eq!(listed_as(&saved, &subdirs), Some(listed.as_path()));
}

/// A drive that minds letter case can hold two folders whose names differ in nothing else.
#[test]
fn two_folders_that_differ_in_letter_case_alone_stay_two() {
    let tree = TempTree::new("two-in-other-letters");
    let listed: PathBuf = tree.path("music/Album");
    let saved: PathBuf = tree.path("music/ALBUM");
    std::fs::create_dir_all(&listed).expect("the folder is made");
    if saved.exists() {
        // This drive ignores letter case and cannot hold both.
        return;
    }
    std::fs::create_dir_all(&saved).expect("the folder is made");
    let subdirs: Vec<PathBuf> = vec![listed];
    assert_eq!(listed_as(&saved, &subdirs), None);
}
