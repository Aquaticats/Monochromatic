//! What:
//!  The leave-out list route against a real OpenZFS pool in the throwaway guest:
//!  one snapshot pair per change,
//!  compared with a full walk of the same snapshot,
//!  and the requests each change made.
//! Why:
//!  The pool's object facts answer paths and rename names in the kernel's own way,
//!  so only a real pool shows that the paths fit the comparison the walk uses,
//!  and the cases name every change kind the route must follow.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! for (const change of changes) expect(listRoute(change)).toEqual(fullWalk(change));
//! ```

use super::{
    COMMAND_CEILING,
    Fixture,
    ORIGIN_SNAPSHOT_MOUNTS_FOLDER,
    guest,
    output_of_the_started_child,
    spawn_owned,
};
use monochromatic_starting_and_watching_programs::starting_programs_catching_signals_and_keeping_their_output::captured_child_run_to_its_end::output_of_within_bound;
use git_policy_cli::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_prune::Prune;
use git_policy_cli::linux_file_and_disk_calls::the_names_a_trash_shares_and_the_manifest_it_records::the_names_and_the_manifest_of_the_trash::{
    MANIFEST_FILE_NAME,
    TRASH_PARENT,
};
use git_policy_cli::linux_file_and_disk_calls::the_names_a_trash_shares_and_the_manifest_it_records::worktree_trash_manifest::is_trash_name;
use git_policy_cli::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_changed_since_the_kept_list::{
    ChangedPath,
    DifferenceWork,
};
use git_policy_cli::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_leave_out_kept_list::{
    mode_is_folder,
    write_kept_list_atomically,
};
use git_policy_cli::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_leave_out_list_format::{
    LEAVE_OUT_RULES_VERSION,
    KeptLeftOut,
    KeptList,
    ObjectIdentity,
    read_kept_list,
};
use git_policy_cli::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::leave_out_list_names::{
    SnapshotIdentity,
};
use git_policy_cli::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_leave_out_pool_changes::{
    LiveTwoSnapshots,
};
use git_policy_cli::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_leave_out_pool_types::{
    ObjectsOfTwoSnapshots,
    PoolDifference,
};
use git_policy_cli::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_leave_out_pool_change_records::{
    changes_from_pool_records,
};
use git_policy_cli::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_leave_outs_from_kept_list_and_changes::{
    leave_outs_from_kept_list_and_changes,
};
use git_policy_cli::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_leave_out_changes_reconciler::{
    LeaveOutAnswer,
    LeftOutFolder,
    ListedChild,
    TreeOfTheSnapshot,
};
use std::collections::{
    HashMap,
    HashSet,
};
use std::ffi::OsStr;
use std::os::unix::ffi::OsStrExt as _;
use std::os::unix::fs::MetadataExt as _;
use std::os::unix::process::ExitStatusExt as _;
use std::path::{
    Path,
    PathBuf,
};
use std::process::{
    Child,
    Command,
    Output,
};

/// The dataset leaf this control adds below the guest pool.
const DATASET_LEAF: &str = "leave-outs-fixture";

/// The file name suffix of one slot's left-out record in the wrapper's record home.
const LEFT_OUT_CHANGES_SUFFIX: &str = ".left-out-changes";

/// Where the control's dataset is mounted in the guest.
const MOUNT: &str = "/root/leave-outs-fixture-mount";

/// Join two byte paths.
fn join_bytes(
    parent: &[u8],
    name: &[u8],
) -> Vec<u8> {
    if parent.is_empty() {
        return name.to_vec();
    }
    let mut joined: Vec<u8> = Vec::with_capacity(parent.len() + 1 + name.len());
    joined.extend_from_slice(parent);
    joined.push(b'/');
    joined.extend_from_slice(name);
    return joined;
}

/// One OpenZFS program's line without its newline.
fn zfs_line(
    fixture: &Fixture,
    arguments: &[&str],
) -> String {
    let output: Output = fixture.zfs(arguments);
    assert!(
        output.status.success(),
        "zfs {arguments:?} was refused: {}",
        String::from_utf8_lossy(output.stderr.as_slice())
    );
    return String::from_utf8_lossy(output.stdout.as_slice())
        .trim()
        .to_string();
}

/// One dataset property of a snapshot.
fn snapshot_identity(
    fixture: &Fixture,
    snapshot: &str,
) -> SnapshotIdentity {
    let guid_text: String = zfs_line(
        fixture,
        &["get", "-H", "-p", "-o", "value", "guid", snapshot],
    );
    let txg_text: String = zfs_line(
        fixture,
        &["get", "-H", "-p", "-o", "value", "createtxg", snapshot],
    );
    let guid: u64 = guid_text
        .parse()
        .unwrap_or_else(|_error| panic!("the snapshot's guid `{guid_text}` is not a number"));
    let creation_txg: u64 = txg_text
        .parse()
        .unwrap_or_else(|_error| panic!("the snapshot's createtxg `{txg_text}` is not a number"));
    return SnapshotIdentity {
        guid,
        creation_txg,
    };
}

/// Turn the kernel's object path into a relative repository path.
fn relative_pool_path(
    raw: &[u8],
    dataset: &str,
) -> Vec<u8> {
    let mut path: &[u8] = raw;
    while path.first() == Some(&b'/') {
        path = &path[1..];
    }
    if let Some(rest) = path.strip_prefix(dataset.as_bytes())
        && let Some(after) = rest.strip_prefix(b"/")
    {
        path = after;
    } else if let Some(rest) = path.strip_prefix(DATASET_LEAF.as_bytes())
        && let Some(after) = rest.strip_prefix(b"/")
    {
        path = after;
    }
    return path.to_vec();
}

/// Every folder's pool identity in one snapshot,
/// by relative path.
fn identities_in(
    _fixture: &Fixture,
    dataset: &str,
    snapshot: &str,
) -> HashMap<Vec<u8>, ObjectIdentity> {
    let mut live: LiveTwoSnapshots = LiveTwoSnapshots::open(snapshot, snapshot)
        .unwrap_or_else(|reason| panic!("the snapshot {snapshot} cannot be opened: {reason}"));
    let mut identities: HashMap<Vec<u8>, ObjectIdentity> = HashMap::new();
    let mut cursor: u64 = 0;
    loop {
        let next: Option<u64> = live.next_object(false, cursor).unwrap_or_else(|reason| {
            panic!("the objects of {snapshot} cannot be walked: {reason}")
        });
        let Some(object) = next else {
            break;
        };
        if object <= cursor {
            if cursor == 0 && object == 0 {
                cursor = 1;
                continue;
            }
            panic!("the object walk of {snapshot} gave {object} after {cursor}");
        }
        cursor = object;
        let found = live.facts(false, object).unwrap_or_else(|reason| {
            panic!("object {object} of {snapshot} has no facts: {reason}")
        });
        let Some(object_facts) = found else {
            continue;
        };
        if !mode_is_folder(object_facts.identity.mode) {
            continue;
        }
        let path: Vec<u8> = relative_pool_path(object_facts.path.as_slice(), dataset);
        identities.insert(path, object_facts.identity);
    }
    return identities;
}

/// One full walk of the mounted snapshot,
/// as the add's own rules see it.
fn whole_walk(
    root: &Path,
    tracked: &HashSet<Vec<u8>>,
) -> (Vec<(Vec<u8>, bool)>, u64) {
    let prune: Prune = Prune::main_checkout();
    let mut left_out: Vec<(Vec<u8>, bool)> = Vec::new();
    let mut pending: Vec<Vec<u8>> = vec![Vec::new()];
    let mut folders_walked: u64 = 0;
    while let Some(relative) = pending.pop() {
        folders_walked += 1;
        let directory: PathBuf = if relative.is_empty() {
            root.to_path_buf()
        } else {
            root.join(OsStr::from_bytes(relative.as_slice()))
        };
        let mut entries: Vec<(Vec<u8>, bool, u64)> = Vec::new();
        for item in std::fs::read_dir(directory.as_path()).expect("a folder lists") {
            let entry: std::fs::DirEntry = item.expect("an entry");
            let name: Vec<u8> = entry.file_name().as_bytes().to_vec();
            let kind: std::fs::FileType = entry.file_type().expect("a file type");
            let metadata: std::fs::Metadata = entry.metadata().expect("entry facts");
            entries.push((name, kind.is_dir(), metadata.ino()));
        }
        let names: Vec<Vec<u8>> = entries
            .iter()
            .map(|(name, _folder, _inode)| return name.clone())
            .collect();
        if !relative.is_empty()
            && prune.skips_checkout(names.as_slice())
            && !tracked.contains(relative.as_slice())
        {
            left_out.push((relative, true));
            continue;
        }
        for (name, folder, inode) in entries {
            if !folder {
                continue;
            }
            let child: Vec<u8> = join_bytes(relative.as_slice(), name.as_slice());
            if child == b".git" || child == b".claude/cli-git-trash" {
                continue;
            }
            if inode == 2 {
                continue;
            }
            if !tracked.contains(child.as_slice()) && prune.skips_path(child.as_slice()) {
                left_out.push((child, false));
            } else {
                pending.push(child);
            }
        }
    }
    left_out.sort_by(|left, right| return left.0.cmp(&right.0));
    return (left_out, folders_walked);
}

/// The kept list a full walk gives for one snapshot,
/// with each left-out folder's pool identity.
fn full_list(
    fixture: &Fixture,
    dataset: &str,
    snapshot: &str,
    tracked: &HashSet<Vec<u8>>,
) -> (KeptList, Vec<(Vec<u8>, bool)>, u64) {
    let (left_out, folders_walked) = whole_walk(Path::new(MOUNT), tracked);
    let identities: HashMap<Vec<u8>, ObjectIdentity> = identities_in(fixture, dataset, snapshot);
    let mut entries: Vec<KeptLeftOut> = Vec::new();
    for (relative, checkout) in &left_out {
        let identity: ObjectIdentity = *identities.get(relative.as_slice()).unwrap_or_else(|| {
            panic!(
                "the pool has no folder identity for `{}` in {snapshot}",
                String::from_utf8_lossy(relative.as_slice())
            )
        });
        entries.push(KeptLeftOut {
            relative: relative.clone(),
            checkout: *checkout,
            identity,
        });
    }
    entries.sort_by(|left, right| return left.relative.cmp(&right.relative));
    let list: KeptList = KeptList {
        snapshot: snapshot_identity(fixture, snapshot),
        rules_version: LEAVE_OUT_RULES_VERSION,
        folders_walked,
        walk_ms: 0,
        walked_at_seconds: 0,
        tracked_dirs_digest: 0,
        entries,
    };
    return (list, left_out, folders_walked);
}

