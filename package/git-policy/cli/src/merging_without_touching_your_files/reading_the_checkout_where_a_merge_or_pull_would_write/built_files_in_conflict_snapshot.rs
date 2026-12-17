//! What:
//!  A snapshot of the files under a build folder,
//!  excluding dependency folders,
//!  and the list of paths a task added,
//!  changed or deleted.
//! Why:
//!  The build folder is a copy of the repository,
//!  and the owner's answer makes a task that writes a file outside its built pattern a real conflict;
//!  comparing two snapshots names every such file and keeps the main checkout out of it.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const before = snapshotOf(folder); await run(task, folder); const after = snapshotOf(folder);
//! const changed = changesBetween(before, after); // [{ path, kind }]
//! ```

/// The SHA-256 digest of a file's bytes,
/// the digest type this crate already links.
use sha2::{
    Digest,
    Sha256,
};
/// The map of a folder's files,
/// sorted so a report of changes reads in one order.
use std::collections::BTreeMap;
/// The metadata of one directory entry.
use std::fs::Metadata;
/// Reading a file in chunks for its digest,
/// and the stream's error type.
use std::io::Read;
/// A borrowed filesystem path and its owned sibling.
use std::path::{
    Path,
    PathBuf,
};

/// One file's state in a snapshot.
#[derive(Clone, Debug, Eq, PartialEq)]
enum FileState {
    /// A plain file with its length and a digest of every byte it holds.
    File { length: u64, digest: [u8; 32] },
    /// A symbolic link and the path it names.
    Link(PathBuf),
}

/// One snapshot of the files under the build folder,
/// keyed by their `/`-separated path below it,
/// without any `node_modules` folder.
#[derive(Clone, Debug)]
pub(crate) struct Snapshot {
    files: BTreeMap<String, FileState>,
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

/// The bytes one read of a file's digest asks the kernel for.
/// The same eight kibibytes the captured-child snapshot uses for one read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const DIGEST_BUFFER_BYTES = 8192;
/// ```
const DIGEST_BUFFER_BYTES: usize = 8192;

/// The SHA-256 digest of one plain file's bytes.
fn digest_of(path: &Path) -> Result<[u8; 32], String> {
    let mut file = match std::fs::File::open(path) {
        Ok(found) => found,
        Err(error) => return Err(format!("cannot open {}: {error}", path.display())),
    };
    let mut hasher = Sha256::new();
    let mut buffer: [u8; DIGEST_BUFFER_BYTES] = [0; DIGEST_BUFFER_BYTES];
    loop {
        let read = match file.read(buffer.as_mut_slice()) {
            Ok(0) => break,
            Ok(count) => count,
            Err(error) => return Err(format!("cannot read {}: {error}", path.display())),
        };
        hasher.update(buffer.get(..read).unwrap_or(&buffer));
    }
    return Ok(hasher.finalize().into());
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
    return Ok(Some(FileState::File {
        length: metadata.len(),
        digest: digest_of(path)?,
    }));
}

/// Collect one folder's files into `files`,
/// skipping every `node_modules` folder.
fn walk_snapshot(
    folder: &Path,
    prefix: &str,
    files: &mut BTreeMap<String, FileState>,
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
        let relative: String = if prefix.is_empty() {
            name
        } else {
            format!("{prefix}/{name}")
        };
        if metadata.is_dir() && !metadata.file_type().is_symlink() {
            walk_snapshot(path.as_path(), relative.as_str(), files)?;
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
    walk_snapshot(root, "", &mut files)?;
    return Ok(Snapshot {
        files,
    });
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
