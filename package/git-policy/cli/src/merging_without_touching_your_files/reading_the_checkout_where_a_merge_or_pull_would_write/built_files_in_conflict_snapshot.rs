//! What:
//!  A snapshot of the files under a build folder,
//!  excluding dependency folders,
//!  and the list of paths a task added,
//!  changed or deleted.
//! Why:
//!  The build folder is a copy of the repository,
//!  and the owner's answer makes a task that writes a file outside its built pattern a real conflict;
//!  comparing two snapshots names every such file and keeps the main checkout out of it.
//!  The snapshot records each file's length,
//!  mode and timestamps rather than hashing every byte:
//!  hashing the whole tree took 36.9 seconds before and 37.3 seconds after one task,
//!  while a task starts only after the wall clock passes the newest recorded stamp by the margin
//!  the ZFS and Btrfs timestamp control measured,
//!  so every write the task makes gets a newer stamp than the snapshot holds.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const before = snapshotOf(folder); await waitForNewerStamp(before); await run(task, folder); const after = snapshotOf(folder);
//! const changed = changesBetween(before, after); // [{ path, kind }]
//! ```

/// The map of a folder's files,
/// sorted so a report of changes reads in one order.
use std::collections::BTreeMap;
/// The metadata of one directory entry.
use std::fs::Metadata;
/// The ctime and mtime of an entry,
/// on Unix.
use std::os::unix::fs::MetadataExt;
/// A borrowed filesystem path and its owned sibling.
use std::path::{
    Path,
    PathBuf,
};
/// A span of time and the wall clock.
use std::time::{
    Duration,
    SystemTime,
    UNIX_EPOCH,
};

/// One file's state in a snapshot.
#[derive(Clone, Debug, Eq, PartialEq)]
enum FileState {
    /// A plain file with its length,
    /// mode and timestamps.
    File {
        length: u64,
        mode: u32,
        mtime_nanos: i128,
        ctime_nanos: i128,
    },
    /// A symbolic link and the path it names.
    Link(PathBuf),
}

/// One snapshot of the files under the build folder,
/// keyed by their `/`-separated path below it,
/// without any `node_modules` folder.
#[derive(Clone, Debug)]
pub(crate) struct Snapshot {
    files: BTreeMap<String, FileState>,
    newest_stamp_nanos: Option<i128>,
}

/// The kind of one change a task made.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum ChangeKind {
    /// A file that was not there before.
    Added,
    /// A file whose bytes or identity changed.
    Modified,
    /// A file that was there before and is gone.
    Deleted,
}

/// One path a task added,
/// changed or deleted.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct ChangedPath {
    /// Repository-relative,
    /// `/`-separated path.
    pub(crate) path: String,
    /// Which kind of change it is.
    pub(crate) kind: ChangeKind,
}

/// How far past the newest stamp in the build folder the wall clock must pass before the task starts.
/// Measured on 2026-12-17 in a probe on this host:
/// waiting only until the wall clock passed the newest stamp left 4 of 100 same-size rewrites on ZFS
/// with the old modification and change times,
/// while a margin of 1 ms left 0 of 60 on ZFS and 0 of 60 on Btrfs;
/// the chosen 10 ms margin gives ten times that measured edge and still waits a negligible span.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const TASK_STAMP_MARGIN_MS = 10;
/// ```
pub(crate) const TASK_STAMP_MARGIN: Duration = Duration::from_millis(10);

/// The nanosecond wall time of one entry's modification or change time.
fn stamp_nanos(metadata: &Metadata) -> (i128, i128) {
    let mtime: i128 =
        i128::from(metadata.mtime()) * 1_000_000_000 + i128::from(metadata.mtime_nsec());
    let ctime: i128 =
        i128::from(metadata.ctime()) * 1_000_000_000 + i128::from(metadata.ctime_nsec());
    return (mtime, ctime);
}

/// The wall clock now,
/// in nanoseconds since the Unix epoch.
fn now_nanos() -> i128 {
    let now: SystemTime = SystemTime::now();
    return match now.duration_since(UNIX_EPOCH) {
        Ok(since) => i128::try_from(since.as_nanos()).unwrap_or(i128::MAX),
        Err(before) => -i128::try_from(before.duration().as_nanos()).unwrap_or(i128::MIN),
    };
}

/// The state of one plain file or link,
/// or nothing for a directory.
fn state_of_entry(
    path: &Path,
    metadata: &Metadata,
) -> Result<Option<FileState>, String> {
    if metadata.is_dir() {
        return Ok(None);
    }
    if metadata.file_type().is_symlink() {
        return match std::fs::read_link(path) {
            Ok(target) => Ok(Some(FileState::Link(target))),
            Err(error) => Err(format!("cannot read the link {}: {error}", path.display())),
        };
    }
    let (mtime_nanos, ctime_nanos) = stamp_nanos(metadata);
    return Ok(Some(FileState::File {
        length: metadata.len(),
        mode: metadata.mode() & 0o7777,
        mtime_nanos,
        ctime_nanos,
    }));
}