/// The mounted tree the reconciliation reads.
struct MountedTree {
    /// The mounted snapshot root.
    root: PathBuf,
    /// Folder identities of the later snapshot.
    identities: HashMap<Vec<u8>, ObjectIdentity>,
}

impl TreeOfTheSnapshot for MountedTree {
    fn children_of(
        &mut self,
        relative: &[u8],
    ) -> Result<Vec<ListedChild>, String> {
        let directory: PathBuf = if relative.is_empty() {
            self.root.clone()
        } else {
            self.root.join(OsStr::from_bytes(relative))
        };
        let listing = std::fs::read_dir(directory.as_path()).map_err(|error| {
            return format!(
                "the folder `{}` cannot be listed ({error})",
                String::from_utf8_lossy(relative)
            );
        })?;
        let mut children: Vec<ListedChild> = Vec::new();
        for item in listing {
            let entry: std::fs::DirEntry = item.map_err(|error| {
                return format!(
                    "an entry of `{}` cannot be read ({error})",
                    String::from_utf8_lossy(relative)
                );
            })?;
            let name: Vec<u8> = entry.file_name().as_bytes().to_vec();
            let kind: std::fs::FileType = entry.file_type().map_err(|error| {
                return format!(
                    "the type of `{}` cannot be read ({error})",
                    String::from_utf8_lossy(name.as_slice())
                );
            })?;
            let metadata: std::fs::Metadata = entry.metadata().map_err(|error| {
                return format!(
                    "the facts of `{}` cannot be read ({error})",
                    String::from_utf8_lossy(name.as_slice())
                );
            })?;
            children.push(ListedChild {
                name,
                folder: kind.is_dir(),
                stand_in: metadata.ino() == 2,
            });
        }
        return Ok(children);
    }

    fn contains_folder(
        &mut self,
        relative: &[u8],
    ) -> Result<bool, String> {
        let path: PathBuf = if relative.is_empty() {
            self.root.clone()
        } else {
            self.root.join(OsStr::from_bytes(relative))
        };
        return match std::fs::symlink_metadata(path.as_path()) {
            Ok(_found) => Ok(true),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(false),
            Err(error) => Err(format!(
                "the folder {} cannot be examined ({error})",
                path.display()
            )),
        };
    }

    fn identity_of(
        &mut self,
        relative: &[u8],
    ) -> Result<ObjectIdentity, String> {
        return self.identities.get(relative).copied().ok_or_else(|| {
            return format!(
                "the pool gave no identity for `{}`",
                String::from_utf8_lossy(relative)
            );
        });
    }
}

/// Remove the control's dataset and mount folder however the test ends.
struct Trial {
    /// The guest fixture.
    fixture: Fixture,
    /// The control's dataset.
    dataset: String,
}

impl Drop for Trial {
    fn drop(&mut self) {
        let _destroyed: Output = self
            .fixture
            .zfs(&["destroy", "-r", "-f", self.dataset.as_str()]);
        let _gone_mount: std::io::Result<()> = std::fs::remove_dir_all(MOUNT);
    }
}

/// Write one file below the mounted fixture.
fn write_file(
    relative: &str,
    bytes: &[u8],
) {
    let path: PathBuf = Path::new(MOUNT).join(relative);
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).expect("the file's folder");
    }
    std::fs::write(path.as_path(), bytes).expect("the fixture file");
}

/// One case of the real-pool controls.
struct Case<'a> {
    /// The case's name in the printed measurement.
    label: &'a str,
    /// Tracked paths of the earlier snapshot.
    tracked_before: &'a HashSet<Vec<u8>>,
    /// Tracked paths of the later snapshot.
    tracked_after: &'a HashSet<Vec<u8>>,
    /// Whether the index-tracked paths changed since the earlier snapshot.
    tracked_changed: bool,
    /// Whether the answer must be the walk.
    expect_walk: bool,
}

/// Run one snapshot pair and compare the list route with the full walk.
fn run_case(
    fixture: &Fixture,
    dataset: &str,
    case: Case<'_>,
    mutate: impl FnOnce(),
) {
    let label: &str = case.label;
    let tracked_before: &HashSet<Vec<u8>> = case.tracked_before;
    let tracked_after: &HashSet<Vec<u8>> = case.tracked_after;
    let tracked_changed: bool = case.tracked_changed;
    let expect_walk: bool = case.expect_walk;
    let before: String = format!("{dataset}@{label}-before");
    let after: String = format!("{dataset}@{label}-after");
    let _snapshot: String = zfs_line(fixture, &["snapshot", before.as_str()]);
    let before_id: SnapshotIdentity = snapshot_identity(fixture, before.as_str());
    let (list, _before_full, folders_walked): (KeptList, Vec<(Vec<u8>, bool)>, u64) =
        full_list(fixture, dataset, before.as_str(), tracked_before);
    mutate();
    let (after_full, _after_folders): (Vec<(Vec<u8>, bool)>, u64) =
        whole_walk(Path::new(MOUNT), tracked_after);
    let _snapshot_after: String = zfs_line(fixture, &["snapshot", after.as_str()]);
    let after_id: SnapshotIdentity = snapshot_identity(fixture, after.as_str());
    let mut live: LiveTwoSnapshots = LiveTwoSnapshots::open(before.as_str(), after.as_str())
        .unwrap_or_else(|reason| panic!("the snapshot pair cannot be opened: {reason}"));
    let (records, work) = live
        .difference_records()
        .unwrap_or_else(|reason| panic!("case {label}: the pool difference fails: {reason}"));
    let record_count: usize = records.len();
    let (changes, pool_work, pool_walk): (Vec<ChangedPath>, DifferenceWork, Option<String>) =
        match changes_from_pool_records(records.as_slice(), list.folders_walked, work, &mut live) {
            PoolDifference::Changes {
                snapshot: difference,
            } => (difference.changes, difference.work, None),
            PoolDifference::Walk {
                work: walk_work,
                reason,
            } => (Vec::new(), walk_work, Some(reason)),
        };
    if let Some(reason) = pool_walk {
        assert!(
            expect_walk,
            "case {label}: the pool difference chose the walk unexpectedly: {reason}"
        );
        assert_eq!(
            after_full, _before_full,
            "case {label}: the full walk after the change differs from the full walk before"
        );
        println!(
            "LEAVE_OUT_POOL_REAL case={label} answer=walk-by-pool pool_requests={} objects_asked={} bytes_read={} path_bytes_read={} diff_records={record_count} folders_walked={folders_walked} left_out={} reason={reason:?}",
            pool_work.pool_requests,
            pool_work.objects_asked,
            pool_work.bytes_read,
            pool_work.path_bytes_read,
            after_full.len(),
        );
        return;
    }
    let identities: HashMap<Vec<u8>, ObjectIdentity> =
        identities_in(fixture, dataset, after.as_str());
    let mut tree: MountedTree = MountedTree {
        root: PathBuf::from(MOUNT),
        identities,
    };
    let answer: LeaveOutAnswer = leave_outs_from_kept_list_and_changes(
        &list,
        before_id,
        after_id,
        changes.as_slice(),
        tracked_changed,
        tracked_after,
        Prune::main_checkout(),
        &mut tree,
    );
    match answer {
        LeaveOutAnswer::FromList(from_list) => {
            let left_out: Vec<LeftOutFolder> = from_list.left_out;
            let new_list: KeptList = from_list.list;
            let list_work = from_list.work;
            assert!(
                !expect_walk,
                "case {label}: the list route answered from the list where the walk must answer"
            );
            let found: Vec<(Vec<u8>, bool)> = left_out
                .iter()
                .map(|entry: &LeftOutFolder| return (entry.relative.clone(), entry.checkout))
                .collect();
            assert_eq!(
                found, after_full,
                "case {label}: the list route and the full walk disagree"
            );
            assert_eq!(
                new_list.entries.len(),
                after_full.len(),
                "case {label}: the kept list holds a different count than the full walk"
            );
            for entry in &new_list.entries {
                let expected: &ObjectIdentity = tree
                    .identities
                    .get(entry.relative.as_slice())
                    .unwrap_or_else(|| panic!("case {label}: no identity for a listed folder"));
                assert_eq!(
                    &entry.identity,
                    expected,
                    "case {label}: the kept list identity differs from the pool's for `{}`",
                    String::from_utf8_lossy(entry.relative.as_slice())
                );
            }
            println!(
                "LEAVE_OUT_POOL_REAL case={label} answer=from-list pool_requests={} objects_asked={} bytes_read={} path_bytes_read={} diff_records={record_count} changes={} folders_walked={folders_walked} left_out={} folders_listed={} entries_listed={} identity_lookups={}",
                pool_work.pool_requests,
                pool_work.objects_asked,
                pool_work.bytes_read,
                pool_work.path_bytes_read,
                changes.len(),
                after_full.len(),
                list_work.folders_listed,
                list_work.entries_listed,
                list_work.identity_lookups,
            );
        }
        LeaveOutAnswer::Walk(reason) => {
            assert!(
                expect_walk,
                "case {label}: the list route chose the walk unexpectedly: {reason}"
            );
            assert!(
                reason.contains("index-tracked paths changed")
                    || reason.contains("names ")
                    || reason.contains("changes name"),
                "case {label}: the walk reason does not name the cause: {reason}"
            );
            println!(
                "LEAVE_OUT_POOL_REAL case={label} answer=walk-by-list pool_requests={} objects_asked={} bytes_read={} path_bytes_read={} diff_records={record_count} changes={} folders_walked={folders_walked} left_out={} reason={reason:?}",
                pool_work.pool_requests,
                pool_work.objects_asked,
                pool_work.bytes_read,
                pool_work.path_bytes_read,
                changes.len(),
                after_full.len(),
            );
        }
    }
}

/// Fill the control's mounted dataset with the tree every case starts from.
fn fill_the_tree() {
    write_file("plain.txt", b"plain\n");
    for index in 1..=100 {
        write_file(
            format!("keep/f{index}/file.txt").as_str(),
            format!("file {index}\n").as_bytes(),
        );
    }
    write_file("app/keep.txt", b"app\n");
    write_file("app/.cache/blob.bin", b"cached\n");
    write_file("checkout/.git", b"gitdir: somewhere\n");
    write_file("checkout/readme.txt", b"checkout\n");
    write_file("ignored/.pnpm-store/data", b"stored\n");
    write_file("keep/f4/.gradle/marker", b"gradle\n");
}

