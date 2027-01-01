//! Controls of the reading that keeps an ignored-state copy on the checkout's own file system,
//!  of the mounts and kinds that answer it,
//!  and of the one arm that reads this machine's own mount table.

use super::*;
use crate::linux_file_and_disk_calls::which_disk_a_folder_is_on::mounted_disks_and_their_options::parse_mount_table;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture;
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  The mounts of a checkout that is on an overlay whose layers lie on two file systems,
///  written in the kernel's own `proc_pid_mountinfo(5)` grammar.
/// Why:
///   The rule's subject is a pair of mounts and two kinds of file system,
///  and a machine that has an overlay over two file systems is one this round may not make
///  (the mount is refused without privilege here:
///  `keep/01-kernel-states-in-a-container.txt`);
///  the table is read by the same parser the machine's table is read by,
///  so a control states mounts without stating a parser's answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const table = parseMountinfo(`1 0 0:50 / / rw - overlay overlay rw\n2 1 0:51 / /tree/other rw - zfs tank/other rw\n`);
/// ```
fn the_overlay_machines_table() -> Vec<MountFacts> {
    let text: &str = "\
1 0 0:50 / / rw,relatime - overlay overlay rw
2 1 0:51 / /tree/other rw,relatime - zfs tank/other rw
";
    return parse_mount_table(text.as_bytes());
}

/// What:
///  The mounts of a checkout that is on a btrfs file system,
///  with a subvolume mounted at a point of its own,
///  a bind mount of the same file system,
///  a dataset mounted inside it,
///  a second btrfs file system mounted at a point of its own,
///  and two tmpfs mounts that name one source.
/// Why:
///   Every other state the rule is about is a mount of a btrfs checkout,
///  and the two tmpfs mounts carry the same source text and two device numbers,
///  which is what this machine's table showed for two tmpfs mounts in a container
///  (`keep/01-kernel-states-in-a-container.txt`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const table = parseMountinfo(`1 0 0:60 / / rw - btrfs /dev/sdb1 rw\n2 1 0:61 / /tree/subvol rw - btrfs /dev/sdb1 rw\n...`);
/// ```
fn the_btrfs_machines_table() -> Vec<MountFacts> {
    let text: &str = "\
1 0 0:60 / / rw,relatime - btrfs /dev/sdb1 rw
2 1 0:61 / /tree/subvol rw,relatime - btrfs /dev/sdb1 rw
3 1 0:62 / /tree/subvol2 rw,relatime - btrfs /dev/sdb1 rw
4 1 0:63 / /tree/dataset rw,relatime - zfs tank/other rw
5 1 0:64 / /tree/cache rw,relatime - tmpfs tmpfs rw
6 1 0:65 / /tree/cache2 rw,relatime - tmpfs tmpfs rw
7 1 0:60 /sub /tree/bind rw,relatime - btrfs /dev/sdb1 rw
8 1 0:66 / /tree/otherbtrfs rw,relatime - btrfs /dev/sdc1 rw
";
    return parse_mount_table(text.as_bytes());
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
fn kind_of_row(row: &MountFacts) -> FilesystemKind {
    // `match` keeps each kind's kernel name next to the variant it answers.
    match row.filesystem_type.as_str() {
        "btrfs" => return FilesystemKind::Btrfs,
        "overlay" => return FilesystemKind::Overlayfs,
        "zfs" => return FilesystemKind::Zfs,
        _ => return FilesystemKind::Other,
    }
}

/// What:
///  Reads that answer from a planted table,
///  so a control states the mounts and kinds of a machine this round may not make.
/// Why:
///   The decision takes its two facts as questions for exactly this reason;
///  a control that read the real table could not state a btrfs subvolume on a ZFS checkout.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class PlantedFileSystems implements FileSystemReads { constructor(table) {...} mountOf(p) {...} kindOf(p) {...} }
/// ```
struct PlantedFileSystems<'table> {
    /// The mounts the machine is stated to have.
    table: &'table [MountFacts],
    /// Whether its kinds of file system can be read as well.
    kinds_readable: bool,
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
        return Some(kind_of_row(row));
    }
}

