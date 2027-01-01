//! Manifest and mode checks on real filesystem trees.

use super::*;
/// The wait that runs one command of a control under a ceiling of the crate's own,
/// so a `mkfifo` that never answers fails this control instead of holding the run.
use monochromatic_starting_and_watching_programs::starting_programs_catching_signals_and_keeping_their_output::captured_child_run_to_its_end::output_of_within_bound;
use crate::linux_file_and_disk_calls::which_disk_a_folder_is_on::which_kind_of_disk_a_folder_is_on::FilesystemKind;
use crate::linux_file_and_disk_calls::which_disk_a_folder_is_on::mounted_disks_and_their_options::{
    MountFacts,
    mount_holding,
    parse_mount_table,
};
/// The ceiling one child of a test is given,
/// which is the crate's own bound for the `mkfifo` this file starts.
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::child_test_process::CHILD_TEST_DEADLINE;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::{
    remove,
};
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::fixture_root_taking_any_name_of_unit_tests::in_a_fixture_root_taking_any_name;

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
/// the copy contract says such an entry has nothing left to copy and leaves the manifest
///  (`package/git-policy/cli/SPEC.md`,
/// "Linked-worktree ignored-state synchronization"),
/// so an entry that went away is no reason to end an add Git already made.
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
    // What: `Command::new` builds the `mkfifo` call for the entry the manifest is asked about.
    // Why:  the control's claim is about a selected pipe, so one has to exist in the fixture.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const command = commandOf('mkfifo').arg(join(root, 'pipe'));
    // ```
    let mut command: std::process::Command = std::process::Command::new("mkfifo");
    command.arg(root.join("pipe"));
    // What: `output_of_within_bound` runs `mkfifo` and ends it at `CHILD_TEST_DEADLINE`.
    // Why:  `mkfifo` makes one inode and answers at once, so the ceiling only stops a hang, and a hang here would hold
    //  every control of this file behind it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const made = outputOfWithinBound(command, CHILD_TEST_DEADLINE);   // throws at the ceiling
    // ```
    let made: std::process::Output =
        output_of_within_bound(&mut command, CHILD_TEST_DEADLINE).expect("mkfifo");
    assert!(made.status.success());
    std::fs::write(root.join("kept"), b"kept").expect("kept");
    let mut left_out: LeftOut = LeftOut::default();
    let entries: Vec<WorktreeCopyEntry> = collect_pruned_manifest(
        root.as_path(),
        &[b"pipe".to_vec(), b"kept".to_vec()],
        &[],
        Prune::never(),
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
    apply_entry_modes(root.as_path(), entries.as_slice(), &[]).expect("apply");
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
        "extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_manifest::tests::a_name_that_is_not_text_is_one_entry_with_its_own_bytes",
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
///  A mount table that puts one directory of a fixture on a mount of its own,
///  written in the kernel's own `proc_pid_mountinfo(5)` grammar,
///  or the table of a machine that mounted nothing there.
/// Why:
///   The walk decides by the mount an entry is in,
///  and this round may not mount anything;
///  a table whose mount points are the fixture's own paths states the mount a machine would have made there,
///  and the parser that reads it is the one that reads this machine's table.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const table = parseMountinfo(`1 0 0:50 / ${root} rw - zfs tank/home rw\n2 1 0:51 / ${root}/output rw - zfs tank/vm rw`);
/// ```
fn a_table_putting_output_on_a_mount_of_its_own(
    root: &Path,
    output_is_another_mount: bool,
) -> Vec<MountFacts> {
    let mut text: String = format!(
        "1 0 0:50 / {} rw,relatime - zfs tank/home rw\n",
        root.display()
    );
    if output_is_another_mount {
        text.push_str(
            format!(
                "2 1 0:51 / {}/output rw,relatime - zfs tank/vm rw\n",
                root.display()
            )
            .as_str(),
        );
    }
    return parse_mount_table(text.as_bytes());
}

/// What:
///  Reads that answer from a stated table,
///  so a walk of a fixture decides by mounts a machine would have made.
/// Why:
///   The walk takes its mounts and kinds as questions for this reason;
///  without them a control of the walk could only ever see one file system.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class PlantedFileSystems implements FileSystemReads { constructor(table) {...} mountOf(p) {...} kindOf(p) {...} }
/// ```
struct PlantedFileSystems<'table> {
    /// The mounts this machine is stated to have.
    table: &'table [MountFacts],
    /// Whether the kinds of those file systems can be read as well.
    kinds_readable: bool,
}