/// Collect one folder's files into `files`,
/// skipping every `node_modules` folder.
fn walk_snapshot(
    folder: &Path,
    prefix: &str,
    files: &mut BTreeMap<String, FileState>,
    newest_stamp_nanos: &mut Option<i128>,
) -> Result<(), String> {
    let entries = match std::fs::read_dir(folder) {
        Ok(found) => found,
        Err(error) => return Err(format!("cannot list {}: {error}", folder.display())),
    };
    for entry_result in entries {
        let entry = match entry_result {
            Ok(found) => found,
            Err(error) => {
                return Err(format!(
                    "cannot read an entry of {}: {error}",
                    folder.display()
                ));
            }
        };
        let name: String = match entry.file_name().into_string() {
            Ok(text) => text,
            Err(_) => {
                return Err(format!(
                    "a name under {} is not UTF-8 text",
                    folder.display()
                ));
            }
        };
        if name == "node_modules" {
            continue;
        }
        let path: PathBuf = entry.path();
        let metadata = match std::fs::symlink_metadata(path.as_path()) {
            Ok(found) => found,
            Err(error) => return Err(format!("cannot stat {}: {error}", path.display())),
        };
        let (mtime_nanos, ctime_nanos) = stamp_nanos(&metadata);
        for stamp in [mtime_nanos, ctime_nanos] {
            let update: bool = match *newest_stamp_nanos {
                Some(newest) => stamp > newest,
                None => true,
            };
            if update {
                *newest_stamp_nanos = Some(stamp);
            }
        }
        let relative: String = if prefix.is_empty() {
            name
        } else {
            format!("{prefix}/{name}")
        };
        if metadata.is_dir() && !metadata.file_type().is_symlink() {
            walk_snapshot(path.as_path(), relative.as_str(), files, newest_stamp_nanos)?;
            continue;
        }
        if let Some(state) = state_of_entry(path.as_path(), &metadata)? {
            files.insert(relative, state);
        }
    }
    return Ok(());
}

/// What:
///  Take the snapshot of every file and link under `root`,
///  excluding dependency folders.
/// Why:
///  Comparing the snapshots before and after a task tells every other file it wrote or deleted.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function snapshotOf(root: string): Snapshot { const files = new Map(); walk(root, '', files); return { files }; }
/// ```
pub(crate) fn snapshot_of(root: &Path) -> Result<Snapshot, String> {
    let mut files: BTreeMap<String, FileState> = BTreeMap::new();
    let mut newest_stamp_nanos: Option<i128> = None;
    walk_snapshot(root, "", &mut files, &mut newest_stamp_nanos)?;
    return Ok(Snapshot {
        files,
        newest_stamp_nanos,
    });
}

/// How long a task must wait before starting so its writes get timestamps newer than every stamp in the snapshot.
/// The answer is zero when the wall clock has already passed the newest stamp by the measured margin.
pub(crate) fn time_until_writes_are_newer(snapshot: &Snapshot) -> Duration {
    let Some(newest) = snapshot.newest_stamp_nanos else {
        return Duration::ZERO;
    };
    let margin: i128 = i128::try_from(TASK_STAMP_MARGIN.as_nanos()).unwrap_or(0);
    let target: i128 = newest.saturating_add(margin);
    let now: i128 = now_nanos();
    if now >= target {
        return Duration::ZERO;
    }
    let remaining: u128 = u128::try_from(target - now).unwrap_or(0);
    return Duration::from_nanos(u64::try_from(remaining).unwrap_or(u64::MAX));
}

/// The order two changed paths sort in.
fn by_path(
    left: &ChangedPath,
    right: &ChangedPath,
) -> std::cmp::Ordering {
    return left.path.cmp(&right.path);
}

/// Every path whose state differs between two snapshots.
pub(crate) fn changes_between(
    before: &Snapshot,
    after: &Snapshot,
) -> Vec<ChangedPath> {
    let mut changes: Vec<ChangedPath> = Vec::<ChangedPath>::new();
    for (path, before_state) in &before.files {
        match after.files.get(path) {
            None => changes.push(ChangedPath {
                path: path.clone(),
                kind: ChangeKind::Deleted,
            }),
            Some(after_state) if after_state != before_state => changes.push(ChangedPath {
                path: path.clone(),
                kind: ChangeKind::Modified,
            }),
            Some(_) => {}
        }
    }
    for path in after.files.keys() {
        if !before.files.contains_key(path) {
            changes.push(ChangedPath {
                path: path.clone(),
                kind: ChangeKind::Added,
            });
        }
    }
    changes.sort_by(by_path);
    return changes;
}