/// What:
///  Reads that answer nothing at all,
///  which is a machine whose mount table and kinds cannot be read.
/// Why:
///   The fast arm of the rule must settle an entry without asking either question,
///  and a control whose reads answer nothing proves that by the verdict it gets.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class NothingCanBeRead implements FileSystemReads { mountOf() {} kindOf() {} }
/// ```
struct NothingCanBeRead;

impl FileSystemReads for NothingCanBeRead {
    fn mount_of(
        &mut self,
        _path: &Path,
    ) -> Option<MountFacts> {
        return None;
    }

    fn kind_of(
        &mut self,
        _path: &Path,
    ) -> Option<FilesystemKind> {
        return None;
    }
}

/// What:
///  A file of the fixture,
///  so the control's own path is a real one on this machine's checkout file system.
/// Why:
///   One arm of this file asks the machine itself,
///  and that arm needs a path whose file system is the one a checkout is on here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const fixtureFile = (name) => { const root = fixture(name); writeFile(join(root, 'a'), 'a'); return join(root, 'a'); };
/// ```
fn fixture_file(name: &str) -> PathBuf {
    let root: PathBuf = fixture(name);
    let file: PathBuf = root.join("a");
    std::fs::write(file.as_path(), b"a").expect("a file");
    return file;
}

/// What:
///  One directory and a file inside it answer one file system number,
///  so neither is left out of a walk of the other,
///  and neither question about mounts is asked.
/// Why:
///   This is the arm every ordinary entry of a checkout takes:
///  a rule that left out an entry of the walk's own file system would empty every copy.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// assert(deviceOf(join(root, 'a')) === deviceOf(root));
/// assert(leavesOut(root, deviceOf(root), join(root,'a'), deviceOf(join(root,'a')), nothing) === 'copy');
/// ```
#[cfg(unix)]
#[test]
fn a_directory_and_the_file_inside_it_are_on_one_file_system() {
    let root: PathBuf = fixture("other-file-systems-one");
    std::fs::write(root.join("a"), b"a").expect("a file");
    let own: u64 = device_of(root.as_path()).expect("the fixture's directory has a file system");
    let inside: u64 = device_of(root.join("a").as_path()).expect("the file has a file system");
    assert_eq!(own, inside);
    let mut reads: NothingCanBeRead = NothingCanBeRead;
    assert_eq!(
        leaves_out_another_file_system(
            root.as_path(),
            Some(own),
            root.join("a").as_path(),
            Some(inside),
            &mut reads,
        ),
        Verdict::Copy
    );
}

/// What:
///  A bind mount of the checkout's own file system is a mount of its own,
///  answers the checkout's own device number,
///  and its entries are copied.
/// Why:
///   A bind mount is a second mount of one superblock and a reflink crosses it,
///  so a rule keyed on the mount id alone would leave out files that clone cheaply;
///  the device numbers settle it before any table is read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// assert(leavesOut('/tree', 60, '/tree/bind/file', 60, planted) === 'copy');
/// ```
#[test]
fn a_bind_mount_of_the_checkouts_own_file_system_is_copied() {
    let table: Vec<MountFacts> = the_btrfs_machines_table();
    let mut reads: PlantedFileSystems = PlantedFileSystems {
        table: table.as_slice(),
        kinds_readable: true,
    };
    assert_eq!(
        leaves_out_another_file_system(
            Path::new("/tree"),
            Some(60),
            Path::new("/tree/bind/file"),
            Some(60),
            &mut reads,
        ),
        Verdict::Copy
    );
}