/// What:
///  The kind of file system a mount row names.
/// Why:
///   A side's kind is what decides whether two mounts can still be one file system,
///  and the row already carries the kernel's own name for it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const kindOfRow = (row) => row.fstype === 'btrfs' ? 'btrfs' : row.fstype === 'overlay' ? 'overlayfs' : row.fstype === 'zfs' ? 'zfs' : 'other';
/// ```
fn kind_of_the_row(row: &MountFacts) -> FilesystemKind {
    // `match` keeps each kind's kernel name next to the variant it answers.
    match row.filesystem_type.as_str() {
        "btrfs" => return FilesystemKind::Btrfs,
        "overlay" => return FilesystemKind::Overlayfs,
        "zfs" => return FilesystemKind::Zfs,
        _ => return FilesystemKind::Other,
    }
}

impl FileSystemReads for PlantedFileSystems<'_> {
    fn mount_of(
        &mut self,
        path: &Path,
    ) -> Option<MountFacts> {
        return mount_holding(self.table, path).cloned();
    }

    fn kind_of(
        &mut self,
        path: &Path,
    ) -> Option<FilesystemKind> {
        if !self.kinds_readable {
            return None;
        }
        let row: &MountFacts = mount_holding(self.table, path)?;
        return Some(kind_of_the_row(row));
    }
}

/// What:
///  The device number the fixture's own entries answer.
/// Why:
///   The walk reads each entry's number from the file system itself,
///  so a control of the walk states the checkout's number and not the entries'.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ownDevice = deviceOf(root);
/// ```
#[cfg(unix)]
fn the_fixtures_own_device(root: &Path) -> u64 {
    return device_of(root).expect("the fixture's directory has a file system");
}

/// What:
///  A walk leaves out every entry of a mount of another file system,
///  names it once,
///  whole,
///  and keeps the entries of the walk's own mount.
/// Why:
///   A mount point inside a checkout is a whole other file system,
///  and a copy of it costs what that file system holds;
///  the entries beside it prove that the walk keeps its own,
///  so a rule that left out everything would fail this arm.
///  The walk's own number is stated one above the fixture's,
///  because every entry then takes the slow arm and the mounts decide,
///  which is the arm a machine without a second mount cannot otherwise reach.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const walked = manifestOn({ root, ownDevice: own + 1, reads: planted }); assert(leftOut.otherFileSystem === ['output'] && walked names kept/a);
/// ```
#[cfg(unix)]
#[test]
fn a_walk_leaves_out_every_entry_that_stands_on_another_file_system() {
    let root: PathBuf = fixture("manifest-other-file-system");
    std::fs::create_dir_all(root.join("output/qcow2")).expect("output");
    std::fs::write(root.join("output/qcow2/disk.qcow2"), b"an image").expect("image");
    std::fs::write(root.join("output/manifest.json"), b"{}").expect("manifest");
    std::fs::create_dir_all(root.join("kept")).expect("kept");
    std::fs::write(root.join("kept/file"), b"kept").expect("the kept file");
    let table: Vec<MountFacts> = a_table_putting_output_on_a_mount_of_its_own(root.as_path(), true);
    let own: u64 = the_fixtures_own_device(root.as_path());
    let mut kept_out: LeftOut = LeftOut::default();
    let mut reads: PlantedFileSystems = PlantedFileSystems {
        table: table.as_slice(),
        kinds_readable: true,
    };
    let walked: Vec<WorktreeCopyEntry> = collect_manifest_on(
        root.as_path(),
        &[b"kept".to_vec(), b"output".to_vec()],
        &[],
        Prune::never(),
        &mut kept_out,
        &CopyCeiling::unbounded(),
        Some(own + 1),
        &mut reads,
    )
    .expect("manifest of another file system");
    assert_eq!(
        kept_out.other_file_system,
        vec![b"output".to_vec()],
        "the mount point is named once, whole"
    );
    assert!(
        kept_out.mount_table_unreadable.is_empty(),
        "a mount the table names is not one it could not place"
    );
    let paths: Vec<&[u8]> = walked
        .iter()
        .map(|entry| return entry.relative_path.as_slice())
        .collect();
    assert_eq!(
        paths,
        vec![b"kept".as_slice(), b"kept/file"],
        "the entry beside the mount is copied, and nothing of the mount is"
    );
    remove(root.as_path());
}

