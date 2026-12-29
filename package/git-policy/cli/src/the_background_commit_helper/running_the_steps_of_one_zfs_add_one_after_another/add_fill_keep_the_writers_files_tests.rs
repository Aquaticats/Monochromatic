//! Controls for the paths written below an inherited untracked path:
//! a new file below one and a changed inherited file are set aside,
//! and an unchanged inherited file stays for the clean.

use super::{
    differing_paths_between,
    set_aside_paths,
};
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
    let baseline: Vec<Vec<u8>> = vec![b"loose/".to_vec()];
    let listed: Vec<Vec<u8>> = vec![b"loose".to_vec()];
    let paths: Vec<Vec<u8>> = differing_paths_between(
        (clone.as_path(), &[snapshot.as_path()]),
        &[],
        baseline.as_slice(),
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
    let baseline: Vec<Vec<u8>> = vec![b"notes.txt".to_vec()];
    let listed: Vec<Vec<u8>> = vec![b"notes.txt".to_vec()];
    let paths: Vec<Vec<u8>> = differing_paths_between(
        (clone.as_path(), &[snapshot.as_path()]),
        &[],
        baseline.as_slice(),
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
    let baseline: Vec<Vec<u8>> = vec![b"notes.txt".to_vec()];
    let listed: Vec<Vec<u8>> = vec![b"notes.txt".to_vec()];
    let paths: Vec<Vec<u8>> = differing_paths_between(
        (clone.as_path(), &[snapshot.as_path()]),
        &[],
        baseline.as_slice(),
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
    let baseline: Vec<Vec<u8>> = vec![b"loose/".to_vec()];
    let listed: Vec<Vec<u8>> = vec![b"loose".to_vec()];
    let paths: Vec<Vec<u8>> = differing_paths_between(
        (
            clone.as_path(),
            &[root.join("no-mount").as_path(), checkout.as_path()],
        ),
        &[],
        baseline.as_slice(),
        listed.as_slice(),
        &[],
    )
    .expect("the clone is read");
    assert_eq!(paths, vec![b"loose/new.txt".to_vec()]);
    remove(root.as_path());
}