/// What:
///  A file of the checkout's own overlay answers the device number of the layer that provides it,
///  and it is copied.
/// Why:
///   The kernel's overlayfs document says a non-directory may report the `st_dev` of the lower or upper file system
///  while its directory reports the overlay's own,
///  so a rule that compared device numbers alone left every file of a lower layer out of every copy
///  and named a reason that is not true of the state;
///  one mount holds both sides,
///  and that is what the copy reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// assert(leavesOut('/tree', 50, '/tree/file', 51, planted) === 'copy');
/// ```
#[test]
fn a_file_of_the_checkouts_own_overlay_is_copied_though_it_answers_a_layers_device() {
    let table: Vec<MountFacts> = the_overlay_machines_table();
    let mut reads: PlantedFileSystems = PlantedFileSystems {
        table: table.as_slice(),
        kinds_readable: true,
    };
    assert_eq!(
        leaves_out_another_file_system(
            Path::new("/tree"),
            Some(50),
            Path::new("/tree/file"),
            Some(51),
            &mut reads,
        ),
        Verdict::Copy
    );
}

/// What:
///  A btrfs subvolume nested in the checkout answers a device number of its own,
///  is still in the checkout's own mount when nobody mounted it at a point,
///  and is copied.
/// Why:
///   The crate's own walk of a subvolume says the device number is how it tells a nested subvolume from the
///  filesystem it started on (`linux_file_and_disk_calls/file_operations_that_never_follow_a_link/fs_beneath_identity.rs`),
///  and its clone domain says a btrfs clone crosses the subvolumes of one filesystem
///  (`extra_working_folders_for_one_project/filling_one_worktree_from_the_whole_source_and_reading_the_worktrees_already_there/worktree_clone_domain.rs`);
///  a copy that left such a subvolume out lost files a reflink would have copied for nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// assert(leavesOut('/tree', 60, '/tree/subvolume/inner', 61, planted) === 'copy');
/// ```
#[test]
fn a_subvolume_nested_in_the_checkout_is_copied_though_it_answers_a_device_of_its_own() {
    let table: Vec<MountFacts> = the_btrfs_machines_table();
    let mut reads: PlantedFileSystems = PlantedFileSystems {
        table: table.as_slice(),
        kinds_readable: true,
    };
    assert_eq!(
        leaves_out_another_file_system(
            Path::new("/tree"),
            Some(60),
            Path::new("/tree/subvolume/inner"),
            Some(61),
            &mut reads,
        ),
        Verdict::Copy
    );
}

/// What:
///  A btrfs subvolume mounted at a point of its own is a second mount of one file system,
///  and it is copied.
/// Why:
///   Two mounts of one btrfs filesystem carry one source in the mount table,
///  and a clone crosses them;
///  the mounts differ here,
///  so the decision has to read the source to keep the entry.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// assert(leavesOut('/tree/subvol', 61, '/tree/subvol2/x', 62, planted) === 'copy');
/// ```
#[test]
fn a_subvolume_mounted_at_a_point_of_its_own_file_system_is_copied() {
    let table: Vec<MountFacts> = the_btrfs_machines_table();
    let mut reads: PlantedFileSystems = PlantedFileSystems {
        table: table.as_slice(),
        kinds_readable: true,
    };
    assert_eq!(
        leaves_out_another_file_system(
            Path::new("/tree/subvol"),
            Some(61),
            Path::new("/tree/subvol2/x"),
            Some(62),
            &mut reads,
        ),
        Verdict::Copy
    );
}

/// What:
///  A dataset mounted inside the checkout is another file system,
///  and it is left out.
/// Why:
///   This is the state the rule was written for:
///  a copy across two datasets pays for every byte,
///  which is what the image of 2026-11-29 cost.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// assert(leavesOut('/tree', 60, '/tree/dataset/image', 63, planted) === 'anotherFileSystem');
/// ```
#[test]
fn a_dataset_mounted_inside_the_checkout_is_left_out() {
    let table: Vec<MountFacts> = the_btrfs_machines_table();
    let mut reads: PlantedFileSystems = PlantedFileSystems {
        table: table.as_slice(),
        kinds_readable: true,
    };
    assert_eq!(
        leaves_out_another_file_system(
            Path::new("/tree"),
            Some(60),
            Path::new("/tree/dataset/image"),
            Some(63),
            &mut reads,
        ),
        Verdict::AnotherFileSystem
    );
}