/// The real pool's difference agrees with the full walk for every named change,
/// and the requests each change made are printed.
#[test]
fn the_pool_difference_agrees_with_the_full_walk_for_each_change() {
    if !guest() {
        return;
    }
    let fixture: Fixture = Fixture::bare();
    let dataset: String = format!("{}/{}", fixture.pool, DATASET_LEAF);
    let _gone: Output = fixture.zfs(&["destroy", "-r", "-f", dataset.as_str()]);
    let _gone_mount: std::io::Result<()> = std::fs::remove_dir_all(MOUNT);
    std::fs::create_dir_all(MOUNT).expect("the mount folder");
    let _created: String = zfs_line(
        &fixture,
        &[
            "create",
            "-o",
            "atime=off",
            "-o",
            format!("mountpoint={MOUNT}").as_str(),
            dataset.as_str(),
        ],
    );
    let _trial: Trial = Trial {
        fixture: Fixture {
            root: fixture.root.clone(),
            pool: fixture.pool.clone(),
            sbin: fixture.sbin.clone(),
            wrapper: fixture.wrapper.clone(),
        },
        dataset: dataset.clone(),
    };
    fill_the_tree();
    let mut tracked: HashSet<Vec<u8>> = HashSet::new();
    run_case(
        &fixture,
        dataset.as_str(),
        Case {
            label: "nothing-changed",
            tracked_before: &tracked,
            tracked_after: &tracked,
            tracked_changed: false,
            expect_walk: false,
        },
        || {},
    );
    run_case(
        &fixture,
        dataset.as_str(),
        Case {
            label: "one-file",
            tracked_before: &tracked,
            tracked_after: &tracked,
            tracked_changed: false,
            expect_walk: false,
        },
        || write_file("keep/f1/file.txt", b"changed\n"),
    );
    run_case(
        &fixture,
        dataset.as_str(),
        Case {
            label: "folder-made",
            tracked_before: &tracked,
            tracked_after: &tracked,
            tracked_changed: false,
            expect_walk: false,
        },
        || {
            write_file("made/a.txt", b"a\n");
            write_file("made/b.txt", b"b\n");
        },
    );
    run_case(
        &fixture,
        dataset.as_str(),
        Case {
            label: "folder-removed",
            tracked_before: &tracked,
            tracked_after: &tracked,
            tracked_changed: false,
            expect_walk: false,
        },
        || {
            std::fs::remove_dir_all(Path::new(MOUNT).join("ignored/.pnpm-store"))
                .expect("the ignored folder goes");
        },
    );
    run_case(
        &fixture,
        dataset.as_str(),
        Case {
            label: "folder-renamed",
            tracked_before: &tracked,
            tracked_after: &tracked,
            tracked_changed: false,
            expect_walk: false,
        },
        || {
            std::fs::rename(
                Path::new(MOUNT).join("keep/f4"),
                Path::new(MOUNT).join("keep/f4-moved"),
            )
            .expect("the folder moves");
        },
    );
    run_case(
        &fixture,
        dataset.as_str(),
        Case {
            label: "file-replaced-by-folder",
            tracked_before: &tracked,
            tracked_after: &tracked,
            tracked_changed: false,
            expect_walk: false,
        },
        || {
            std::fs::remove_file(Path::new(MOUNT).join("plain.txt")).expect("the file goes");
            write_file("plain.txt/inner.txt", b"inner\n");
            write_file("plain.txt/.cache/blob.bin", b"cached now\n");
        },
    );
    let mut tracked_after: HashSet<Vec<u8>> = tracked.clone();
    tracked_after.insert(b"app/.cache".to_vec());
    run_case(
        &fixture,
        dataset.as_str(),
        Case {
            label: "ignored-folder-becomes-tracked",
            tracked_before: &tracked,
            tracked_after: &tracked_after,
            tracked_changed: true,
            expect_walk: true,
        },
        || {},
    );
    tracked = tracked_after;
    run_case(
        &fixture,
        dataset.as_str(),
        Case {
            label: "two-snapshots-far-apart",
            tracked_before: &tracked,
            tracked_after: &tracked,
            tracked_changed: false,
            expect_walk: true,
        },
        || {
            for index in 0..150 {
                write_file(
                    format!("many/file-{index}.txt").as_str(),
                    format!("many {index}\n").as_bytes(),
                );
            }
        },
    );
}

//region A real add twice, comparing the second add's list with a full walk

/// The first add's slot in each pair.
const FIRST_SLOT: &str = "pool-list-a";

/// The second add's slot in each pair.
const SECOND_SLOT: &str = "pool-list-b";

/// Where a second add's origin snapshot is mounted for the full walk.
const SECOND_SNAPSHOT_MOUNT: &str = "/root/leave-out-pool-snapshot-mount";

/// The directories the index tracks something in,
/// read the way the add reads them.
fn tracked_dirs_of(fixture: &Fixture) -> HashSet<Vec<u8>> {
    let mut command: Command = Command::new("/usr/bin/git");
    command
        .current_dir(fixture.root.as_path())
        .env_clear()
        .env("PATH", "/usr/bin:/bin")
        .env("HOME", fixture.home_folder())
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .args(["ls-files", "-z"]);
    let output: Output =
        output_of_within_bound(&mut command, COMMAND_CEILING).expect("git ls-files runs");
    assert!(
        output.status.success(),
        "git ls-files failed: {}",
        String::from_utf8_lossy(output.stderr.as_slice())
    );
    let mut directories: HashSet<Vec<u8>> = HashSet::new();
    for entry in output.stdout.split(|byte| return *byte == 0) {
        if entry.is_empty() {
            continue;
        }
        let mut end: usize = entry.len();
        while let Some(at) = entry[..end].iter().rposition(|byte| return *byte == b'/') {
            if !directories.insert(entry[..at].to_vec()) {
                break;
            }
            end = at;
        }
    }
    return directories;
}

/// The full walk of the mounted snapshot at the moment the add saw it,
/// including entries for registered worktrees,
/// which the kept list also holds.
fn full_walk_as_the_add_saw(
    mount: &Path,
    tracked: &HashSet<Vec<u8>>,
) -> Vec<(Vec<u8>, bool)> {
    let (left_out, _folders): (Vec<(Vec<u8>, bool)>, u64) = whole_walk(mount, tracked);
    return left_out;
}

/// One case of the pair of adds.
#[derive(Clone, Copy)]
enum AddCase {
    /// The source stays as the first add left it.
    NothingChanged,
    /// A new build folder appears between the adds.
    BuildMade,
    /// A build folder is renamed between the adds.
    BuildRenamed,
    /// A build folder is removed between the adds.
    BuildRemoved,
    /// A build folder is filled with many files between the adds.
    BuildFilled,
    /// A left-out folder becomes tracked between the adds.
    FolderBecameTracked,
    /// A tracked folder is no longer tracked between the adds.
    FolderNoLongerTracked,
    /// A left-out folder is replaced by a symbolic link.
    FolderReplacedByLink,
    /// A hard link and a name holding a newline are made in left-out folders.
    HardLinkAndNewline,
    /// Several thousand small changes are made between the adds.
    ManySmallChanges,
    /// The earlier add's worktree and snapshot are gone before the second add.
    EarlierGone,
    /// The earlier list file is cut in half before the second add.
    ListCutInHalf,
    /// The earlier list names other leave-out rules.
    ListNamesOtherRules,
    /// The first add is killed after its search and before its list is written.
    FirstKillBeforeListWrite,
    /// The first add is killed after writing its temporary list and before the rename.
    FirstKillDuringListWrite,
    /// The first add stands;
    /// the second add is killed after its search and before its list is written;
    /// then the same command runs again.
    SecondKillBeforeListWrite,
    /// The first add stands;
    /// the second add is killed after writing its temporary list and before the rename;
    /// then the same command runs again.
    SecondKillDuringListWrite,
    /// A registered worktree inside the source loses its registration
    /// while its folder stays.
    RegistrationRemoved,
    /// Folders are moved out of `.git` and out of the trash into visible places.
    FolderMovedOutOfGitAndTrash,
    /// Folders with rule names are moved into `.git` and into the trash.
    FolderMovedIntoGitAndTrash,
}

impl AddCase {
    fn label(&self) -> &'static str {
        return match self {
            AddCase::NothingChanged => "nothing-changed",
            AddCase::BuildMade => "build-made",
            AddCase::BuildRenamed => "build-renamed",
            AddCase::BuildRemoved => "build-removed",
            AddCase::BuildFilled => "build-filled",
            AddCase::FolderBecameTracked => "folder-became-tracked",
            AddCase::FolderNoLongerTracked => "folder-no-longer-tracked",
            AddCase::FolderReplacedByLink => "folder-replaced-by-link",
            AddCase::HardLinkAndNewline => "hard-link-and-newline",
            AddCase::ManySmallChanges => "many-small-changes",
            AddCase::EarlierGone => "earlier-gone",
            AddCase::ListCutInHalf => "list-cut-in-half",
            AddCase::ListNamesOtherRules => "list-names-other-rules",
            AddCase::FirstKillBeforeListWrite => "first-kill-before-list-write",
            AddCase::FirstKillDuringListWrite => "first-kill-during-list-write",
            AddCase::SecondKillBeforeListWrite => "second-kill-before-list-write",
            AddCase::SecondKillDuringListWrite => "second-kill-during-list-write",
            AddCase::RegistrationRemoved => "registration-removed",
            AddCase::FolderMovedOutOfGitAndTrash => "folder-moved-out-of-git-and-trash",
            AddCase::FolderMovedIntoGitAndTrash => "folder-moved-into-git-and-trash",
        };
    }

    /// The route the second add must take,
    /// or nothing when either is right.
    fn expected_way(&self) -> Option<&'static str> {
        return match self {
            AddCase::NothingChanged => Some("list"),
            AddCase::BuildMade
            | AddCase::BuildRenamed
            | AddCase::BuildRemoved
            | AddCase::BuildFilled
            | AddCase::FolderReplacedByLink
            | AddCase::HardLinkAndNewline
            | AddCase::ManySmallChanges
            | AddCase::FolderMovedOutOfGitAndTrash
            | AddCase::FolderMovedIntoGitAndTrash => None,
            AddCase::FolderBecameTracked
            | AddCase::FolderNoLongerTracked
            | AddCase::EarlierGone
            | AddCase::ListCutInHalf
            | AddCase::ListNamesOtherRules
            | AddCase::FirstKillBeforeListWrite
            | AddCase::FirstKillDuringListWrite => Some("walk"),
            AddCase::SecondKillBeforeListWrite
            | AddCase::SecondKillDuringListWrite
            | AddCase::RegistrationRemoved => Some("list"),
        };
    }
}