/// What:
///  A walk whose own number differs from every entry's,
///  and whose entries are all in the walk's own mount,
///  copies every entry.
/// Why:
///   This is the shape of a checkout on an overlay or holding a nested subvolume:
///  the entries answer another device number and are the checkout's own files,
///  and a rule that compared device numbers alone left all of them out.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const walked = manifestOn({ root, ownDevice: own + 1, reads: plantedWithoutOutput }); assert(leftOut.otherFileSystem.length === 0 && walked.length === 1);
/// ```
#[cfg(unix)]
#[test]
fn a_walk_copies_every_entry_of_its_own_mount_though_each_answers_another_device_number() {
    let root: PathBuf = fixture("manifest-one-mount-many-devices");
    std::fs::create_dir_all(root.join("output")).expect("output");
    std::fs::write(root.join("output/manifest.json"), b"{}").expect("manifest");
    let table: Vec<MountFacts> =
        a_table_putting_output_on_a_mount_of_its_own(root.as_path(), false);
    let own: u64 = the_fixtures_own_device(root.as_path());
    let mut left_out: LeftOut = LeftOut::default();
    let mut reads: PlantedFileSystems = PlantedFileSystems {
        table: table.as_slice(),
        kinds_readable: true,
    };
    let walked: Vec<WorktreeCopyEntry> = collect_manifest_on(
        root.as_path(),
        &[b"output".to_vec()],
        &[],
        Prune::never(),
        &mut left_out,
        &CopyCeiling::unbounded(),
        Some(own + 1),
        &mut reads,
    )
    .expect("manifest of one mount");
    assert!(left_out.other_file_system.is_empty());
    assert!(left_out.mount_table_unreadable.is_empty());
    let paths: Vec<&[u8]> = walked
        .iter()
        .map(|entry| return entry.relative_path.as_slice())
        .collect();
    assert_eq!(paths, vec![b"output".as_slice(), b"output/manifest.json"]);
    remove(root.as_path());
}

/// What:
///  A walk whose entries all answer the walk's own device number copies every one of them,
///  whatever mounts the table names over them.
/// Why:
///   A second mount of one superblock is a bind mount and a reflink crosses it,
///  so the walk must not ask the table at all for an entry of its own device number.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const walked = manifestOn({ root, ownDevice: own, reads: plantedWithOutput }); assert(leftOut.otherFileSystem.length === 0 && walked.length === 3);
/// ```
#[cfg(unix)]
#[test]
fn a_walk_copies_every_entry_of_a_second_mount_of_the_same_file_system() {
    let root: PathBuf = fixture("manifest-bind-mount");
    std::fs::create_dir_all(root.join("output")).expect("output");
    std::fs::write(root.join("output/manifest.json"), b"{}").expect("manifest");
    let table: Vec<MountFacts> = a_table_putting_output_on_a_mount_of_its_own(root.as_path(), true);
    let own: u64 = the_fixtures_own_device(root.as_path());
    let mut left_out: LeftOut = LeftOut::default();
    let mut reads: PlantedFileSystems = PlantedFileSystems {
        table: table.as_slice(),
        kinds_readable: true,
    };
    let walked: Vec<WorktreeCopyEntry> = collect_manifest_on(
        root.as_path(),
        &[b"output".to_vec()],
        &[],
        Prune::never(),
        &mut left_out,
        &CopyCeiling::unbounded(),
        Some(own),
        &mut reads,
    )
    .expect("manifest of a second mount of one file system");
    assert!(left_out.other_file_system.is_empty());
    assert!(left_out.mount_table_unreadable.is_empty());
    assert_eq!(walked.len(), 2, "the directory and its file");
    remove(root.as_path());
}