/// What:
///  Two mounts of another kind of file system that name one source are two file systems,
///  and an entry of the second is left out.
/// Why:
///   Two tmpfs mounts both name `tmpfs` as their source and share no data block,
///  so a rule that compared mount sources alone would copy a whole tmpfs into a checkout;
///  this machine's container probe showed exactly that pair
///  (`keep/01-kernel-states-in-a-container.txt`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// assert(leavesOut('/tree/cache', 64, '/tree/cache2/data', 65, planted) === 'anotherFileSystem');
/// ```
#[test]
fn two_mounts_of_one_other_kind_that_name_one_source_are_two_file_systems() {
    let table: Vec<MountFacts> = the_btrfs_machines_table();
    let mut reads: PlantedFileSystems = PlantedFileSystems {
        table: table.as_slice(),
        kinds_readable: true,
    };
    assert_eq!(
        leaves_out_another_file_system(
            Path::new("/tree/cache"),
            Some(64),
            Path::new("/tree/cache2/data"),
            Some(65),
            &mut reads,
        ),
        Verdict::AnotherFileSystem
    );
}

/// What:
///  An entry whose mount cannot be read is left out,
///  and the rule says it could not tell rather than that the entry is foreign.
/// Why:
///   The line a person reads must be true of the state:
///  a wrapper that never proved an entry foreign may not say it is.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// assert(leavesOut('/tree', 50, '/elsewhere/x', 51, nothing) === 'mountTableUnreadable');
/// ```
#[test]
fn an_entry_the_mount_table_cannot_place_is_left_out_as_one_the_wrapper_could_not_tell_about() {
    let mut reads: NothingCanBeRead = NothingCanBeRead;
    assert_eq!(
        leaves_out_another_file_system(
            Path::new("/tree"),
            Some(50),
            Path::new("/elsewhere/x"),
            Some(51),
            &mut reads,
        ),
        Verdict::MountTableUnreadable
    );
}

/// What:
///  Two mounts whose kinds cannot be read are not proven to be two file systems either,
///  so the entry is left out as one the wrapper could not tell about.
/// Why:
///   The btrfs arm is the only one that can keep an entry across two mounts,
///  so a kind that cannot be read is a question that was not answered.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// assert(leavesOut('/tree', 60, '/tree/subvolume/inner', 61, mountsOnly) === 'mountTableUnreadable');
/// ```
#[test]
fn two_mounts_whose_kinds_cannot_be_read_are_not_proven_foreign() {
    let table: Vec<MountFacts> = the_btrfs_machines_table();
    let mut reads: PlantedFileSystems = PlantedFileSystems {
        table: table.as_slice(),
        kinds_readable: false,
    };
    assert_eq!(
        leaves_out_another_file_system(
            Path::new("/tree"),
            Some(60),
            Path::new("/tree/subvol/inner"),
            Some(61),
            &mut reads,
        ),
        Verdict::MountTableUnreadable
    );
}

/// What:
///  An entry whose file system number cannot be read is copied.
/// Why:
///   Nothing was proven about it,
///  a copy of it is always correct,
///  and leaving out every entry of a root whose own number cannot be read would empty the copy.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// assert(leavesOut(root, undefined, entry, 2, nothing) === 'copy'); assert(leavesOut(root, 1, entry, undefined, nothing) === 'copy');
/// ```
#[test]
fn an_unread_file_system_number_proves_nothing_and_the_entry_is_copied() {
    let mut reads: NothingCanBeRead = NothingCanBeRead;
    assert_eq!(
        leaves_out_another_file_system(Path::new("/a"), None, Path::new("/b"), Some(2), &mut reads),
        Verdict::Copy
    );
    assert_eq!(
        leaves_out_another_file_system(Path::new("/a"), Some(1), Path::new("/b"), None, &mut reads),
        Verdict::Copy
    );
    assert_eq!(
        leaves_out_another_file_system(Path::new("/a"), None, Path::new("/b"), None, &mut reads),
        Verdict::Copy
    );
}