/// The one kept list a slot wrote in the record home.
fn list_of_slot(
    fixture: &Fixture,
    slot: &str,
) -> KeptList {
    let prefix: String = format!("{slot}.leave-out-list.");
    let home: PathBuf = fixture.home();
    for item in std::fs::read_dir(home.as_path()).expect("the record home lists") {
        let entry: std::fs::DirEntry = item.expect("an entry");
        let name: String = entry.file_name().to_string_lossy().into_owned();
        if name.starts_with(prefix.as_str()) {
            return read_kept_list(entry.path().as_path()).expect("the kept list reads");
        }
    }
    panic!("no kept list stands for {slot} in {}", home.display());
}

/// The kept list files in the record home.
fn list_files_of(
    fixture: &Fixture,
    slot: &str,
) -> Vec<PathBuf> {
    let prefix: String = format!("{slot}.leave-out-list.");
    let home: PathBuf = fixture.home();
    let Ok(listing) = std::fs::read_dir(home.as_path()) else {
        return Vec::new();
    };
    return listing
        .flatten()
        .map(|entry| return entry.path())
        .filter(|path| {
            return path
                .file_name()
                .is_some_and(|name| return name.to_string_lossy().starts_with(prefix.as_str()));
        })
        .collect();
}

/// Print what the killed add left in its clone and its records,
/// so a run shows who made the trash and which record explains it.
fn report_the_killed_adds_trash(
    fixture: &Fixture,
    slot: &str,
    label: &str,
    step: &str,
) {
    let slot_path: PathBuf = fixture.slot(slot);
    let trash_parent: PathBuf = slot_path.join(TRASH_PARENT);
    let mut trashes: usize = 0;
    let mut manifests: usize = 0;
    let mut entries: usize = 0;
    if let Ok(listing) = std::fs::read_dir(trash_parent.as_path()) {
        for entry in listing.flatten() {
            let Some(name) = entry.file_name().to_str().map(String::from) else {
                continue;
            };
            if !entry.file_type().is_ok_and(|kind| return kind.is_dir()) {
                continue;
            }
            if !is_trash_name(name.as_str()) {
                continue;
            }
            trashes += 1;
            if entry.path().join(MANIFEST_FILE_NAME).is_file() {
                manifests += 1;
            }
            if let Ok(inside) = std::fs::read_dir(entry.path().as_path()) {
                for item in inside.flatten() {
                    if item.file_name().to_str() != Some(MANIFEST_FILE_NAME) {
                        entries += 1;
                    }
                }
            }
        }
    }
    let left_out_record: PathBuf = fixture
        .home()
        .join(format!("{slot}{LEFT_OUT_CHANGES_SUFFIX}"));
    let temp_lists: usize = std::fs::read_dir(fixture.home().as_path())
        .map(|listing| {
            return listing
                .flatten()
                .filter(|entry| {
                    return entry
                        .file_name()
                        .to_string_lossy()
                        .starts_with(".cli-git-leave-out-list-");
                })
                .count();
        })
        .unwrap_or(0);
    println!(
        "LEAVE_OUT_POOL_KILL case={label} slot={slot} step={step} trash_parent_exists={} trashes={trashes} manifests={manifests} trash_entries={entries} left_out_record={} temp_lists={temp_lists}",
        trash_parent.is_dir(),
        left_out_record.is_file(),
    );
}

/// Make one relative folder tree under the source.
fn make_in_source(
    fixture: &Fixture,
    relative: &str,
) -> PathBuf {
    let path: PathBuf = fixture.root.join(relative);
    std::fs::create_dir_all(path.as_path()).expect("the fixture folder");
    return path;
}

/// Remove every folder and registration this control made in the source.
fn remove_cases_in_source(fixture: &Fixture) {
    let worktrees: PathBuf = fixture.common().join("worktrees");
    if let Ok(listing) = std::fs::read_dir(worktrees.as_path()) {
        for entry in listing.flatten() {
            let Ok(recorded) = std::fs::read(entry.path().join("gitdir")) else {
                continue;
            };
            let line: String = String::from_utf8_lossy(recorded.as_slice())
                .trim()
                .to_string();
            let Some(root) = Path::new(line.as_str()).parent() else {
                continue;
            };
            let Some(relative) = root.strip_prefix(fixture.root.as_path()).ok() else {
                continue;
            };
            if relative.to_string_lossy().starts_with("lo-case-") {
                let _removed: std::io::Result<()> = std::fs::remove_dir_all(entry.path());
            }
        }
    }
    for item in std::fs::read_dir(fixture.root.as_path()).expect("the source lists") {
        let entry: std::fs::DirEntry = item.expect("an entry");
        let name: String = entry.file_name().to_string_lossy().into_owned();
        if name.starts_with("lo-case-") || name == "lo-bulk" {
            let _removed: std::io::Result<()> = std::fs::remove_dir_all(entry.path());
        }
    }
    if let Ok(listing) = std::fs::read_dir(fixture.common().as_path()) {
        for entry in listing.flatten() {
            let name: String = entry.file_name().to_string_lossy().into_owned();
            if name.starts_with("lo-case-") {
                let _removed: std::io::Result<()> = std::fs::remove_dir_all(entry.path());
            }
        }
    }
    for trash_name in ["a".repeat(40), "b".repeat(40)] {
        let trash: PathBuf = fixture.root.join(TRASH_PARENT).join(trash_name);
        let _removed: std::io::Result<()> = std::fs::remove_dir_all(trash.as_path());
    }
}

/// Mount one snapshot read-only for the full walk,
/// and unmount it when dropped.
struct SnapshotMount {
    /// Where the snapshot stands.
    mount: PathBuf,
}

impl Drop for SnapshotMount {
    fn drop(&mut self) {
        let mut unmount: Command = Command::new("/usr/bin/umount");
        unmount.arg(self.mount.as_path());
        let _unmounted: Output =
            output_of_within_bound(&mut unmount, COMMAND_CEILING).expect("umount runs");
    }
}

/// Mount the snapshot at the control's mount folder and answer the guard that unmounts it.
fn mount_snapshot(snapshot: &str) -> SnapshotMount {
    let mount: PathBuf = PathBuf::from(SECOND_SNAPSHOT_MOUNT);
    let _gone: std::io::Result<()> = std::fs::remove_dir_all(mount.as_path());
    std::fs::create_dir_all(mount.as_path()).expect("the snapshot mount folder");
    let mut command: Command = Command::new("/usr/bin/mount");
    command
        .args(["-t", "zfs", "-o", "ro,nosuid,nodev"])
        .arg(snapshot)
        .arg(mount.as_path());
    let mounted: Output =
        output_of_within_bound(&mut command, COMMAND_CEILING).expect("mount runs");
    assert!(
        mounted.status.success(),
        "the snapshot {snapshot} cannot be mounted: {}",
        String::from_utf8_lossy(mounted.stderr.as_slice())
    );
    return SnapshotMount {
        mount,
    };
}

/// Remove the earlier add's clone,
/// worktree and origin snapshot but keep its list file.
fn forget_the_earlier_add(
    fixture: &Fixture,
    slot: &str,
) {
    let path: PathBuf = fixture.slot(slot);
    let table: String = std::fs::read_to_string("/proc/self/mountinfo").unwrap_or_default();
    for line in table.lines() {
        let Some(point) = line.split(' ').nth(4) else {
            continue;
        };
        if point != path.to_str().unwrap_or("") && !point.starts_with(ORIGIN_SNAPSHOT_MOUNTS_FOLDER)
        {
            continue;
        }
        let mut unmount: Command = Command::new("/usr/bin/umount");
        unmount.arg(point);
        let unmounted: Output =
            output_of_within_bound(&mut unmount, COMMAND_CEILING).expect("umount runs");
        assert!(
            unmounted.status.success(),
            "the earlier add's mount at {point} cannot be unmounted: {}",
            String::from_utf8_lossy(unmounted.stderr.as_slice())
        );
    }
    let clone: String = fixture.clone(slot);
    let destroyed: Output = fixture.zfs(&["destroy", "-r", "-f", clone.as_str()]);
    assert!(
        destroyed.status.success() || !fixture.dataset_stands(clone.as_str()),
        "the earlier clone {clone} cannot be destroyed: {}",
        String::from_utf8_lossy(destroyed.stderr.as_slice())
    );
    assert!(
        !fixture.dataset_stands(clone.as_str()),
        "the earlier clone {clone} is gone"
    );
    let binding = fixture.binding(slot).expect("the earlier binding");
    let snapshot: &str = binding.origin_snapshot.as_str();
    let snapshot_gone: Output = fixture.zfs(&["destroy", snapshot]);
    assert!(
        snapshot_gone.status.success() || !fixture.snapshot_stands(snapshot),
        "the earlier snapshot {snapshot} cannot be destroyed: {}",
        String::from_utf8_lossy(snapshot_gone.stderr.as_slice())
    );
    assert!(
        !fixture.snapshot_stands(snapshot),
        "the earlier snapshot {snapshot} is gone"
    );
    let mut remove: Command = Command::new("/usr/bin/git");
    remove
        .current_dir(fixture.root.as_path())
        .env_clear()
        .env("PATH", "/usr/bin:/bin")
        .env("HOME", fixture.home_folder())
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .args([
            "worktree",
            "remove",
            "--force",
            "--force",
            path.to_str().expect("a text path"),
        ]);
    let removed: Output =
        output_of_within_bound(&mut remove, COMMAND_CEILING).expect("git worktree remove runs");
    assert!(
        removed.status.success(),
        "the earlier worktree {slot} cannot be removed: {}",
        String::from_utf8_lossy(removed.stderr.as_slice())
    );
}

/// Reset the source to the commit the fixture started from and drop our folders.
fn reset_source(
    fixture: &Fixture,
    base: &str,
) {
    remove_cases_in_source(fixture);
    let mut reset: Command = Command::new("/usr/bin/git");
    reset
        .current_dir(fixture.root.as_path())
        .env_clear()
        .env("PATH", "/usr/bin:/bin")
        .env("HOME", fixture.home_folder())
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .args(["reset", "--hard", base]);
    let output: Output =
        output_of_within_bound(&mut reset, COMMAND_CEILING).expect("git reset runs");
    assert!(
        output.status.success(),
        "the source cannot be reset: {}",
        String::from_utf8_lossy(output.stderr.as_slice())
    );
}