/// What:
///  A walk whose mount table cannot be read leaves out the entries it could not place,
///  and names them as entries it could not tell about rather than as another file system's.
/// Why:
///   The line a person reads must be true of the state,
///  and a walk that silently copied a mount point of another file system would pay the cost the rule exists to avoid.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const walked = manifestOn({ root, ownDevice: own + 1, reads: thatAnswerNothing }); assert(leftOut.mountTableUnreadable === ['output'] && leftOut.otherFileSystem.length === 0);
/// ```
#[cfg(unix)]
#[test]
fn a_walk_names_the_entries_it_could_not_place_apart_from_the_ones_it_proved_foreign() {
    let root: PathBuf = fixture("manifest-mount-table-unreadable");
    std::fs::create_dir_all(root.join("output")).expect("output");
    std::fs::write(root.join("output/manifest.json"), b"{}").expect("manifest");
    let own: u64 = the_fixtures_own_device(root.as_path());
    let mut reads: PlantedFileSystems = PlantedFileSystems {
        table: &[],
        kinds_readable: false,
    };
    let mut left_out: LeftOut = LeftOut::default();
    let entries: Vec<WorktreeCopyEntry> = collect_manifest_on(
        root.as_path(),
        &[b"output".to_vec()],
        &[],
        Prune::never(),
        &mut left_out,
        &CopyCeiling::unbounded(),
        Some(own + 1),
        &mut reads,
    )
    .expect("manifest of a walk whose table cannot be read");
    assert!(
        entries.is_empty(),
        "an entry it could not place is left out"
    );
    assert_eq!(left_out.mount_table_unreadable, vec![b"output".to_vec()]);
    assert!(left_out.other_file_system.is_empty());
    remove(root.as_path());
}

/// What:
///  The walk the copy itself runs copies every entry of a fixture and leaves nothing out.
/// Why:
///   Every other arm of this file states its mounts,
///  so one arm has to run the production walk with the production reads,
///  or a wiring that read no table at all would keep every control green
///  (the release read of 2026-11-30 said this walk had no such control).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const entries = collectPrunedManifest(root, ['cache'], [], never, leftOut, unbounded); assert(entries.length === 6 && leftOut.otherFileSystem.length === 0 && leftOut.mountTableUnreadable.length === 0);
/// ```
#[cfg(unix)]
#[test]
fn the_walk_the_copy_runs_copies_every_entry_of_a_fixture() {
    let root: PathBuf = fixture("manifest-production-walk");
    tree(root.as_path());
    let mut left_out: LeftOut = LeftOut::default();
    let entries: Vec<WorktreeCopyEntry> = collect_pruned_manifest(
        root.as_path(),
        &[b"cache".to_vec()],
        &[],
        Prune::never(),
        &mut left_out,
        &CopyCeiling::unbounded(),
    )
    .expect("manifest of the walk the copy runs");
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
    assert!(left_out.other_file_system.is_empty());
    assert!(left_out.mount_table_unreadable.is_empty());
    remove(root.as_path());
}

/// What:
///  A tmpfs the control mounted,
///  which unmounts itself however the control ends.
/// Why:
///   A state the rule is about is a real mount below an ignored directory,
///  and a control that made one must put the machine's mount table back even when an assertion fails,
///  or every later test of the run walks a mount of a dead fixture.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class MountedTmpfs { constructor(at) { mountTmpfs(at); } [Symbol.dispose]() { umount(at); } }
/// ```
#[cfg(target_os = "linux")]
struct MountedTmpfs {
    /// Where the tmpfs stands.
    at: PathBuf,
}

impl Drop for MountedTmpfs {
    fn drop(&mut self) {
        // A state the control made is the control's to take back; a machine that refuses the unmount says so in the fixture's own
        //  removal, which names the folder it could not empty.
        let Ok(name) = std::ffi::CString::new(self.at.as_os_str().as_encoded_bytes()) else {
            return;
        };
        // SAFETY: `name` is a NUL-terminated string that outlives the call, and the call only reads it.
        let _unmounted: libc::c_int = unsafe { libc::umount2(name.as_ptr(), libc::MNT_DETACH) };
    }
}