/// What:
///  The machine's own mount table says the kernel's files are another file system than a fixture's,
///  and that a file inside one mount is not.
/// Why:
///   Every other arm of this file states its mounts,
///  so one arm has to read this machine's table through the same reader the copy uses,
///  or a reader that answered nothing for every path would keep every control green.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const reads = new ThisMachinesFileSystems(); assert(leavesOut(fixture, deviceOf(fixture), '/proc/self/status', deviceOf('/proc/self/status'), reads) === 'anotherFileSystem');
/// ```
#[cfg(unix)]
#[test]
fn the_kernels_own_files_are_another_file_system_and_a_file_inside_one_mount_is_not() {
    let file: PathBuf = fixture_file("other-file-systems-machines-table");
    let own: u64 = device_of(file.as_path()).expect("the fixture's file has a file system");
    let foreign: PathBuf = Path::new("/proc/self/status").to_path_buf();
    let foreign_device: u64 = device_of(foreign.as_path()).expect("/proc answers a file system");
    assert_ne!(
        own, foreign_device,
        "this machine's /proc is another file system"
    );
    let mut reads: ThisMachinesFileSystems = ThisMachinesFileSystems::default();
    assert_eq!(
        leaves_out_another_file_system(
            file.parent().expect("the fixture's directory"),
            Some(own),
            foreign.as_path(),
            Some(foreign_device),
            &mut reads,
        ),
        Verdict::AnotherFileSystem
    );
    let mut inside: ThisMachinesFileSystems = ThisMachinesFileSystems::default();
    assert_eq!(
        leaves_out_another_file_system(
            Path::new("/proc"),
            device_of(Path::new("/proc")),
            foreign.as_path(),
            Some(foreign_device),
            &mut inside,
        ),
        Verdict::Copy
    );
}

/// What:
///  A file inside a directory of the fixture answers the same file system as the entry the walk read.
/// Why:
///   The walk reads the file system from the metadata it already holds,
///  and a second reading of the same path must agree with it or the walk would leave out entries it should keep.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// assert(deviceOfEntry(lstatSync(path)) === deviceOf(path));
/// ```
#[cfg(unix)]
#[test]
fn the_file_system_the_walk_reads_from_an_entry_is_the_one_the_path_answers() {
    let root: PathBuf = fixture("other-file-systems-entry");
    std::fs::write(root.join("a"), b"a").expect("a file");
    let metadata: std::fs::Metadata =
        std::fs::symlink_metadata(root.join("a").as_path()).expect("the file's metadata");
    assert_eq!(
        device_of_entry(&metadata),
        device_of(root.join("a").as_path())
    );
}

/// What:
///  The heading `README.md` gives the passage of this rule,
///  and the sentence in it that starts the list of what a copy leaves out.
/// Why:
///   Both lists are read out of the one passage,
///  so the word "overlay" is looked for where a reader meets it and not anywhere in a document that
///  says the word elsewhere.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const heading = '## What a copy leaves out because it stands on another file system';
/// const leftOutStart = 'everything else is another file system:';
/// ```
const THE_PASSAGE_HEADING: &str =
    "## What a copy leaves out because it stands on another file system";

/// The sentence that begins the passage's list of what a copy leaves out.
const THE_LEFT_OUT_LIST_STARTS: &str = "everything else is another file system:";

