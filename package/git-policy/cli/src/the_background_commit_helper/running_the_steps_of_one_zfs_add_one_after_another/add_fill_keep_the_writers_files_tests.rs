//! Controls for the paths written below an inherited untracked path:
//! a new file below one and a changed inherited file are set aside,
//! and an unchanged inherited file stays for the clean.

use super::super::add_fill_keep_the_writers_commit::TheCommitCheckedOut;
use super::{
    differing_paths_between,
    set_aside_paths,
};
use crate::reading_what_git_saved_on_disk::finding_the_git_folders::repo_read_object_format::ObjectFormat;
use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::with_no_account_setting::git;
use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::fixture_repository_makers::repository;
use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::fixture;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove;
use std::path::PathBuf;

/// A fixture folder holding an empty clone and an empty snapshot beside it.
fn a_clone_beside_its_snapshot(name: &str) -> (PathBuf, PathBuf, PathBuf) {
    let root: PathBuf = fixture(name);
    let clone: PathBuf = root.join("clone");
    let snapshot: PathBuf = root.join("snapshot");
    std::fs::create_dir_all(clone.as_path()).expect("the clone folder");
    std::fs::create_dir_all(snapshot.as_path()).expect("the snapshot folder");
    return (root, clone, snapshot);
}

/// Write one snapshot file and hard-link it into the clone,
/// as a ZFS clone shares the snapshot's inode and facts.
fn an_inherited_file(
    snapshot: &std::path::Path,
    clone: &std::path::Path,
    relative: &str,
    bytes: &[u8],
) {
    let source: PathBuf = snapshot.join(relative);
    let inherited: PathBuf = clone.join(relative);
    std::fs::create_dir_all(source.parent().expect("the snapshot parent"))
        .expect("the snapshot parent");
    std::fs::create_dir_all(inherited.parent().expect("the clone parent"))
        .expect("the clone parent");
    std::fs::write(source.as_path(), bytes).expect("the snapshot file");
    std::fs::hard_link(source.as_path(), inherited.as_path()).expect("the inherited clone file");
}

/// A commit that no repository holds,
/// so no file equals one of its files.
fn no_commit() -> TheCommitCheckedOut<'static> {
    return TheCommitCheckedOut::of(
        std::path::Path::new("/no-repository"),
        "",
        ObjectFormat::Sha1,
    );
}

/// The trash path of the first kept entry.
fn first_kept() -> String {
    return crate::linux_file_and_disk_calls::the_names_a_trash_shares_and_the_manifest_it_records::worktree_trash_manifest::entry_name(0);
}

#[test]
fn a_new_file_below_an_inherited_untracked_folder_is_set_aside() {
    let (root, clone, snapshot) = a_clone_beside_its_snapshot("keep-inherited-new");
    an_inherited_file(
        snapshot.as_path(),
        clone.as_path(),
        "loose/unchanged.txt",
        b"from the source\n",
    );
    std::fs::write(clone.join("loose/new.txt"), b"written during the add\n").expect("the new file");
    let listed: Vec<Vec<u8>> = vec![b"loose".to_vec()];
    let paths: Vec<Vec<u8>> = differing_paths_between(
        (clone.as_path(), &[snapshot.as_path()]),
        &no_commit(),
        &[],
        listed.as_slice(),
        &[],
    )
    .expect("the clone is read");
    assert_eq!(paths, vec![b"loose/new.txt".to_vec()]);
    let manifest = set_aside_paths(clone.as_path(), None, paths.as_slice())
        .expect("the new file is set aside")
        .expect("one trash stands");
    assert!(!clone.join("loose/new.txt").exists());
    assert!(clone.join("loose/unchanged.txt").exists());
    assert_eq!(
        std::fs::read(
            clone
                .join(".claude")
                .join("cli-git-trash")
                .join(manifest.name.as_str())
                .join(first_kept())
        )
        .expect("the kept bytes"),
        b"written during the add\n"
    );
    remove(root.as_path());
}

