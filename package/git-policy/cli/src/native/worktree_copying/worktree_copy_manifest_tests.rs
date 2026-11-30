//! Manifest and mode checks on real filesystem trees.

use super::*;
use crate::test_support::{
    fixture,
    remove,
};
use crate::testing::fixture_root_taking_any_name_of_unit_tests::in_a_fixture_root_taking_any_name;

/// A manifest entry shorthand for expected values.
fn entry(
    kind: EntryKind,
    mode: u32,
    relative_path: &[u8],
) -> WorktreeCopyEntry {
    return WorktreeCopyEntry {
        kind,
        mode,
        relative_path: relative_path.to_vec(),
    };
}

/// A tree with nested directories,
/// a symbolic link and files,
/// under one selected root.
fn tree(root: &Path) {
    std::fs::create_dir_all(root.join("cache/deep")).expect("deep");
    std::fs::write(root.join("cache/deep/file"), b"x").expect("file");
    std::fs::write(root.join("cache/a"), b"a").expect("a");
    std::fs::write(root.join("cache/B"), b"b").expect("B");
    #[cfg(unix)]
    std::os::unix::fs::symlink("../elsewhere", root.join("cache/link")).expect("symlink");
}

/// Parents come before children,
/// names follow JavaScript order,
/// and symbolic links are recorded without being followed.
#[cfg(unix)]
#[test]
fn manifest_is_parent_first_in_javascript_order_without_following_links() {
    let root: PathBuf = fixture("manifest-order");
    tree(root.as_path());
    let entries: Vec<WorktreeCopyEntry> =
        collect_entry_manifest(root.as_path(), &[b"cache".to_vec()], &[]).expect("manifest");
    let paths: Vec<&[u8]> = entries
        .iter()
        .map(|entry| return entry.relative_path.as_slice())
        .collect();
    assert_eq!(
        paths,
        vec![
            b"cache".as_slice(),
            b"cache/B",
            b"cache/a",
            b"cache/deep",
            b"cache/deep/file",
            b"cache/link",
        ]
    );
    assert_eq!(entries[5].kind, EntryKind::Symlink);
    assert_eq!(entries[0].kind, EntryKind::Directory);
    remove(root.as_path());
}

/// Excluded roots are skipped with all their descendants,
/// and an unselected path is never read.
#[test]
fn excluded_roots_are_omitted_with_descendants() {
    let root: PathBuf = fixture("manifest-excluded");
    tree(root.as_path());
    let excluded: Vec<PathBuf> = vec![root.join("cache/deep")];
    let entries: Vec<WorktreeCopyEntry> =
        collect_entry_manifest(root.as_path(), &[b"cache".to_vec()], excluded.as_slice())
            .expect("manifest");
    assert!(
        entries
            .iter()
            .all(|entry| return !entry.relative_path.starts_with(b"cache/deep"))
    );
    assert!(
        entries
            .iter()
            .any(|entry| return entry.relative_path == b"cache/a")
    );
    remove(root.as_path());
}

/// What:
///  A selected file is one entry,
/// and a selected path the source no longer holds leaves the manifest.
/// Why:
///   Git's listing and the walk are two moments,
/// and a live checkout removes its ignored entries in between:
/// the copy
///  contract says such an entry has nothing left to copy and leaves the manifest
///  (`package/git-policy/cli/SPEC.md`,
/// "Linked-worktree ignored-state synchronization"),
/// so an entry that went away
///  is no reason to end an add Git already made.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const entries = await collectEntryManifest({ root, selectedRoots: ['only'], excludedRoots: [] }); const gone = await collectEntryManifest({ root, selectedRoots: ['missing'], excludedRoots: [] }); expect(gone).toEqual([]);
/// ```
#[test]
fn single_file_and_missing_selection() {
    let root: PathBuf = fixture("manifest-single");
    std::fs::write(root.join("only"), b"x").expect("only");
    let entries: Vec<WorktreeCopyEntry> =
        collect_entry_manifest(root.as_path(), &[b"only".to_vec()], &[]).expect("manifest");
    assert_eq!(
        entries,
        vec![entry(
            EntryKind::File,
            retained_mode_of(root.join("only").as_path()),
            b"only"
        )]
    );
    let gone: Vec<WorktreeCopyEntry> =
        collect_entry_manifest(root.as_path(), &[b"missing".to_vec()], &[])
            .expect("an entry the source no longer holds is no failure");
    assert!(gone.is_empty(), "nothing is left to copy: {gone:?}");
    remove(root.as_path());
}