/// What:
///  The wording a reader meets in the passage for the state this rule copies and for the one it leaves out:
///  a file of an overlay whose layers lie on two file systems,
///  which its copy list names,
///  an entry of the checkout's own overlay,
///  which the left-out list named until this round took it out,
///  and another btrfs file system mounted inside the checkout,
///  which its left-out list names.
/// Why:
///   A wording is looked for in the list it belongs to,
///  so the control says which list a state was written in rather than only that the words are somewhere in the passage.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const theOverlayACopyKeeps = 'a file of an overlay';
/// const theCheckoutsOwnOverlay = "the checkout's own overlay";
/// const anotherBtrfsFileSystem = 'another btrfs file system';
/// ```
const THE_OVERLAY_A_COPY_KEEPS: &str = "a file of an overlay";

/// The wording the left-out list carried for one of those same files before this round:
///  an entry of the checkout's own overlay,
///  which one mount holds beside the copy list's own file of an overlay.
const THE_CHECKOUTS_OWN_OVERLAY: &str = "the checkout's own overlay";

/// The wording the passage's left-out list gives a second btrfs file system mounted inside a checkout.
const ANOTHER_BTRFS_FILE_SYSTEM: &str = "another btrfs file system";

/// What:
///  The passage of this rule's README,
///  cut into the list of what a copy keeps and the list of what it leaves out.
/// Why:
///   A control that searched the whole document would find the word "overlay" in the conversion section and
///  pass whatever the left-out list said,
///  so the two lists are what the control reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const [passage] = readme.split(heading).slice(1); const [keeps, leavesOut] = passage.split(leftOutStart);
/// ```
fn the_two_lists_of_the_passage(readme: &str) -> (String, String) {
    // What:     `split_once` cuts the document at the first occurrence of the heading and answers the two halves, or nothing where the heading is gone.
    // Why:      A passage that was renamed, moved or deleted must fail in the control and not be searched for in the whole document.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const afterHeading = readme.split(heading)[1]; if (afterHeading === undefined) throw new Error(`README.md carries no ${heading}`);
    // ```
    let Some((_before, after_heading)) = readme.split_once(THE_PASSAGE_HEADING) else {
        panic!("README.md carries no passage headed {THE_PASSAGE_HEADING:?}");
    };
    // What:     the passage runs from its heading to the next second-level heading (`\n## `), which is how Markdown marks where it ends.
    // Why:      The left-out list's own words are short, and a search that ran on would read the next section's.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const passage = afterHeading.splitOnce('\n## ')?.[0] ?? afterHeading;
    // ```
    let passage: &str = match after_heading.split_once("\n## ") {
        Some((before_the_next_heading, _next_section)) => before_the_next_heading,
        None => after_heading,
    };
    // What:     the same cut at the sentence that introduces the left-out list.
    // Why:      What stands before it is what a copy keeps, and what stands after it is what it leaves out.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const [keeps, leavesOut] = passage.split(leftOutStart);
    // ```
    let Some((keeps, leaves_out)) = passage.split_once(THE_LEFT_OUT_LIST_STARTS) else {
        panic!(
            "the passage says nothing that starts its left-out list: {THE_LEFT_OUT_LIST_STARTS:?}"
        );
    };
    return (keeps.to_owned(), leaves_out.to_owned());
}

