//! What:
//!  Turn notify's filesystem events into the changed paths `watch` may act on,
//! and the paths still being written.
//! Why:
//!  An editor writes its target in place and closes it when the save is whole;
//! a rename or a removal is whole at once;
//! an open write is half a file and must wait for its close.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function collectChanged(root, event, changed, pending, announced): void
//! ```

/// Imports `STAGING_MARKER` from `crate::publish`.
use crate::publish::STAGING_MARKER;
/// Imports `WatchPaths` from `crate::run`.
use crate::run::WatchPaths;
/// Imports the event kinds classified here:
/// an open write is unsettled until its close,
/// and a rename or removal is already whole.
use notify::event::{
    AccessKind,
    AccessMode,
    CreateKind,
    EventKind,
    ModifyKind,
    RemoveKind,
    RenameMode,
};
/// Imports `BTreeMap`,
/// `BTreeSet` from `std::collections`.
///  `BTreeMap` records when each open write began,
/// and `BTreeSet` is a sorted set of owned strings (TS:
/// `Set`,
/// iterated in order).
use std::collections::{
    BTreeMap,
    BTreeSet,
};
/// Imports `Path`,
/// `PathBuf` from `std::path`.
use std::path::{
    Path,
    PathBuf,
};
/// Imports `Instant` from `std::time`.
use std::time::Instant;

/// What:
///  Whether a path is a regular file right now,
///  never following a link.
/// Why:
///  A created symlink is settled immediately;
///  only a regular file may still be written.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isRegularFile(path: string): boolean {
///   try { return lstatSync(path).isFile(); } catch { return false; }
/// }
/// ```
pub fn is_regular_file(path: &Path) -> bool {
    // What: `symlink_metadata` returns the metadata of the link itself rather than its target.
    // Why: A link at a source path is never followed by this crate.
    match std::fs::symlink_metadata(path) {
        // What: `Ok(metadata)` binds metadata on success; `.file_type().is_file()` checks for a regular file.
        // Why: Only a regular file has a writer whose close event marks it whole.
        Ok(metadata) => return metadata.file_type().is_file(),
        // What: `Err(_)` means the file is absent or unreadable.
        // Why: A missing path is not an open regular write.
        Err(_) => return false,
    }
}

/// What:
///  Whether an open write to `path` matters to this watch.
/// Why:
///  An editor's swap file or a stray temporary is not a source,
/// so its open handle must not hold the generated files back.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function pendingMatters(path: string, config: string | undefined, paths: WatchPaths): boolean {
///   if (path === config || paths.files.includes(path)) return true;
///   const base = basename(path);
///   if (base.startsWith('.') || base.endsWith('~')) return false;
///   const parent = dirname(path) === '.' ? '' : dirname(path);
///   return paths.directories.includes(parent);
/// }
/// ```
pub fn pending_matters(
    path: &str,
    config_relative: Option<&str>,
    paths: &WatchPaths,
) -> bool {
    if config_relative == Some(path) {
        return true;
    }
    for file in &paths.files {
        if file == path {
            return true;
        }
    }
    // What: `rsplit('/').next()` yields the last path segment, or the whole path when none has a slash.
    // Why: Swap and backup names start with a dot or end with a tilde.
    let base = path.rsplit('/').next().unwrap_or(path);
    if base.starts_with('.') || base.ends_with('~') {
        return false;
    }
    // What: `rsplit_once('/')` yields `(head, tail)` at the last slash, or `None`.
    // Why: A new file under a watched directory may be a glob match not yet in `files`.
    let parent = match path.rsplit_once('/') {
        Some((head, _)) => head,
        None => "",
    };
    for directory in &paths.directories {
        if directory == parent {
            return true;
        }
    }
    return false;
}