/// Run one case and catch its failure so the next cases still run.
fn run_add_pair_case(
    fixture: &Fixture,
    base: &str,
    case: AddCase,
) -> Result<(), String> {
    let label: &str = case.label();
    let outcome = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        run_add_pair_case_inner(fixture, base, case);
    }));
    fixture.clear_the_slot(FIRST_SLOT);
    fixture.clear_the_slot(SECOND_SLOT);
    reset_source(fixture, base);
    return match outcome {
        Ok(()) => Ok(()),
        Err(payload) => {
            let message: String = if let Some(text) = payload.downcast_ref::<String>() {
                text.clone()
            } else if let Some(text) = payload.downcast_ref::<&str>() {
                (*text).to_string()
            } else {
                String::from("a case panicked with a value that is not text")
            };
            Err(format!("case {label}: {message}"))
        }
    };
}

/// Run one case's two adds and compare the second list with the full walk
/// before checking which route answered.
fn run_add_pair_case_inner(
    fixture: &Fixture,
    base: &str,
    case: AddCase,
) {
    let label: &str = case.label();
    fixture.clear_the_slot(FIRST_SLOT);
    fixture.clear_the_slot(SECOND_SLOT);
    reset_source(fixture, base);
    match case {
        AddCase::FolderBecameTracked => {
            make_in_source(fixture, "lo-case-tracked/.gradle");
            std::fs::write(
                fixture.root.join("lo-case-tracked/.gradle/keep.txt"),
                b"tracked\n",
            )
            .expect("the file that later becomes tracked");
        }
        AddCase::FolderNoLongerTracked => {
            make_in_source(fixture, "lo-case-untracked/.cache");
            std::fs::write(
                fixture.root.join("lo-case-untracked/.cache/keep.txt"),
                b"kept\n",
            )
            .expect("the tracked file");
            fixture.git(&["add", "-f", "--", "lo-case-untracked/.cache/keep.txt"]);
            fixture.git(&[
                "-c",
                "user.name=Fixture",
                "-c",
                "user.email=fixture@example.invalid",
                "commit",
                "--quiet",
                "-m",
                "track the cache",
            ]);
        }
        AddCase::BuildRenamed | AddCase::BuildRemoved | AddCase::BuildFilled => {
            make_in_source(fixture, "lo-case-build/.gradle");
            std::fs::write(fixture.root.join("lo-case-build/.gradle/one.txt"), b"one\n")
                .expect("the folder's file");
        }
        AddCase::FolderReplacedByLink => {
            make_in_source(fixture, "lo-case-link/.gradle");
            std::fs::write(fixture.root.join("lo-case-link/.gradle/one.txt"), b"one\n")
                .expect("the folder's file");
            make_in_source(fixture, "lo-case-link/target");
        }
        AddCase::EarlierGone
        | AddCase::ListCutInHalf
        | AddCase::ListNamesOtherRules
        | AddCase::FirstKillBeforeListWrite
        | AddCase::FirstKillDuringListWrite
        | AddCase::SecondKillBeforeListWrite
        | AddCase::SecondKillDuringListWrite => {
            make_in_source(fixture, "lo-case-base/.gradle");
            std::fs::write(fixture.root.join("lo-case-base/.gradle/one.txt"), b"one\n")
                .expect("the folder's file");
        }
        AddCase::RegistrationRemoved => {
            let nested: PathBuf = fixture.root.join("lo-case-registered-nested");
            let _gone: std::io::Result<()> = std::fs::remove_dir_all(nested.as_path());
            fixture.git(&[
                "worktree",
                "add",
                "--quiet",
                "--no-checkout",
                "--detach",
                nested.to_str().expect("a text path"),
                "HEAD",
            ]);
        }
        AddCase::FolderMovedOutOfGitAndTrash => {
            make_in_source(fixture, ".git/lo-case-out-git/.gradle");
            std::fs::write(
                fixture.root.join(".git/lo-case-out-git/.gradle/one.txt"),
                b"one\n",
            )
            .expect("the git-hidden folder's file");
            let trash_item: PathBuf = fixture
                .root
                .join(TRASH_PARENT)
                .join("a".repeat(40))
                .join("d0");
            std::fs::create_dir_all(trash_item.join(".gradle").as_path())
                .expect("the trash-hidden folder");
            std::fs::write(trash_item.join(".gradle/one.txt"), b"one\n")
                .expect("the trash-hidden folder's file");
        }
        AddCase::FolderMovedIntoGitAndTrash => {
            make_in_source(fixture, "lo-case-in-git/.gradle");
            std::fs::write(
                fixture.root.join("lo-case-in-git/.gradle/one.txt"),
                b"one\n",
            )
            .expect("the visible git folder's file");
            make_in_source(fixture, "lo-case-in-trash/.gradle");
            std::fs::write(
                fixture.root.join("lo-case-in-trash/.gradle/one.txt"),
                b"one\n",
            )
            .expect("the visible trash folder's file");
        }
        _ => {}
    }
    let first_kill_step: Option<&str> = match case {
        AddCase::FirstKillBeforeListWrite => Some("leave-out-list"),
        AddCase::FirstKillDuringListWrite => Some("leave-out-list-writing"),
        _ => None,
    };
    let second_kill_step: Option<&str> = match case {
        AddCase::SecondKillBeforeListWrite => Some("leave-out-list"),
        AddCase::SecondKillDuringListWrite => Some("leave-out-list-writing"),
        _ => None,
    };
    if let Some(step) = first_kill_step {
        let mut command: Command = fixture.add_command(FIRST_SLOT, Some(step));
        let child: Child = spawn_owned(&mut command).expect("the killed add starts");
        fixture.serve_the_real_handler_until_end(&child);
        let killed: Output = output_of_the_started_child(child);
        assert_eq!(
            killed.status.signal(),
            Some(libc::SIGKILL),
            "case {label}: the stop switch killed the first add at {step}: {}",
            String::from_utf8_lossy(killed.stderr.as_slice())
        );
        assert!(
            list_files_of(fixture, FIRST_SLOT).is_empty(),
            "case {label}: the killed add left no complete kept list"
        );
        let temp: Vec<PathBuf> = std::fs::read_dir(fixture.home().as_path())
            .expect("the record home")
            .flatten()
            .map(|entry| return entry.path())
            .filter(|path| {
                return path.file_name().is_some_and(|name| {
                    return name
                        .to_string_lossy()
                        .starts_with(".cli-git-leave-out-list-");
                });
            })
            .collect();
        assert_eq!(
            temp.len(),
            if matches!(case, AddCase::FirstKillDuringListWrite) {
                1
            } else {
                0
            },
            "case {label}: the temporary list count after the kill at {step}"
        );
        report_the_killed_adds_trash(fixture, FIRST_SLOT, label, step);
    } else {
        let first: Output = fixture.run_add(FIRST_SLOT);
        assert!(
            first.status.success(),
            "case {label}: the first add failed: {}",
            String::from_utf8_lossy(first.stderr.as_slice())
        );
        match case {
            AddCase::BuildMade => {
                make_in_source(fixture, "lo-case-made/.gradle");
                std::fs::write(
                    fixture.root.join("lo-case-made/.gradle/file.txt"),
                    b"made\n",
                )
                .expect("the made folder's file");
            }
            AddCase::BuildRenamed => {
                std::fs::rename(
                    fixture.root.join("lo-case-build/.gradle"),
                    fixture.root.join("lo-case-build/moved"),
                )
                .expect("the build folder moves");
            }
            AddCase::BuildRemoved => {
                std::fs::remove_dir_all(fixture.root.join("lo-case-build/.gradle"))
                    .expect("the build folder goes");
            }
            AddCase::BuildFilled => {
                let folder: PathBuf = fixture.root.join("lo-case-build/.gradle/many");
                std::fs::create_dir_all(folder.as_path()).expect("the filled folder");
                for index in 0..2_000 {
                    std::fs::write(
                        folder.join(format!("file-{index}.txt")),
                        format!("filled {index}\n"),
                    )
                    .expect("a filled file");
                }
            }
            AddCase::FolderBecameTracked => {
                fixture.git(&["add", "-f", "--", "lo-case-tracked/.gradle/keep.txt"]);
                fixture.git(&[
                    "-c",
                    "user.name=Fixture",
                    "-c",
                    "user.email=fixture@example.invalid",
                    "commit",
                    "--quiet",
                    "-m",
                    "track it",
                ]);
            }
            AddCase::FolderNoLongerTracked => {
                fixture.git(&[
                    "rm",
                    "--cached",
                    "--quiet",
                    "--",
                    "lo-case-untracked/.cache/keep.txt",
                ]);
                fixture.git(&[
                    "-c",
                    "user.name=Fixture",
                    "-c",
                    "user.email=fixture@example.invalid",
                    "commit",
                    "--quiet",
                    "-m",
                    "no longer tracked",
                ]);
            }
            AddCase::FolderReplacedByLink => {
                std::fs::remove_dir_all(fixture.root.join("lo-case-link/.gradle"))
                    .expect("the folder goes");
                std::os::unix::fs::symlink(
                    fixture.root.join("lo-case-link/target"),
                    fixture.root.join("lo-case-link/.gradle"),
                )
                .expect("the link stands");
            }
            AddCase::HardLinkAndNewline => {
                make_in_source(fixture, "lo-case-weird/we\nird/.gradle");
                let linked: PathBuf = fixture.root.join("lo-case-weird/we\nird/.gradle/one.txt");
                std::fs::write(linked.as_path(), b"one\n").expect("the file");
                std::fs::hard_link(
                    linked.as_path(),
                    fixture.root.join("lo-case-weird/we\nird/.gradle/hard.txt"),
                )
                .expect("the hard link");
            }
            AddCase::ManySmallChanges => {
                for index in 0..3_000 {
                    let folder: String = format!("lo-case-many/file-{}/.gradle", index % 40);
                    let path: PathBuf =
                        make_in_source(fixture, folder.as_str()).join(format!("small-{index}.txt"));
                    std::fs::write(path.as_path(), format!("small {index}\n"))
                        .expect("a small file");
                }
            }
            AddCase::EarlierGone => {
                forget_the_earlier_add(fixture, FIRST_SLOT);
            }
            AddCase::ListCutInHalf => {
                let files: Vec<PathBuf> = list_files_of(fixture, FIRST_SLOT);
                assert_eq!(files.len(), 1, "the first add wrote one list");
                let bytes: Vec<u8> = std::fs::read(files[0].as_path()).expect("the list bytes");
                std::fs::write(files[0].as_path(), &bytes[..bytes.len() / 2]).expect("half a list");
            }
            AddCase::ListNamesOtherRules => {
                let files: Vec<PathBuf> = list_files_of(fixture, FIRST_SLOT);
                assert_eq!(files.len(), 1, "the first add wrote one list");
                let mut list: KeptList =
                    read_kept_list(files[0].as_path()).expect("the list reads");
                list.rules_version = LEAVE_OUT_RULES_VERSION + 1;
                write_kept_list_atomically(files[0].as_path(), &list)
                    .expect("the other-rules list");
            }
            AddCase::RegistrationRemoved => {
                let nested: PathBuf = fixture.root.join("lo-case-registered-nested");
                let worktrees: PathBuf = fixture.common().join("worktrees");
                if let Ok(listing) = std::fs::read_dir(worktrees.as_path()) {
                    for entry in listing.flatten() {
                        let Ok(recorded) = std::fs::read(entry.path().join("gitdir")) else {
                            continue;
                        };
                        let line: String = String::from_utf8_lossy(recorded.as_slice())
                            .trim()
                            .to_string();
                        if Path::new(line.as_str()).starts_with(nested.as_path()) {
                            std::fs::remove_dir_all(entry.path())
                                .expect("the registration goes while its folder stays");
                        }
                    }
                }
            }
            AddCase::FolderMovedOutOfGitAndTrash => {
                std::fs::rename(
                    fixture.root.join(".git/lo-case-out-git"),
                    fixture.root.join("lo-case-out-git"),
                )
                .expect("the folder leaves .git");
                let trash_item: PathBuf = fixture
                    .root
                    .join(TRASH_PARENT)
                    .join("a".repeat(40))
                    .join("d0");
                std::fs::rename(trash_item.as_path(), fixture.root.join("lo-case-out-trash"))
                    .expect("the folder leaves the trash");
            }
            AddCase::FolderMovedIntoGitAndTrash => {
                let trash_parent: PathBuf = fixture.root.join(TRASH_PARENT).join("b".repeat(40));
                std::fs::create_dir_all(trash_parent.as_path()).expect("the trash folder");
                std::fs::rename(
                    fixture.root.join("lo-case-in-git"),
                    fixture.root.join(".git/lo-case-in-git"),
                )
                .expect("the folder enters .git");
                std::fs::rename(
                    fixture.root.join("lo-case-in-trash"),
                    trash_parent.join("d0"),
                )
                .expect("the folder enters the trash");
            }
            _ => {}
        }
    }
    if let Some(step) = second_kill_step {
        let mut command: Command = fixture.add_command(SECOND_SLOT, Some(step));
        let child: Child = spawn_owned(&mut command).expect("the killed second add starts");
        fixture.serve_the_real_handler_until_end(&child);
        let killed: Output = output_of_the_started_child(child);
        assert_eq!(
            killed.status.signal(),
            Some(libc::SIGKILL),
            "case {label}: the stop switch killed the second add at {step}: {}",
            String::from_utf8_lossy(killed.stderr.as_slice())
        );
        assert!(
            list_files_of(fixture, SECOND_SLOT).is_empty(),
            "case {label}: the killed second add left no complete kept list"
        );
        let temp: Vec<PathBuf> = std::fs::read_dir(fixture.home().as_path())
            .expect("the record home")
            .flatten()
            .map(|entry| return entry.path())
            .filter(|path| {
                return path.file_name().is_some_and(|name| {
                    return name
                        .to_string_lossy()
                        .starts_with(".cli-git-leave-out-list-");
                });
            })
            .collect();
        assert_eq!(
            temp.len(),
            if matches!(case, AddCase::SecondKillDuringListWrite) {
                1
            } else {
                0
            },
            "case {label}: the temporary list count after the kill at {step}"
        );
        report_the_killed_adds_trash(fixture, SECOND_SLOT, label, step);
    }
    let second: Output = if first_kill_step.is_some() || second_kill_step.is_some() {
        fixture.run_add_with_the_real_handler(SECOND_SLOT)
    } else {
        fixture.run_add(SECOND_SLOT)
    };
    assert!(
        second.status.success(),
        "case {label}: the second add failed: {}",
        String::from_utf8_lossy(second.stderr.as_slice())
    );
    let second_stderr: String = String::from_utf8_lossy(second.stderr.as_slice()).into_owned();
    assert!(
        second_stderr.contains("made the worktree as a ZFS clone"),
        "case {label}: the second add made the worktree as a clone"
    );
    let second_record = fixture
        .binding(SECOND_SLOT)
        .expect("the second add's binding");
    let second_snapshot: String = second_record.origin_snapshot.clone();
    let mounted: SnapshotMount = mount_snapshot(second_snapshot.as_str());
    let tracked: HashSet<Vec<u8>> = tracked_dirs_of(fixture);
    let full_left_out: Vec<(Vec<u8>, bool)> =
        full_walk_as_the_add_saw(mounted.mount.as_path(), &tracked);
    let list: KeptList = list_of_slot(fixture, SECOND_SLOT);
    let listed: Vec<(Vec<u8>, bool)> = list
        .entries
        .iter()
        .map(|entry| return (entry.relative.clone(), entry.checkout))
        .collect();
    assert_eq!(
        listed, full_left_out,
        "case {label}: the second add's list and the full walk disagree"
    );
    let timing: String = fixture.timing_record_line(SECOND_SLOT);
    let record: serde_json::Value = serde_json::from_str(timing.as_str()).expect("a timing record");
    let way: String = record["notes"]["leaveOutWay"]
        .as_str()
        .unwrap_or("")
        .to_string();
    if let Some(expected) = case.expected_way() {
        assert_eq!(
            way.as_str(),
            expected,
            "case {label}: the second add took {way} where {expected} was expected: {timing}"
        );
    }
    println!(
        "LEAVE_OUT_POOL_ADD case={label} way={way} entries={} folders_walked={}",
        listed.len(),
        list.folders_walked,
    );
    drop(mounted);
}