/// What:
///  The README's passage names the state this rule copies and the state it leaves out,
///  and its left-out list names no entry of the checkout's own overlay,
///  which the rule copies.
/// Why:
///   The rule was written from the kernel's overlay document and the README's left-out list kept a copy of
///  the sentence it replaced,
///  so the two documents of one rule said opposite things about one file
///  (issue 6814).
///  The copy list's own wording for that file is required first,
///  so the search is shown able to find an overlay in this passage before its silence in the left-out list is read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const keeps = readmePassageKeeps(); const leavesOut = readmePassageLeavesOut();
/// expect(keeps).toContain(theOverlayACopyKeeps); expect(leavesOut).not.toContain(theCheckoutsOwnOverlay);
/// ```
#[test]
fn the_readmes_left_out_list_names_no_state_this_rule_copies() {
    // What:     `include_str!` pastes the document into the test binary when it compiles.
    // Why:      The control runs in a build folder that holds no `README.md`, and a compile-time read is what makes the document the one this crate is built beside.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // import readme from '../../../README.md?raw';
    // ```
    let readme: &str = include_str!("../../../README.md");
    let heading_count: usize = readme.matches(THE_PASSAGE_HEADING).count();
    assert_eq!(
        heading_count, 1,
        "README.md needs exactly one passage headed {THE_PASSAGE_HEADING:?}"
    );
    let (keeps, leaves_out): (String, String) = the_two_lists_of_the_passage(readme);
    assert!(
        keeps.contains(THE_OVERLAY_A_COPY_KEEPS),
        "the copy list no longer names {THE_OVERLAY_A_COPY_KEEPS:?}, so this control cannot show it reads that wording"
    );
    assert!(
        leaves_out.contains(ANOTHER_BTRFS_FILE_SYSTEM),
        "the left-out list no longer names {ANOTHER_BTRFS_FILE_SYSTEM:?}, so this control cannot show it reads that wording"
    );
    assert!(
        !leaves_out.contains(THE_CHECKOUTS_OWN_OVERLAY),
        "the left-out list names {THE_CHECKOUTS_OWN_OVERLAY:?}, which this walk copies: {}",
        leaves_out.trim()
    );
}

/// What:
///  The verdicts the rule answers for the two states its README names,
///  each stated as the mounts a machine that has that state would answer.
/// Why:
///   The README's lists are the rule in a person's words and `decide` is the rule in code,
///  and their drift is what issue 6814 found:
///  a sentence left behind names a copy as a left-out entry.
///  A change to the rule that made either sentence untrue fails here,
///  in the file that holds both.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(leavesOut('/tree', 50, '/tree/file', 51, overlayMachine())).toBe('copy');
/// expect(leavesOut('/tree', 60, '/tree/otherbtrfs/data', 66, btrfsMachine())).toBe('anotherFileSystem');
/// ```
#[test]
fn the_two_states_the_passage_names_are_the_verdicts_the_rule_answers() {
    // What:     a file of the checkout's own overlay reports a layer's device number (51) while its directory answers the overlay's own (50), and one mount holds both.
    // Why:      This is the state the passage's copy list names and the left-out list named.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(leavesOut('/tree', 50, '/tree/file', 51, planted)).toBe('copy');
    // ```
    let overlay_table: Vec<MountFacts> = the_overlay_machines_table();
    let mut overlay_reads: PlantedFileSystems = PlantedFileSystems {
        table: overlay_table.as_slice(),
        kinds_readable: true,
    };
    assert_eq!(
        leaves_out_another_file_system(
            Path::new("/tree"),
            Some(50),
            Path::new("/tree/file"),
            Some(51),
            &mut overlay_reads,
        ),
        Verdict::Copy,
        "the passage keeps {THE_OVERLAY_A_COPY_KEEPS:?}, and the rule copies it"
    );
    // What:     a second btrfs file system mounted at a point of its own carries another device number (66) and another source in the mount table.
    // Why:      This is the state the passage's left-out list names, so a rule that copied it would make that sentence untrue.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(leavesOut('/tree', 60, '/tree/otherbtrfs/data', 66, planted)).toBe('anotherFileSystem');
    // ```
    let btrfs_table: Vec<MountFacts> = the_btrfs_machines_table();
    let mut btrfs_reads: PlantedFileSystems = PlantedFileSystems {
        table: btrfs_table.as_slice(),
        kinds_readable: true,
    };
    assert_eq!(
        leaves_out_another_file_system(
            Path::new("/tree"),
            Some(60),
            Path::new("/tree/otherbtrfs/data"),
            Some(66),
            &mut btrfs_reads,
        ),
        Verdict::AnotherFileSystem,
        "the passage leaves out {ANOTHER_BTRFS_FILE_SYSTEM:?}, and the rule leaves it out"
    );
}
