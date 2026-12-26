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
    Fixture,
    guest,
};
use git_policy_cli::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_prune::Prune;
use git_policy_cli::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_changed_since_the_kept_list::{
    ChangedPath,
    DifferenceWork,
};
use git_policy_cli::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_leave_out_kept_list::{
    LEAVE_OUT_RULES_VERSION,
    KeptLeftOut,
    KeptList,
    ObjectIdentity,
    SnapshotIdentity,
    mode_is_folder,
};
use git_policy_cli::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_leave_out_pool_changes::{
    LiveTwoSnapshots,
    ObjectsOfTwoSnapshots,
    PoolDifference,
    changes_from_pool_records,
};
use git_policy_cli::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_leave_outs_from_kept_list_and_changes::{
    LeaveOutAnswer,
    LeftOutFolder,
    ListedChild,
    TreeOfTheSnapshot,
    leave_outs_from_kept_list_and_changes,
};
use std::collections::{
    HashMap,
    HashSet,
};
use std::ffi::OsStr;
use std::os::unix::ffi::OsStrExt as _;
use std::os::unix::fs::MetadataExt as _;
use std::path::{
    Path,
    PathBuf,
};
use std::process::Output;

/// The dataset leaf this control adds below the guest pool.
const DATASET_LEAF: &str = "leave-outs-fixture";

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