#[test]
fn a_changed_inherited_untracked_file_is_set_aside() {
    let (root, clone, snapshot) = a_clone_beside_its_snapshot("keep-inherited-changed");
    std::fs::write(snapshot.join("notes.txt"), b"from the source\n").expect("the snapshot file");
    std::fs::write(clone.join("notes.txt"), b"changed during the add\n")
        .expect("the changed clone file");
    let listed: Vec<Vec<u8>> = vec![b"notes.txt".to_vec()];
    let paths: Vec<Vec<u8>> = differing_paths_between(
        (clone.as_path(), &[snapshot.as_path()]),
        &no_commit(),
        &[],
        listed.as_slice(),
        &[],
    )
    .expect("the clone is read");
    assert_eq!(paths, vec![b"notes.txt".to_vec()]);
    let manifest = set_aside_paths(clone.as_path(), None, paths.as_slice())
        .expect("the changed file is set aside")
        .expect("one trash stands");
    assert!(!clone.join("notes.txt").exists());
    assert_eq!(
        std::fs::read(
            clone
                .join(".claude")
                .join("cli-git-trash")
                .join(manifest.name.as_str())
                .join(first_kept())
        )
        .expect("the kept bytes"),
        b"changed during the add\n"
    );
    remove(root.as_path());
}

#[test]
fn an_unchanged_inherited_untracked_file_stays_for_the_clean() {
    let (root, clone, snapshot) = a_clone_beside_its_snapshot("keep-inherited-same");
    an_inherited_file(
        snapshot.as_path(),
        clone.as_path(),
        "notes.txt",
        b"from the source\n",
    );
    let listed: Vec<Vec<u8>> = vec![b"notes.txt".to_vec()];
    let paths: Vec<Vec<u8>> = differing_paths_between(
        (clone.as_path(), &[snapshot.as_path()]),
        &no_commit(),
        &[],
        listed.as_slice(),
        &[],
    )
    .expect("the clone is read");
    assert!(paths.is_empty());
    assert_eq!(
        set_aside_paths(clone.as_path(), None, paths.as_slice())
            .expect("nothing is moved")
            .map(|manifest| return manifest.name),
        None
    );
    assert!(clone.join("notes.txt").exists());
    remove(root.as_path());
}

/// An add whose root half does not mount the origin snapshot asks the checkout the snapshot was taken of,
/// whose files are the same objects.
#[test]
fn an_unchanged_inherited_file_stays_when_no_snapshot_is_mounted() {
    let (root, clone, checkout) = a_clone_beside_its_snapshot("keep-inherited-no-mount");
    an_inherited_file(
        checkout.as_path(),
        clone.as_path(),
        "loose/unchanged.txt",
        b"from the source
",
    );
    std::fs::write(
        clone.join("loose/new.txt"),
        b"written during the add
",
    )
    .expect("the new file");
    let listed: Vec<Vec<u8>> = vec![b"loose".to_vec()];
    let paths: Vec<Vec<u8>> = differing_paths_between(
        (
            clone.as_path(),
            &[root.join("no-mount").as_path(), checkout.as_path()],
        ),
        &no_commit(),
        &[],
        listed.as_slice(),
        &[],
    )
    .expect("the clone is read");
    assert_eq!(paths, vec![b"loose/new.txt".to_vec()]);
    remove(root.as_path());
}