/// A FIFO selected as a root is left out of the manifest and named,
/// never opened,
/// and the copy it stands in does not fail over it.
#[cfg(unix)]
#[test]
fn fifo_is_left_out_and_named_without_being_opened() {
    let root: PathBuf = fixture("manifest-fifo");
    let status = std::process::Command::new("mkfifo")
        .arg(root.join("pipe"))
        .status()
        .expect("mkfifo");
    assert!(status.success());
    std::fs::write(root.join("kept"), b"kept").expect("kept");
    let mut left_out: LeftOut = LeftOut::default();
    let entries: Vec<WorktreeCopyEntry> = collect_pruned_manifest(
        root.as_path(),
        &[b"pipe".to_vec(), b"kept".to_vec()],
        &[],
        Prune::Never,
        &mut left_out,
        &CopyCeiling::unbounded(),
    )
    .expect("a socket, a FIFO and a device node are left out of the walk, not fatal");
    assert_eq!(left_out.uncopiable, vec![b"pipe".to_vec()]);
    assert!(left_out.unreadable.is_empty());
    assert_eq!(
        entries,
        vec![entry(
            EntryKind::File,
            retained_mode_of(root.join("kept").as_path()),
            b"kept"
        )]
    );
    remove(root.as_path());
}

/// The retained mode is the entry's own permission bits;
/// file-type bits never appear in it.
#[cfg(unix)]
#[test]
fn retained_mode_keeps_only_permission_bits() {
    let root: PathBuf = fixture("manifest-mode");
    std::fs::write(root.join("script"), b"#!/bin/sh\n").expect("script");
    std::fs::set_permissions(
        root.join("script"),
        std::os::unix::fs::PermissionsExt::from_mode(0o751),
    )
    .expect("mode");
    assert_eq!(retained_mode_of(root.join("script").as_path()), 0o751);
    remove(root.as_path());
}

/// Applying modes sets every file and directory to its recorded mode,
/// deepest directories last.
#[cfg(unix)]
#[test]
fn applied_modes_match_the_manifest() {
    let root: PathBuf = fixture("manifest-apply");
    std::fs::create_dir_all(root.join("dir/inner")).expect("dirs");
    std::fs::write(root.join("dir/inner/file"), b"x").expect("file");
    let entries: Vec<WorktreeCopyEntry> = vec![
        entry(EntryKind::Directory, 0o700, b"dir"),
        entry(EntryKind::Directory, 0o500, b"dir/inner"),
        entry(EntryKind::File, 0o640, b"dir/inner/file"),
    ];
    apply_entry_modes(root.as_path(), entries.as_slice()).expect("apply");
    assert_eq!(
        retained_mode_of(root.join("dir/inner/file").as_path()),
        0o640
    );
    assert_eq!(retained_mode_of(root.join("dir/inner").as_path()), 0o500);
    std::fs::set_permissions(
        root.join("dir/inner"),
        std::os::unix::fs::PermissionsExt::from_mode(0o700),
    )
    .expect("restore");
    assert_eq!(retained_mode_of(root.join("dir").as_path()), 0o700);
    remove(root.as_path());
}

/// The mode of one path,
/// as the manifest reads it.
fn retained_mode_of(path: &Path) -> u32 {
    let metadata: std::fs::Metadata = std::fs::symlink_metadata(path).expect("metadata");
    return retained_mode(&metadata);
}

