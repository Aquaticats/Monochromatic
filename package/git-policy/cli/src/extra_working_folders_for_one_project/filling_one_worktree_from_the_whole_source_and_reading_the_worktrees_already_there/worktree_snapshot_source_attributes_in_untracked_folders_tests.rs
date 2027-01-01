//! What:
//!  Controls for the search of the wholly untracked folders.
//! Why:
//!  A search that answers "no" where a `.gitattributes` file stands would let a restore run under rules it never saw,
//!  so each shape Git can list the file in has a control,
//!  and so has each way the search gives up.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // expect(mayHold(root, ['loose/'])).toBe(true);
//! ```

use super::{
    ENTRIES_SEARCHED_BEFORE_GIT_IS_ASKED,
    an_untracked_folder_may_hold_an_attributes_file,
};
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::{
    remove,
};
use std::path::{
    Path,
    PathBuf,
};

/// Make `path` below `root`,
/// with the folders above it,
/// as a file of one line.
fn file_at(
    root: &Path,
    path: &str,
) {
    let file: PathBuf = root.join(path);
    std::fs::create_dir_all(file.parent().expect("a folder above the file")).expect("the folders");
    std::fs::write(file, b"* text\n").expect("the file");
}

/// The answer for the one listed name `name` below `root`,
/// under the bound the program uses.
fn may_hold(
    root: &Path,
    name: &str,
) -> bool {
    return an_untracked_folder_may_hold_an_attributes_file(
        root,
        &[name.as_bytes().to_vec()],
        ENTRIES_SEARCHED_BEFORE_GIT_IS_ASKED,
    );
}

/// A file of the name is found however deep it stands,
/// and so is a folder or a link of the name,
/// which only Git judges.
#[test]
fn an_entry_of_the_name_is_found_below_a_listed_folder() {
    let root: PathBuf = fixture("untracked-attributes-found");
    file_at(root.as_path(), "deep/a/b/c/.gitattributes");
    assert!(may_hold(root.as_path(), "deep/"));
    file_at(root.as_path(), "folder/.gitattributes/inside");
    assert!(may_hold(root.as_path(), "folder/"));
    std::fs::create_dir(root.join("link")).expect("the folder");
    std::os::unix::fs::symlink("nowhere", root.join("link/.gitattributes")).expect("the link");
    assert!(may_hold(root.as_path(), "link/"));
    remove(root.as_path());
}

/// Nothing of the name below the listed folders is the answer that saves a Git start:
/// a near name,
/// a file below a `.git` folder,
/// a folder reached only through a link,
/// and a listed name that is a file.
#[test]
fn folders_without_an_entry_of_the_name_are_answered_without_git() {
    let root: PathBuf = fixture("untracked-attributes-none");
    file_at(root.as_path(), "near/.gitattributes.bak");
    file_at(root.as_path(), "near/.GitAttributes");
    file_at(root.as_path(), "near/.git/info/.gitattributes");
    file_at(root.as_path(), "elsewhere/.gitattributes");
    std::os::unix::fs::symlink("../elsewhere", root.join("near/link")).expect("the link");
    assert!(!may_hold(root.as_path(), "near/"));
    assert!(!may_hold(root.as_path(), "elsewhere/.gitattributes"));
    assert!(!an_untracked_folder_may_hold_an_attributes_file(
        root.as_path(),
        &[],
        ENTRIES_SEARCHED_BEFORE_GIT_IS_ASKED,
    ));
    remove(root.as_path());
}

/// A search that cannot read a folder,
/// or would read more entries than its bound,
/// leaves the question to Git.
#[test]
fn a_search_that_cannot_tell_asks_git() {
    let root: PathBuf = fixture("untracked-attributes-cannot-tell");
    assert!(may_hold(root.as_path(), "no-such-folder/"));
    let held: [&str; 3] = ["many/first", "many/second", "many/third"];
    for path in held {
        file_at(root.as_path(), path);
    }
    let listed: [Vec<u8>; 1] = [b"many/".to_vec()];
    assert!(an_untracked_folder_may_hold_an_attributes_file(
        root.as_path(),
        &listed,
        held.len() - 1,
    ));
    assert!(!an_untracked_folder_may_hold_an_attributes_file(
        root.as_path(),
        &listed,
        held.len(),
    ));
    remove(root.as_path());
}
