//! Controls of the emptying that are decided below the handler:
//! which object the manifest's name must still hold when it is unlinked.

use crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_identity::identity_at;
use crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_names::plain_components;
use crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_open::{
    open_directory_at,
    open_root,
};
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::{
    remove,
};
use crate::linux_file_and_disk_calls::the_names_a_trash_shares_and_the_manifest_it_records::the_names_and_the_manifest_of_the_trash::MANIFEST_FILE_NAME;
use crate::linux_file_and_disk_calls::the_names_a_trash_shares_and_the_manifest_it_records::the_names_and_the_manifest_of_the_trash::TRASH_PARENT;
use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_trash_dispose_after_the_entries::remove_the_manifest;
use std::ffi::OsStr;
use std::path::{
    Path,
    PathBuf,
};

/// The trash `name` below the trash parent of `root`,
/// opened the way the emptying opens one.
fn opened(
    root: &Path,
    name: &str,
) -> std::fs::File {
    let held: std::fs::File = open_root(root).expect("the root");
    let names = plain_components(Path::new(TRASH_PARENT)).expect("a plain parent");
    let mut parent: std::fs::File = held;
    for part in names {
        parent = open_directory_at(&parent, part.as_os_str()).expect("the trash parent");
    }
    return open_directory_at(&parent, OsStr::new(name)).expect("the trash");
}

/// A trash directory `name` below the trash parent of `root` with a file of the manifest's name in it,
/// and that file's identity.
fn trash_with_a_manifest(
    root: &Path,
    name: &str,
) -> crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_identity::ObjectId{
    let trash: PathBuf = root.join(TRASH_PARENT).join(name);
    std::fs::create_dir_all(trash.as_path()).expect("a trash");
    std::fs::write(trash.join(MANIFEST_FILE_NAME), b"0:1:0\n").expect("a manifest");
    let held: std::fs::File = opened(root, name);
    return read_identity(&held);
}

/// The identity of the file at the manifest's name in `trash`.
fn read_identity(trash: &std::fs::File) -> crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_identity::ObjectId{
    return match identity_at(trash, OsStr::new(MANIFEST_FILE_NAME)) {
        Ok(found) => found,
        Err(error) => panic!("the manifest's name cannot be examined: {error}"),
    };
}

/// What:
///  The manifest's name is unlinked only while it still holds the object that was read,
///  so a file another process moved onto it is kept and reported.
/// Why:
///   The look that proves the file is the trash's manifest and the unlink are two steps,
/// and nothing in the kernel makes them one;
/// a file renamed onto the name between them is a file the emptying never read,
///  so it is left where it is and the trash directory with it,
/// which is what the code promises for anything it cannot prove it made.
#[test]
fn a_manifest_replaced_before_the_removal_is_kept_and_reported() {
    let root: PathBuf = fixture("trash-manifest-replaced");
    let name: String = "c".repeat(40);
    let read: crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_identity::ObjectId =
        trash_with_a_manifest(root.as_path(), name.as_str());
    let trash: std::fs::File = opened(root.as_path(), name.as_str());
    let inside: PathBuf = root.join(TRASH_PARENT).join(name.as_str());
    // The interleaving: another process renames its own file onto the name after the read.
    let replacement: PathBuf = root.join("replacement");
    std::fs::write(replacement.as_path(), b"somebody else's bytes\n").expect("a replacement");
    std::fs::rename(replacement.as_path(), inside.join(MANIFEST_FILE_NAME))
        .expect("the rename onto the name");
    let outcome = remove_the_manifest(&trash, inside.as_path(), read);
    assert!(
        outcome.is_err(),
        "a file that was never read is not removed, and the call answered {outcome:?}"
    );
    assert!(
        inside.join(MANIFEST_FILE_NAME).is_file(),
        "the replacement stays"
    );
    remove(root.as_path());
}

/// What:
///  The file the read examined goes,
///  which is the ordinary emptying.
/// Why:
///   A control that only ever refuses would pass while the emptying never removed a manifest at all.
#[test]
fn the_manifest_the_read_examined_is_removed() {
    let root: PathBuf = fixture("trash-manifest-removed");
    let name: String = "b".repeat(40);
    let read: crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_identity::ObjectId =
        trash_with_a_manifest(root.as_path(), name.as_str());
    let trash: std::fs::File = opened(root.as_path(), name.as_str());
    let inside: PathBuf = root.join(TRASH_PARENT).join(name.as_str());
    remove_the_manifest(&trash, inside.as_path(), read)
        .expect("the file the read examined is removed");
    assert!(
        std::fs::symlink_metadata(inside.join(MANIFEST_FILE_NAME)).is_err(),
        "and the name is free"
    );
    remove(root.as_path());
}

/// What:
///  The directory a worktree's `.git` pointer file names is the one Git reads from it,
///  and a directory that is only that name plus a space is not the record's Git directory.
/// Why:
///   Git removes only the carriage returns and line feeds at the file's end
///   (`read_gitfile_raw` in `setup.c`),
///   so a space at the end of a name is part of the name.
///   A reader that trimmed it read `<git_dir> ` as `<git_dir>`,
///   and accepted the trash of a worktree whose pointer names a directory the record does not hold.
///   That is the one thing this proof exists to refuse (issue 6411).
///   The proof's own words name both paths,
///  so the refusal below is what a person reads.
#[test]
fn a_pointer_naming_a_directory_a_space_away_is_no_pointer_into_the_record() {
    // What:     the record's Git directory, and a directory beside it whose name is that one plus a space.
    // Why:      the two are different directories, and only the first is the record's.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const gitDir = join(root, 'repository/.git'); const beside = join(root, 'repository/.git ');
    // ```
    let root: PathBuf = fixture("trash-pointer-space");
    let git_dir: PathBuf = root.join("repository/.git");
    std::fs::create_dir_all(git_dir.as_path()).expect("the record's Git directory");
    let beside: PathBuf = root.join("repository/.git ");
    std::fs::create_dir_all(beside.as_path())
        .expect("a directory whose name is that one plus a space");
    // What:     the worktree whose pointer names the directory beside the record's.
    // Why:      the pointer is Git's own file, so it is written as Git's writer writes it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const worktree = join(root, 'worktree'); mkdirSync(worktree); writeFileSync(join(worktree, '.git'), `gitdir: ${beside}\n`);
    // ```
    let worktree: PathBuf = root.join("worktree");
    std::fs::create_dir_all(worktree.as_path()).expect("the worktree");
    std::fs::write(
        worktree.join(".git"),
        format!("gitdir: {}\n", beside.display()).as_bytes(),
    )
    .expect("the pointer Git writes");
    let held: std::fs::File = open_root(worktree.as_path()).expect("the worktree held open");
    let refused =
        crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_trash_dispose_the_worktree_is_the_recorded_one::verify_association(
            &held,
            worktree.as_path(),
            git_dir.as_path(),
        );
    let reason: String = refused.expect_err("a directory beside the record's is not the record's");
    assert!(
        reason.contains(beside.to_str().expect("a fixture path of text"))
            && reason.contains("left alone"),
        "the refusal names the directory the pointer names and what it leaves alone: {reason}"
    );
    remove(root.as_path());
}