/// A name that is not text is one entry whose path is exactly the bytes on disk,
/// and the entry beside it keeps its own bytes too.
/// Why:
///  A name is bytes;
/// a conversion that replaces the byte it cannot read would name another file,
/// and a resumed copy would then install nothing or the wrong entry.
#[cfg(unix)]
#[test]
fn a_name_that_is_not_text_is_one_entry_with_its_own_bytes() {
    if !in_a_fixture_root_taking_any_name(
        "worktree_copying::worktree_copy_manifest::tests::a_name_that_is_not_text_is_one_entry_with_its_own_bytes",
    ) {
        return;
    }
    use std::os::unix::ffi::OsStrExt;
    let root: PathBuf = fixture("manifest-non-text-name");
    std::fs::create_dir_all(root.join("cache")).expect("cache");
    let mut awkward: PathBuf = root.join("cache");
    awkward.push(std::ffi::OsStr::from_bytes(b"bad\xff.bin"));
    std::fs::write(awkward.as_path(), b"payload").expect("file with a name that is not text");
    std::fs::write(root.join("cache/plain.bin"), b"plain").expect("plain file");
    let entries: Vec<WorktreeCopyEntry> =
        collect_entry_manifest(root.as_path(), &[b"cache".to_vec()], &[]).expect("manifest");
    let paths: Vec<&[u8]> = entries
        .iter()
        .map(|entry| return entry.relative_path.as_slice())
        .collect();
    assert_eq!(
        paths,
        vec![
            b"cache".as_slice(),
            b"cache/bad\xff.bin",
            b"cache/plain.bin"
        ],
        "the walk keeps the bytes of every name"
    );
    remove(root.as_path());
}

/// What:
///  A walk whose root's file system is stated leaves out every entry that answers another one,
///  and names each of them with its own repository path.
/// Why:
///   A mount point inside a checkout is a whole other file system,
///  and a copy of it costs what that file system holds;
///  the arm that keeps the same tree when one file system answers for both proves the rule,
///  not the walk.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const foreign = manifestOn({ root, ownDevice: own + 1n }); assert(foreign.length === 0 && leftOut.otherFileSystem.length === entries.length);
/// ```
#[cfg(unix)]
#[test]
fn a_walk_leaves_out_every_entry_that_stands_on_another_file_system() {
    let root: PathBuf = fixture("manifest-other-file-system");
    std::fs::create_dir_all(root.join("output/qcow2")).expect("output");
    std::fs::write(root.join("output/qcow2/disk.qcow2"), b"an image").expect("image");
    std::fs::write(root.join("output/manifest.json"), b"{}").expect("manifest");
    let own: u64 = device_of(root.as_path()).expect("the fixture's directory has a file system");
    let mut kept_out: LeftOut = LeftOut::default();
    let elsewhere: Vec<WorktreeCopyEntry> = collect_manifest_on(
        root.as_path(),
        &[b"output".to_vec()],
        &[],
        Prune::Never,
        &mut kept_out,
        &CopyCeiling::unbounded(),
        Some(own + 1),
    )
    .expect("manifest of another file system");
    assert!(
        elsewhere.is_empty(),
        "no entry of another file system reaches a copy"
    );
    assert_eq!(
        kept_out.other_file_system,
        vec![b"output".to_vec()],
        "the mount point is named once, whole"
    );
    let mut kept_on: LeftOut = LeftOut::default();
    let here: Vec<WorktreeCopyEntry> = collect_manifest_on(
        root.as_path(),
        &[b"output".to_vec()],
        &[],
        Prune::Never,
        &mut kept_on,
        &CopyCeiling::unbounded(),
        Some(own),
    )
    .expect("manifest of one file system");
    assert!(kept_on.other_file_system.is_empty());
    let paths: Vec<&[u8]> = here
        .iter()
        .map(|entry| return entry.relative_path.as_slice())
        .collect();
    assert_eq!(
        paths,
        vec![
            b"output".as_slice(),
            b"output/manifest.json",
            b"output/qcow2",
            b"output/qcow2/disk.qcow2",
        ]
    );
    remove(root.as_path());
}