/// On the small fixture a walk takes too little time to share,
/// so the second add walks
/// and its record says in plain words that a full search is quicker here.
#[test]
fn a_small_tree_takes_the_walk_and_says_a_full_search_is_quicker() {
    if !guest() {
        return;
    }
    let fixture: Fixture = Fixture::prepare();
    let base: String = fixture.git(&["rev-parse", "HEAD"]).trim().to_string();
    let granted: Output = fixture.zfs(&[
        "allow",
        "-l",
        "-u",
        "0",
        "diff",
        fixture.checkout().as_str(),
    ]);
    assert!(
        granted.status.success(),
        "the diff permission is granted for the small tree arm: {}",
        String::from_utf8_lossy(granted.stderr.as_slice())
    );
    remove_cases_in_source(&fixture);
    remove_big_tree(&fixture);
    fixture.clear_the_slot(FIRST_SLOT);
    fixture.clear_the_slot(SECOND_SLOT);
    reset_source(&fixture, base.as_str());
    let first: Output = fixture.run_add(FIRST_SLOT);
    assert!(
        first.status.success(),
        "small tree: the first add failed: {}",
        String::from_utf8_lossy(first.stderr.as_slice())
    );
    let second: Output = fixture.run_add(SECOND_SLOT);
    assert!(
        second.status.success(),
        "small tree: the second add failed: {}",
        String::from_utf8_lossy(second.stderr.as_slice())
    );
    let second_record = fixture
        .binding(SECOND_SLOT)
        .expect("the second add's binding");
    let mounted: SnapshotMount = mount_snapshot(second_record.origin_snapshot.as_str());
    let tracked: HashSet<Vec<u8>> = tracked_dirs_of(&fixture);
    let full_left_out: Vec<(Vec<u8>, bool)> =
        full_walk_as_the_add_saw(mounted.mount.as_path(), &tracked);
    let list: KeptList = list_of_slot(&fixture, SECOND_SLOT);
    let listed: Vec<(Vec<u8>, bool)> = list
        .entries
        .iter()
        .map(|entry| return (entry.relative.clone(), entry.checkout))
        .collect();
    assert_eq!(
        listed, full_left_out,
        "small tree: the second add's list and the full walk disagree"
    );
    let timing: String = fixture.timing_record_line(SECOND_SLOT);
    let record: serde_json::Value = serde_json::from_str(timing.as_str()).expect("a timing record");
    assert_eq!(
        record["notes"]["leaveOutWay"].as_str(),
        Some("walk"),
        "small tree: the second add must walk: {timing}"
    );
    let reason: String = record["notes"]["leaveOutListWalkReason"]
        .as_str()
        .unwrap_or("")
        .to_string();
    assert!(
        reason.contains("a full search is quicker here"),
        "small tree: the walk reason says a full search is quicker in plain words: {reason}"
    );
    assert!(
        !reason.contains("passed 0 ms"),
        "small tree: the walk reason does not talk of a 0 ms share: {reason}"
    );
    println!(
        "LEAVE_OUT_POOL_SMALL way=walk reason={reason:?} entries={}",
        listed.len()
    );
    drop(mounted);
    fixture.clear_the_slot(FIRST_SLOT);
    fixture.clear_the_slot(SECOND_SLOT);
    reset_source(&fixture, base.as_str());
}