/// What:
///  A tmpfs mounted at `path`,
///  or nothing when this machine refuses one to this process.
/// Why:
///   The state needs a mount,
///  and the brief of this round says a mount is made where that needs no privilege the host gives a run:
///  in a container,
///  where this process is root with `CAP_SYS_ADMIN` in the container's own mount namespace.
///  A host run gets `EPERM` here and says the control did not run,
///  rather than mounting on the owner's machine.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const mountTmpfs = (path) => /* mount(2) "tmpfs" */ undefined;
/// ```
#[cfg(target_os = "linux")]
fn mount_a_tmpfs_at(path: &Path) -> Option<MountedTmpfs> {
    let source: std::ffi::CString = std::ffi::CString::new("tmpfs").expect("a fixed word");
    let filesystem: std::ffi::CString = std::ffi::CString::new("tmpfs").expect("a fixed word");
    let name: std::ffi::CString = std::ffi::CString::new(path.as_os_str().as_encoded_bytes())
        .expect("a fixture path holds no NUL");
    // SAFETY: every pointer is a live NUL-terminated string or null as the call documents, and `name` names a directory this
    //  control made.
    let mounted: libc::c_int = unsafe {
        libc::mount(
            source.as_ptr(),
            name.as_ptr(),
            filesystem.as_ptr(),
            0,
            std::ptr::null(),
        )
    };
    if mounted != 0 {
        return None;
    }
    return Some(MountedTmpfs {
        at: path.to_path_buf(),
    });
}

/// What:
///  A real tmpfs mounted below an ignored directory that is itself on the checkout's own file system is left out,
///  and its siblings are copied.
/// Why:
///   This is the state the rule exists for,
///  made by the kernel and not by a stated table,
///  and it is the one a round may not make on the owner's machine:
///  the control mounts the tmpfs itself and reports that it did not run where the machine refuses the mount.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const mount = mountTmpfs(join(root,'cache/mount')); if (!mount) { log('did not run'); return; }
/// const walked = collectPrunedManifest(root, ['cache'], [], never, leftOut, unbounded);
/// assert(leftOut.otherFileSystem === ['cache/mount'] && walked names cache/file);
/// ```
#[cfg(target_os = "linux")]
#[test]
fn a_walk_leaves_out_a_real_mount_below_an_ignored_directory_and_copies_its_siblings() {
    let control: &str =
        "a_walk_leaves_out_a_real_mount_below_an_ignored_directory_and_copies_its_siblings";
    let root: PathBuf = fixture("manifest-a-real-mount-below-an-ignored-directory");
    std::fs::create_dir_all(root.join("cache/mount")).expect("the mount point");
    std::fs::write(root.join("cache/file"), b"kept").expect("the file beside the mount");
    let Some(mounted): Option<MountedTmpfs> = mount_a_tmpfs_at(root.join("cache/mount").as_path())
    else {
        println!("{control} did not run: this machine refuses a tmpfs mount to this process");
        return;
    };
    std::fs::write(root.join("cache/mount/data"), b"behind the mount").expect("the file behind it");
    let mut left_out: LeftOut = LeftOut::default();
    let entries: Vec<WorktreeCopyEntry> = collect_pruned_manifest(
        root.as_path(),
        &[b"cache".to_vec()],
        &[],
        Prune::never(),
        &mut left_out,
        &CopyCeiling::unbounded(),
    )
    .expect("manifest of a tree holding a real mount");
    let paths: Vec<&[u8]> = entries
        .iter()
        .map(|entry| return entry.relative_path.as_slice())
        .collect();
    assert_eq!(
        paths,
        vec![b"cache".as_slice(), b"cache/file"],
        "the mount point is left out whole and the file beside it is copied"
    );
    assert_eq!(
        left_out.other_file_system,
        vec![b"cache/mount".to_vec()],
        "the mount point is the one entry named"
    );
    assert!(left_out.mount_table_unreadable.is_empty());
    drop(mounted);
    remove(root.as_path());
}