/// What:
///  A file of the commit being checked out that the restore wrote below a folder untracked in the source
///  is nobody's work,
///  and a file beside it with other bytes is.
/// Why:
///  A repeated add meets the files its first restore wrote,
///  and the folder they stand in can be one the source had untracked.
#[test]
fn a_file_of_the_commit_below_an_inherited_untracked_folder_stays() {
    let (root, clone, snapshot) = a_clone_beside_its_snapshot("keep-inherited-of-the-commit");
    let main: PathBuf = repository(root.as_path(), "main");
    std::fs::create_dir_all(main.join("loose")).expect("the folder the commit tracks");
    std::fs::write(
        main.join("loose/tracked.txt"),
        b"the commit's bytes
",
    )
    .expect("the file of the commit");
    git(main.as_path(), &["add", "--", "loose/tracked.txt"]);
    git(
        main.as_path(),
        &["commit", "--quiet", "--message=the folder is tracked"],
    );
    let head: String = String::from_utf8(git(main.as_path(), &["rev-parse", "HEAD"]).stdout)
        .expect("an object name is text");
    an_inherited_file(
        snapshot.as_path(),
        clone.as_path(),
        "loose/unchanged.txt",
        b"from the source
",
    );
    std::fs::write(
        clone.join("loose/tracked.txt"),
        b"the commit's bytes
",
    )
    .expect("the restored file");
    std::fs::write(
        clone.join("loose/new.txt"),
        b"written during the add
",
    )
    .expect("the new file");
    let common: PathBuf = main.join(".git");
    let paths: Vec<Vec<u8>> = differing_paths_between(
        (clone.as_path(), &[snapshot.as_path()]),
        &TheCommitCheckedOut::of(common.as_path(), head.as_str(), ObjectFormat::Sha1),
        &[],
        &[b"loose".to_vec()],
        &[],
    )
    .expect("the clone is read");
    assert_eq!(paths, vec![b"loose/new.txt".to_vec()]);
    remove(root.as_path());
}

/// What:
///  An untracked file the main checkout held at the snapshot,
///  written after the add listed its untracked files,
///  is nobody's write and goes the way the other untracked files go.
/// Why:
///  The clone took it over from the snapshot,
///  so the clean removes it and it is never recorded as written in the trash.
#[test]
fn an_untracked_file_written_after_the_listing_and_before_the_snapshot_is_not_set_aside() {
    let (root, clone, snapshot) = a_clone_beside_its_snapshot("keep-inherited-late");
    an_inherited_file(
        snapshot.as_path(),
        clone.as_path(),
        "late.txt",
        b"written before the snapshot\n",
    );
    let listed: Vec<Vec<u8>> = vec![b"late.txt".to_vec()];
    let paths: Vec<Vec<u8>> = differing_paths_between(
        (clone.as_path(), &[snapshot.as_path()]),
        &no_commit(),
        &[],
        listed.as_slice(),
        &[],
    )
    .expect("the clone is read");
    assert!(
        paths.is_empty(),
        "the file came from the snapshot, not a writer: {:?}",
        paths
    );
    remove(root.as_path());
}

/// What:
///  A file the checkout changed after the snapshot was taken stays as the snapshot holds it,
///  and only a fill that left the snapshot out sets it aside.
/// Why:
///  The snapshot is the place that answers truly for what the clone took from it,
///  while the live checkout changes from other sessions.
#[test]
fn a_file_the_checkout_changed_after_the_snapshot_is_not_set_aside() {
    let (root, clone, snapshot) = a_clone_beside_its_snapshot("keep-inherited-changed-after");
    an_inherited_file(
        snapshot.as_path(),
        clone.as_path(),
        "notes.txt",
        b"written before the snapshot\n",
    );
    let checkout: PathBuf = root.join("checkout");
    std::fs::create_dir_all(checkout.as_path()).expect("the checkout folder");
    std::fs::write(checkout.join("notes.txt"), b"changed in the checkout after the snapshot\n")
        .expect("the checkout file");
    let listed: Vec<Vec<u8>> = vec![b"notes.txt".to_vec()];
    let kept: Vec<Vec<u8>> = differing_paths_between(
        (
            clone.as_path(),
            &[snapshot.as_path(), checkout.as_path()],
        ),
        &no_commit(),
        &[],
        listed.as_slice(),
        &[],
    )
    .expect("the clone is read");
    assert!(
        kept.is_empty(),
        "the snapshot answers for the file the clone took from it: {:?}",
        kept
    );
    let without_snapshot: Vec<Vec<u8>> = differing_paths_between(
        (clone.as_path(), &[checkout.as_path()]),
        &no_commit(),
        &[],
        listed.as_slice(),
        &[],
    )
    .expect("the clone is read without the snapshot");
    assert_eq!(
        without_snapshot,
        vec![b"notes.txt".to_vec()],
        "leaving the snapshot out sets the snapshot's own file aside as a writer's"
    );
    remove(root.as_path());
}