/// Stopping an add at its leave-outs and running the same add again keeps the complete list
/// written before the first move;
/// a third add follows it and matches the whole walk.
#[test]
fn a_resumed_add_keeps_the_list_written_before_its_moves() {
    if !guest() {
        return;
    }
    let fixture: Fixture = Fixture::prepare();
    let base: String = fixture.git(&["rev-parse", "HEAD"]).trim().to_string();
    let granted: Output = fixture.zfs(&[
        "allow",
        "-l",
        "-u",
        "0",
        "diff",
        fixture.checkout().as_str(),
    ]);
    assert!(
        granted.status.success(),
        "the diff permission is granted for the resumed-add arm: {}",
        String::from_utf8_lossy(granted.stderr.as_slice())
    );
    let exclude: PathBuf = fixture.common().join("info").join("exclude");
    let previous_exclude: String = std::fs::read_to_string(exclude.as_path()).unwrap_or_default();
    let mut excluded: String = previous_exclude.clone();
    for line in ["lo-case-*/", "lo-big/"] {
        if !excluded.lines().any(|held| return held == line) {
            excluded.push_str(line);
            excluded.push('\n');
        }
    }
    std::fs::create_dir_all(exclude.parent().expect("the info folder")).expect("the info folder");
    std::fs::write(exclude.as_path(), excluded.as_bytes()).expect("the exclude grows");
    remove_cases_in_source(&fixture);
    remove_big_tree(&fixture);
    make_big_tree(&fixture);
    fixture.prepare_the_real_handler();
    fixture.clear_the_slot(FIRST_SLOT);
    fixture.clear_the_slot(SECOND_SLOT);
    reset_source(&fixture, base.as_str());

    let mut command: Command = fixture.add_command(FIRST_SLOT, Some("leave-outs"));
    let child: Child = spawn_owned(&mut command).expect("the killed first add starts");
    fixture.serve_the_real_handler_until_end(&child);
    let killed: Output = output_of_the_started_child(child);
    assert_eq!(
        killed.status.signal(),
        Some(libc::SIGKILL),
        "the stop switch killed the first add at leave-outs: {}",
        String::from_utf8_lossy(killed.stderr.as_slice())
    );
    let complete_list: KeptList = list_of_slot(&fixture, FIRST_SLOT);
    assert!(
        !complete_list.entries.is_empty(),
        "the first add wrote its complete kept list before its moves"
    );
    let resumed: Output = fixture.run_add_with_the_real_handler(FIRST_SLOT);
    assert!(
        resumed.status.success(),
        "the resumed add finished: {}",
        String::from_utf8_lossy(resumed.stderr.as_slice())
    );
    assert!(
        String::from_utf8_lossy(resumed.stderr.as_slice())
            .contains("made the worktree as a ZFS clone"),
        "the resumed add finished on the clone route"
    );
    let third: Output = fixture.run_add_with_the_real_handler(SECOND_SLOT);
    assert!(
        third.status.success(),
        "the third add finished: {}",
        String::from_utf8_lossy(third.stderr.as_slice())
    );
    assert!(
        String::from_utf8_lossy(third.stderr.as_slice())
            .contains("made the worktree as a ZFS clone"),
        "the third add made its worktree as a clone"
    );
    let third_record = fixture
        .binding(SECOND_SLOT)
        .expect("the third add's binding");
    let mounted: SnapshotMount = mount_snapshot(third_record.origin_snapshot.as_str());
    let tracked: HashSet<Vec<u8>> = tracked_dirs_of(&fixture);
    let full_left_out: Vec<(Vec<u8>, bool)> =
        full_walk_as_the_add_saw(mounted.mount.as_path(), &tracked);
    let list: KeptList = list_of_slot(&fixture, SECOND_SLOT);
    let listed: Vec<(Vec<u8>, bool)> = list
        .entries
        .iter()
        .map(|entry| return (entry.relative.clone(), entry.checkout))
        .collect();
    assert_eq!(
        listed, full_left_out,
        "the third add's list and the full walk disagree after the resumed add"
    );
    let timing: String = fixture.timing_record_line(SECOND_SLOT);
    let record: serde_json::Value = serde_json::from_str(timing.as_str()).expect("a timing record");
    assert_eq!(
        record["notes"]["leaveOutWay"].as_str(),
        Some("list"),
        "the third add followed the kept list: {timing}"
    );
    println!(
        "LEAVE_OUT_POOL_RESUMED complete_entries={} third_entries={}",
        complete_list.entries.len(),
        listed.len()
    );
    drop(mounted);
    fixture.clear_the_slot(FIRST_SLOT);
    fixture.clear_the_slot(SECOND_SLOT);
    remove_cases_in_source(&fixture);
    remove_big_tree(&fixture);
    std::fs::write(exclude.as_path(), previous_exclude.as_bytes())
        .expect("the exclude is restored");
    reset_source(&fixture, base.as_str());
}

/// A shorthand for one add twice across every named change.
#[test]
fn a_real_add_twice_leaves_out_what_the_full_walk_does_for_each_change() {
    if !guest() {
        return;
    }
    let fixture: Fixture = Fixture::prepare();
    let base: String = fixture.git(&["rev-parse", "HEAD"]).trim().to_string();
    let granted: Output = fixture.zfs(&[
        "allow",
        "-l",
        "-u",
        "0",
        "diff",
        fixture.checkout().as_str(),
    ]);
    assert!(
        granted.status.success(),
        "the diff permission is granted for the list arms: {}",
        String::from_utf8_lossy(granted.stderr.as_slice())
    );
    let exclude: PathBuf = fixture.common().join("info").join("exclude");
    let previous_exclude: String = std::fs::read_to_string(exclude.as_path()).unwrap_or_default();
    let mut excluded: String = previous_exclude.clone();
    for line in ["lo-case-*/", "lo-big/"] {
        if !excluded.lines().any(|held| return held == line) {
            excluded.push_str(line);
            excluded.push('\n');
        }
    }
    std::fs::create_dir_all(exclude.parent().expect("the info folder")).expect("the info folder");
    std::fs::write(exclude.as_path(), excluded.as_bytes()).expect("the exclude grows");
    remove_big_tree(&fixture);
    make_big_tree(&fixture);
    fixture.prepare_the_real_handler();
    let mut failures: Vec<String> = Vec::new();
    for case in [
        AddCase::NothingChanged,
        AddCase::BuildMade,
        AddCase::BuildRenamed,
        AddCase::BuildRemoved,
        AddCase::BuildFilled,
        AddCase::FolderBecameTracked,
        AddCase::FolderNoLongerTracked,
        AddCase::FolderReplacedByLink,
        AddCase::HardLinkAndNewline,
        AddCase::ManySmallChanges,
        AddCase::EarlierGone,
        AddCase::ListCutInHalf,
        AddCase::ListNamesOtherRules,
        AddCase::FirstKillBeforeListWrite,
        AddCase::FirstKillDuringListWrite,
        AddCase::SecondKillBeforeListWrite,
        AddCase::SecondKillDuringListWrite,
        AddCase::RegistrationRemoved,
        AddCase::FolderMovedOutOfGitAndTrash,
        AddCase::FolderMovedIntoGitAndTrash,
    ] {
        if let Err(message) = run_add_pair_case(&fixture, base.as_str(), case) {
            failures.push(message);
        }
    }
    if !failures.is_empty() {
        remove_cases_in_source(&fixture);
        remove_big_tree(&fixture);
        std::fs::write(exclude.as_path(), previous_exclude.as_bytes())
            .expect("the exclude is restored");
        panic!(
            "{} leave-out pair case(s) failed:\n{}",
            failures.len(),
            failures.join("\n")
        );
    }
    remove_cases_in_source(&fixture);
    for pair in 0..5 {
        fixture.clear_the_slot(FIRST_SLOT);
        fixture.clear_the_slot(SECOND_SLOT);
        let full: Output = fixture.run_add(FIRST_SLOT);
        assert!(
            full.status.success(),
            "pair {pair}: the full-search add failed: {}",
            String::from_utf8_lossy(full.stderr.as_slice())
        );
        let full_record: serde_json::Value =
            serde_json::from_str(fixture.timing_record_line(FIRST_SLOT).as_str())
                .expect("the full add's timing record");
        assert_eq!(
            full_record["notes"]["leaveOutWay"].as_str(),
            Some("walk"),
            "pair {pair}: the full search walked"
        );
        // An add's list names the folder of every worktree that stands,
        // its own among them,
        // so the second list holds what the first one does and the second worktree.
        let mut expected: Vec<Vec<u8>> = relatives_of(&list_of_slot(&fixture, FIRST_SLOT));
        let full_left_out: usize = expected.len();
        for slot in [FIRST_SLOT, SECOND_SLOT] {
            expected.push(format!(".claude/worktrees/{slot}").into_bytes());
        }
        expected.sort();
        expected.dedup();
        print_measurement(pair, "full", &full_record, full_left_out);
        let listed: Output = fixture.run_add(SECOND_SLOT);
        assert!(
            listed.status.success(),
            "pair {pair}: the list-way add failed: {}",
            String::from_utf8_lossy(listed.stderr.as_slice())
        );
        let list_record: serde_json::Value =
            serde_json::from_str(fixture.timing_record_line(SECOND_SLOT).as_str())
                .expect("the list add's timing record");
        assert_eq!(
            list_record["notes"]["leaveOutWay"].as_str(),
            Some("list"),
            "pair {pair}: the second add followed the list: {}",
            fixture.timing_record_line(SECOND_SLOT)
        );
        let list_left_out: KeptList = list_of_slot(&fixture, SECOND_SLOT);
        let mut found: Vec<Vec<u8>> = relatives_of(&list_left_out);
        found.sort();
        assert!(
            found == expected,
            "pair {pair}: the list-way add left out the same folders and both worktrees: only found {:?}, only expected {:?}",
            only_in_the_first(found.as_slice(), expected.as_slice()),
            only_in_the_first(expected.as_slice(), found.as_slice())
        );
        let full_entries: u64 = note_u64(&full_record, "leaveOutEntriesListed");
        let list_entries: u64 = note_u64(&list_record, "leaveOutEntriesListed");
        let factor: u64 = (full_entries / (full_left_out as u64).max(1)).max(1);
        assert!(
            list_entries.saturating_mul(factor) <= full_entries,
            "pair {pair}: the list way listed {list_entries} entries where the full search listed {full_entries} over {full_left_out} left-out folders, so it must list at most {} by the factor {factor}",
            full_entries / factor
        );
        print_measurement(pair, "list", &list_record, list_left_out.entries.len());
        fixture.clear_the_slot(FIRST_SLOT);
        fixture.clear_the_slot(SECOND_SLOT);
    }
    remove_big_tree(&fixture);
    std::fs::write(exclude.as_path(), previous_exclude.as_bytes())
        .expect("the exclude is restored");
}