/// What:
///  Add the repo-relative paths of one notification to the changed or pending set,
/// skipping staging files.
/// Why:
///  A close after writing,
///  a rename and a removal leave a whole file and are ready to read;
/// an open write or a new file still being written waits for its close,
/// so a half-written source never becomes a generated copy.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function collectChanged(root, received, changed, pending, announced, now): void {
///   const event = received.ok; if (!event) return;
///   classify event kind; for each path skip staging; if unsettled pending.set(rel, now), else pending.delete(rel), changed.add(rel)
/// }
/// ```
pub fn collect_changed(
    root: &Path,
    received: Result<notify::Event, notify::Error>,
    changed: &mut BTreeSet<String>,
    pending: &mut BTreeMap<String, Instant>,
    announced: &mut BTreeSet<String>,
    now: Instant,
) -> bool {
    // What: `let Ok(event) = received else { return false };` binds the event or says no rescan is needed.
    // Why: A watcher error carries no path to classify and no lost-event flag.
    let Ok(event) = received else { return false };
    if event.need_rescan() {
        return true;
    }
    // notify reports both halves of one rename and then a third `Both` event with the same cookie;
    // ignoring the pair summary leaves one change per path and one watch cycle per save.
    if matches!(
        event.kind,
        EventKind::Modify(ModifyKind::Name(RenameMode::Both))
    ) {
        return false;
    }
    // Reading a file is an access event; the run itself reads files, so counting accesses would loop forever.
    // A close after writing is the one access event that proves the writer finished.
    match event.kind {
        EventKind::Access(AccessKind::Close(AccessMode::Write)) => {}
        EventKind::Access(_) => return false,
        _ => {}
    }
    for path in event.paths {
        let mut name = String::new();
        if let Some(file_name) = path.file_name() {
            name = file_name.to_string_lossy().to_string();
        }
        if name.contains(STAGING_MARKER) {
            continue;
        }
        let Ok(relative) = path.strip_prefix(root) else {
            continue;
        };
        let key = relative.display().to_string();
        // What: `unsettled` is true for a data write or a newly created regular file.
        // Why: Those start a write that only its close after writing makes whole.
        let unsettled = match event.kind {
            // PLANTED FAULT (red proof, do not keep): a data write settles at once.
            EventKind::Modify(ModifyKind::Data(_)) => false,
            EventKind::Modify(ModifyKind::Any) | EventKind::Modify(ModifyKind::Other) => true,
            EventKind::Create(CreateKind::File) => is_regular_file(&path),
            _ => false,
        };
        if unsettled {
            // What: The first observation keeps its time; later data events of a growing file do not restart it.
            // Why: A writer that never closes must still reach its output after the bounded wait.
            pending.entry(key.clone()).or_insert(now);
            changed.remove(&key);
            announced.remove(&key);
            continue;
        }
        // What: A metadata change on a path with an open write is not its close.
        // Why: A chmod or timestamp change mid-write must not make the half-written source read.
        if matches!(event.kind, EventKind::Modify(ModifyKind::Metadata(_)))
            && pending.contains_key(&key)
        {
            continue;
        }
        pending.remove(&key);
        announced.remove(&key);
        changed.insert(key);
    }
    return false;
}

/// What:
///  Whether one received event says the watcher dropped events from its queue.
/// Why:
///  A lost close event leaves an open-write record with no future event to clear it,
/// so only a lost event may drop that record;
/// a renamed watched folder keeps it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function eventsLost(received: Result<Event, Error>): boolean {
///   return received.ok?.needRescan ?? false;
/// }
/// ```
pub fn events_lost(received: &Result<notify::Event, notify::Error>) -> bool {
    let Ok(event) = received else {
        return false;
    };
    return event.need_rescan();
}

/// What:
///  The watched directories one received event says were removed,
///  created or renamed.
/// Why:
///  A registration for such a directory may still name an old inode;
/// only those registrations are dropped while the rest stay armed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function changedWatchedDirectories(received, watched: Set<string>): string[] {
///   if (!received.ok) return [];
///   const event = received.ok;
///   if (!isDirectoryChange(event.kind)) return [];
///   return event.paths.filter((path) => watched.has(path));
/// }
/// ```
pub fn changed_watched_directories(
    received: &Result<notify::Event, notify::Error>,
    watched: &BTreeSet<PathBuf>,
) -> Vec<PathBuf> {
    let Ok(event) = received else {
        return Vec::new();
    };
    let directory_kind = matches!(
        &event.kind,
        EventKind::Remove(RemoveKind::Folder)
            | EventKind::Create(CreateKind::Folder)
            | EventKind::Modify(ModifyKind::Name(_))
            | EventKind::Other
    );
    if !directory_kind {
        return Vec::new();
    }
    let mut changed: Vec<PathBuf> = Vec::new();
    for path in &event.paths {
        if watched.contains(path) {
            changed.push(path.clone());
        }
    }
    return changed;
}

/// What:
///  Whether one received event means the watch lost events or a watched directory was replaced.
/// Why:
///  A queue overflow or a folder moved away and recreated leaves cached copies and registrations untrustworthy,
/// so the round must read everything again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function needsFullRescan(received, watched: Set<string>): boolean {
///   if (!received.ok) return false;
///   const event = received.ok;
///   if (event.needRescan()) return true;
///   return changedWatchedDirectories(received, watched).length > 0;
/// }
/// ```
pub fn needs_full_rescan(
    received: &Result<notify::Event, notify::Error>,
    watched: &BTreeSet<PathBuf>,
) -> bool {
    let Ok(event) = received else {
        return false;
    };
    if event.need_rescan() {
        return true;
    }
    return !changed_watched_directories(received, watched).is_empty();
}