/// A writer keeps the pool busy while the second add follows the kept list.
#[test]
fn a_busy_pool_still_lets_the_kept_list_serve_the_add() {
    if !guest() {
        return;
    }
    let fixture: Fixture = Fixture::prepare();
    let granted: Output = fixture.zfs(&[
        "allow",
        "-l",
        "-u",
        "0",
        "diff",
        fixture.checkout().as_str(),
    ]);
    assert!(
        granted.status.success(),
        "the diff permission is granted for the list arm: {}",
        String::from_utf8_lossy(granted.stderr.as_slice())
    );
    let exclude: PathBuf = fixture.common().join("info").join("exclude");
    let previous_exclude: String = std::fs::read_to_string(exclude.as_path()).unwrap_or_default();
    let mut excluded: String = previous_exclude.clone();
    for line in ["lo-big/"] {
        if !excluded.lines().any(|held| return held == line) {
            excluded.push_str(line);
            excluded.push('\n');
        }
    }
    std::fs::create_dir_all(exclude.parent().expect("the info folder")).expect("the info folder");
    std::fs::write(exclude.as_path(), excluded.as_bytes()).expect("the exclude grows");
    remove_big_tree(&fixture);
    make_big_tree(&fixture);
    fixture.prepare_the_real_handler();
    fixture.clear_the_slot(FIRST_SLOT);
    fixture.clear_the_slot(SECOND_SLOT);
    let full: Output = fixture.run_add(FIRST_SLOT);
    assert!(
        full.status.success(),
        "the full-search add failed: {}",
        String::from_utf8_lossy(full.stderr.as_slice())
    );
    let stop = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
    let stop_writer = std::sync::Arc::clone(&stop);
    let busy_path: PathBuf = fixture.root.join(".git").join("cli-busy-writer.tmp");
    let busy_for_writer: PathBuf = busy_path.clone();
    let writer = std::thread::spawn(move || {
        use std::io::Write as _;
        let block: Vec<u8> = vec![7u8; 1 << 20];
        while !stop_writer.load(std::sync::atomic::Ordering::Relaxed) {
            if let Ok(mut file) = std::fs::OpenOptions::new()
                .create(true)
                .write(true)
                .truncate(true)
                .open(busy_for_writer.as_path())
            {
                let _ = file.write_all(block.as_slice());
                let _ = file.sync_all();
            }
        }
    });
    let listed: Output = fixture.run_add(SECOND_SLOT);
    stop.store(true, std::sync::atomic::Ordering::Relaxed);
    let _joined = writer.join();
    assert!(
        listed.status.success(),
        "the list-way add failed while the pool was busy: {}",
        String::from_utf8_lossy(listed.stderr.as_slice())
    );
    let list_record: serde_json::Value =
        serde_json::from_str(fixture.timing_record_line(SECOND_SLOT).as_str())
            .expect("the list add's timing record");
    assert_eq!(
        list_record["notes"]["leaveOutWay"].as_str(),
        Some("list"),
        "the busy pool still lets the kept list serve the add: {}",
        fixture.timing_record_line(SECOND_SLOT)
    );
    let _ = std::fs::remove_file(busy_path.as_path());
    fixture.clear_the_slot(FIRST_SLOT);
    fixture.clear_the_slot(SECOND_SLOT);
    remove_big_tree(&fixture);
    std::fs::write(exclude.as_path(), previous_exclude.as_bytes())
        .expect("the exclude is restored");
}

/// The same object-fact measurement as the ignored unit arm,
/// on a real pool with a writer keeping it busy.
#[test]
fn a_real_pool_measure_asks_fact_times_under_a_writer() {
    if !guest() {
        return;
    }
    let fixture: Fixture = Fixture::bare();
    let dataset: String = format!("{}/leave-out-measure", fixture.pool);
    let _gone: Output = fixture.zfs(&["destroy", "-r", "-f", dataset.as_str()]);
    let _gone_mount: std::io::Result<()> = std::fs::remove_dir_all(MOUNT);
    std::fs::create_dir_all(MOUNT).expect("the mount folder");
    let _created: String = zfs_line(
        &fixture,
        &[
            "create",
            "-o",
            "atime=off",
            "-o",
            format!("mountpoint={MOUNT}").as_str(),
            dataset.as_str(),
        ],
    );
    let mount: PathBuf = PathBuf::from(MOUNT);
    std::fs::create_dir_all(mount.join("lo-big")).expect("the big tree root");
    for group in 0..1_000 {
        let group_path: PathBuf = mount.join("lo-big").join(format!("g{group}"));
        std::fs::create_dir_all(group_path.as_path()).expect("a group folder");
        for leaf in 0..65 {
            let leaf_path: PathBuf = group_path.join(format!("d{leaf}"));
            std::fs::create_dir_all(leaf_path.as_path()).expect("a leaf folder");
            std::fs::write(leaf_path.join("file.txt"), format!("file {group} {leaf}\n"))
                .expect("a leaf file");
        }
    }
    let before: String = format!("{dataset}@measure-before");
    let after: String = format!("{dataset}@measure-after");
    let _snapshot_before: String = zfs_line(&fixture, &["snapshot", before.as_str()]);
    for changed in 0..200 {
        let leaf: PathBuf = mount
            .join("lo-big")
            .join(format!("g{}", changed % 50))
            .join(format!("d{}", changed % 65));
        std::fs::write(leaf.join("changed.txt"), format!("changed {changed}\n"))
            .expect("a changed file");
    }
    let _snapshot_after: String = zfs_line(&fixture, &["snapshot", after.as_str()]);
    let stop = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
    let stop_writer = std::sync::Arc::clone(&stop);
    let busy_path: PathBuf = mount.join("busy-writer.tmp");
    let busy_for_writer: PathBuf = busy_path.clone();
    let writer = std::thread::spawn(move || {
        use std::io::Write as _;
        let block: Vec<u8> = vec![7u8; 1 << 20];
        while !stop_writer.load(std::sync::atomic::Ordering::Relaxed) {
            if let Ok(mut file) = std::fs::OpenOptions::new()
                .create(true)
                .write(true)
                .truncate(true)
                .open(busy_for_writer.as_path())
            {
                let _ = file.write_all(block.as_slice());
                let _ = file.sync_all();
            }
        }
    });
    let mut live: LiveTwoSnapshots = LiveTwoSnapshots::open(before.as_str(), after.as_str())
        .unwrap_or_else(|reason| panic!("the snapshot pair cannot be opened: {reason}"));
    let diff_began = std::time::Instant::now();
    let (records, work) = live
        .difference_records()
        .unwrap_or_else(|reason| panic!("the pool difference fails: {reason}"));
    let diff_ms: u128 = diff_began.elapsed().as_millis();
    let mut objects: Vec<u64> = Vec::new();
    for record in &records {
        if record.kind == git_policy_cli::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_leave_out_pool_types::RangeKind::InUse
            && !(record.first == 0 && record.last == u64::MAX)
        {
            objects.extend(record.first..=record.last);
        }
    }
    println!(
        "POOL_MEASURE guest=1 writer=1 diff_ms={diff_ms} diff_requests={} records={} in_use_objects={} whole_object_fact_requests={}",
        work.pool_requests,
        records.len(),
        objects.len(),
        objects.len() * 2,
    );
    let mut asks: Vec<(bool, u64)> = Vec::with_capacity(objects.len() * 2);
    for &object in &objects {
        asks.push((true, object));
        asks.push((false, object));
    }
    for round in 1..=3usize {
        let mut order: Vec<usize> = vec![1, 2, 4, 8, 16];
        if round == 2 {
            order.reverse();
        }
        for workers in order {
            let began = std::time::Instant::now();
            let answers = live.facts_many_with_workers(asks.as_slice(), workers);
            let elapsed = began.elapsed();
            let failed: usize = answers
                .iter()
                .filter(|answer| return matches!(answer, Err(_)))
                .count();
            println!(
                "POOL_MEASURE round={round} workers={workers} asks={} failed={failed} ms={} ms_per_request={:.3}",
                asks.len(),
                elapsed.as_millis(),
                elapsed.as_secs_f64() * 1_000.0 / asks.len().max(1) as f64,
            );
        }
    }
    stop.store(true, std::sync::atomic::Ordering::Relaxed);
    let _joined = writer.join();
    let _ = std::fs::remove_file(busy_path.as_path());
    let _destroyed: Output = fixture.zfs(&["destroy", "-r", "-f", dataset.as_str()]);
}

/// The folders of `first` that `second` lacks,
/// as text for a failure's message.
fn only_in_the_first(
    first: &[Vec<u8>],
    second: &[Vec<u8>],
) -> Vec<String> {
    let mut only: Vec<String> = Vec::new();
    for folder in first {
        if !second.contains(folder) {
            only.push(String::from_utf8_lossy(folder.as_slice()).into_owned());
        }
    }
    return only;
}

/// The folders one kept list names,
/// each below the checkout's root.
fn relatives_of(list: &KeptList) -> Vec<Vec<u8>> {
    let mut relatives: Vec<Vec<u8>> = Vec::with_capacity(list.entries.len());
    for entry in &list.entries {
        relatives.push(entry.relative.clone());
    }
    return relatives;
}

/// Remove the measurement's large tree from the source.
fn remove_big_tree(fixture: &Fixture) {
    let _removed: std::io::Result<()> = std::fs::remove_dir_all(fixture.root.join("lo-big"));
}

/// Make a checkout of the main checkout's size:
/// about 65,000 folders and 70,000 files,
/// with about 500 left-out folders among them.
fn make_big_tree(fixture: &Fixture) {
    let big: PathBuf = fixture.root.join("lo-big");
    std::fs::create_dir_all(big.as_path()).expect("the big tree root");
    for group in 0..1_000 {
        let group_path: PathBuf = big.join(format!("g{group}"));
        std::fs::create_dir_all(group_path.as_path()).expect("a group folder");
        for leaf in 0..65 {
            let leaf_path: PathBuf = group_path.join(format!("d{leaf}"));
            std::fs::create_dir_all(leaf_path.as_path()).expect("a leaf folder");
            std::fs::write(leaf_path.join("file.txt"), format!("file {group} {leaf}\n"))
                .expect("a leaf file");
        }
        if group < 500 {
            let ignored: PathBuf = group_path.join(".gradle");
            std::fs::create_dir_all(ignored.as_path()).expect("a left-out folder");
            std::fs::write(ignored.join("marker.txt"), b"gradle\n").expect("a left-out file");
        }
        for extra in 0..5 {
            let leaf_path: PathBuf = group_path.join(format!("d{extra}"));
            std::fs::write(
                leaf_path.join(format!("extra-{extra}.txt")),
                format!("extra {group} {extra}\n"),
            )
            .expect("an extra file");
        }
    }
}

/// One count a timing record's notes hold as decimal text.
fn note_u64(
    record: &serde_json::Value,
    key: &str,
) -> u64 {
    let text: &str = record["notes"][key].as_str().unwrap_or("0");
    return text.parse().unwrap_or(0);
}

/// Print one measurement line from one add's timing record.
fn print_measurement(
    pair: usize,
    name: &str,
    record: &serde_json::Value,
    left_out: usize,
) {
    let notes = &record["notes"];
    let text = |key: &str| -> String {
        return notes[key].as_str().unwrap_or("").to_string();
    };
    println!(
        "LEAVE_OUT_POOL_MEASURE pair={pair} way={name} folders_listed={} entries_listed={} entry_lookups={} pool_requests={} objects_asked={} asking_ms={} walk_ms={} left_out={left_out}",
        text("leaveOutFoldersListed"),
        text("leaveOutEntriesListed"),
        text("leaveOutEntryLookups"),
        text("leaveOutPoolRequests"),
        text("leaveOutPoolObjectsAsked"),
        text("leaveOutAskingMs"),
        text("leaveOutWalkMs"),
    );
}

//endregion A real add twice, comparing the second add's list with a full walk
