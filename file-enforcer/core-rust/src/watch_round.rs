//! What:
//!  One watch round:
//! choose the watched directories,
//! run check,
//! judge hand edits,
//! and publish what drifted.
//! Why:
//!  The long-lived loop in `watch` calls these helpers on every burst of file-system events;
//! keeping them in a sibling module keeps each source file short.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function syncWatches(watcher, current, wanted): boolean; function cycle(shared, sink, base, changed, paths, notifier, lastWritten): void
//! ```

/// Imports `CollectingSink`,
/// `Event`,
/// `EventSink` from `crate::event`.
use crate::event::{
    CollectingSink,
    Event,
    EventSink,
};
/// Imports `read_real` from `crate::real_fs`.
use crate::real_fs::read_real;
/// Imports `Stamp`,
/// `changed_since_baseline` from `crate::real_fs_stamp`,
/// the metadata identity a watch compares around its read and the sources that moved.
use crate::real_fs_stamp::{
    Stamp,
    changed_since_baseline,
};
/// Imports `EXIT_CLEAN`,
/// `RunMode`,
/// `RunRequest`,
/// `WatchPaths` from `crate::run`.
use crate::run::{
    EXIT_CLEAN,
    RunMode,
    RunRequest,
    WatchPaths,
};
/// Imports `Shared` from `crate::server`.
use crate::server::Shared;
/// Imports `RpcSink` from `crate::server_connection`.
use crate::server_connection::RpcSink;
/// Imports `Observed`,
/// `observed_of` from `crate::view_types`.
use crate::view_types::{
    Observed,
    observed_of,
};
/// Imports `WatchCache` from `crate::watch_cache`.
use crate::watch_cache::WatchCache;
/// Imports `WatchNotifier` from `crate::watch_notification`.
use crate::watch_notification::WatchNotifier;
/// Imports `run_watch_detailed` from `crate::watch_run`.
use crate::watch_run::run_watch_detailed;
/// Imports `RecommendedWatcher`,
/// `RecursiveMode`,
/// `Watcher` from `notify`.
use notify::{
    RecommendedWatcher,
    RecursiveMode,
    Watcher,
};
/// Imports `Value` from `serde_json`.
use serde_json::Value;
/// Imports `BTreeMap`,
/// `BTreeSet` from `std::collections`.
///  `BTreeMap` is a sorted map from owned text to a value
/// (TS:
/// a `Map`,
/// iterated in key order).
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
/// Imports `Mutex` from `std::sync`.
/// What:
///     `Mutex` is a lock around a value (TS has no equivalent:
/// threads share memory).
/// Why:
///     The watch's cache is shared with client requests while the watch is attached,
/// so both sides lock it after the run lock.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Mutex } from 'std/sync';
/// ```
use std::sync::Mutex;

/// What:
///  The nearest ancestor of a path that exists,
/// or the path itself when it does.
/// Why:
///  An absent fan-out root is watched through its nearest existing ancestor,
/// so its creation is noticed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function nearestExisting(path: string): string
/// ```
fn nearest_existing(path: &Path) -> PathBuf {
    let mut current = path.to_path_buf();
    while !current.exists() {
        match current.parent() {
            Some(parent) => current = parent.to_path_buf(),
            None => break,
        }
    }
    return current;
}

/// What:
///  The directories to watch for a run's paths and the config file.
///  `BTreeSet` is a sorted set (TS:
/// `Set`,
/// iterated in order).
/// Why:
///  Files are watched through their parent directory so creation,
/// replacement and deletion all show up.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function watchTargets(root: string, config: string, paths: WatchPaths): Set<string>
/// ```
pub(crate) fn watch_targets(
    root: &Path,
    config: &Path,
    paths: &WatchPaths,
) -> BTreeSet<PathBuf> {
    let mut targets: BTreeSet<PathBuf> = BTreeSet::new();
    if let Some(parent) = config.parent() {
        targets.insert(nearest_existing(parent));
    }
    for file in &paths.files {
        let parent = Path::new(file)
            .parent()
            .map(Path::to_path_buf)
            .unwrap_or_default();
        targets.insert(nearest_existing(&root.join(parent)));
    }
    for directory in &paths.directories {
        targets.insert(nearest_existing(&root.join(directory)));
    }
    return targets;
}

/// What:
///  Bring the watcher's registrations in line with the wanted set.
/// Why:
///  Newly discovered directories are added,
/// directories no longer needed are dropped.
///  A registration whose folder is already gone stays until its queued event is read,
/// because dropping it from `current` first hides the rename or removal from the rescan it asks for.
///  The result says whether a directory was newly watched,
/// because a change made to it before the watch began produced no event
/// and only a fresh run can notice it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function syncWatches(watcher: Watcher, current: Set<string>, wanted: Set<string>): boolean
/// ```
pub(crate) fn sync_watches(
    watcher: &mut RecommendedWatcher,
    current: &mut BTreeSet<PathBuf>,
    wanted: &BTreeSet<PathBuf>,
) -> bool {
    for stale in current
        .difference(wanted)
        .cloned()
        .collect::<Vec<PathBuf>>()
    {
        let folder_still_there = match std::fs::symlink_metadata(&stale) {
            Ok(metadata) => metadata.file_type().is_dir(),
            Err(_) => false,
        };
        if !folder_still_there {
            continue;
        }
        let _ = watcher.unwatch(&stale);
        current.remove(&stale);
    }
    let mut armed_new = false;
    for added in wanted.difference(&current.clone()) {
        #[cfg(test)]
        crate::test_support::delay_watch_step("arm-watch");
        if watcher.watch(added, RecursiveMode::NonRecursive).is_ok() {
            current.insert(added.clone());
            armed_new = true;
        }
    }
    return armed_new;
}

/// What:
///  Drop every watch registration so the next sync re-adds them.
/// Why:
///  After a lost event or a replaced folder the old registrations may describe inodes no longer at these paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function forgetWatches(watcher: Watcher, current: Set<string>): void {
///   for (const path of [...current]) { watcher.unwatch(path); }
///   current.clear();
/// }
/// ```
pub(crate) fn forget_watches(
    watcher: &mut RecommendedWatcher,
    current: &mut BTreeSet<PathBuf>,
) {
    for path in current.iter().cloned().collect::<Vec<PathBuf>>() {
        let _ = watcher.unwatch(&path);
    }
    current.clear();
}

/// What:
///  Drop only the named watch registrations.
/// Why:
///  Renaming one watched folder leaves every other registration armed,
/// so events beside it keep arriving while the moved path is re-registered.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function forgetRegisteredWatches(watcher: Watcher, current: Set<string>, forget: Set<string>): void {
///   for (const path of forget) { if (current.delete(path)) watcher.unwatch(path); }
/// }
/// ```
pub(crate) fn forget_registered_watches(
    watcher: &mut RecommendedWatcher,
    current: &mut BTreeSet<PathBuf>,
    forget: &BTreeSet<PathBuf>,
) {
    for path in forget {
        if current.remove(path) {
            let _ = watcher.unwatch(path);
        }
    }
}

/// What:
///  Render one path as display text.
/// Why:
///  The configuration path outside the watched root is dropped,
///  and one inside it becomes the same repo-relative spelling events use.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function pathText(path: string): string { return path; }
/// ```
pub(crate) fn path_text(path: &Path) -> String {
    return path.display().to_string();
}

/// What:
///  Tell the watch client which source path it waits for and why.
/// Why:
///  An open write or an unresolved merge conflict keeps the generated copy unchanged,
/// and the person needs the path that holds it up.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function emitWaiting(sink: RpcSink, path: string, reason: string): void {
///   sink.emit({ type: 'waiting', code: 'source-unsettled', message: `waiting for ${path} ...`, path });
/// }
/// ```
pub(crate) fn emit_waiting(
    sink: &mut RpcSink,
    path: &str,
    reason: &str,
) {
    let message = format!("waiting for {path} to settle before writing generated files: {reason}");
    let mut event = Event::new("waiting", "source-unsettled", &message);
    event.set_field("path", Value::String(path.to_string()));
    sink.emit(event);
}

/// What:
///  Run one request under the shared run lock.
/// Why:
///  A watch cycle is a run like any other and must not overlap one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function runLocked(shared: Shared, request: RunRequest, sink: EventSink, paths: WatchPaths): number
/// ```
fn run_locked(
    shared: &Shared,
    request: &RunRequest,
    sink: &mut dyn EventSink,
    paths: &mut WatchPaths,
    cache: &Mutex<WatchCache>,
) -> i32 {
    let _guard = shared.run_lock.lock();
    // What: Lock the shared watch cache only after the run lock.
    // Why: Client requests take the same two locks in this order, so neither can deadlock the other.
    // What: Recover a poisoned cache lock instead of failing the round.
    // Why: The next full plan rebuilds every cached fact from disk, so a panic while locking loses only reuse.
    let mut cache_guard = match cache.lock() {
        Ok(guard) => guard,
        Err(poisoned) => poisoned.into_inner(),
    };
    return run_watch_detailed(request, &shared.registry, sink, paths, &mut cache_guard);
}

/// What:
///  Whether `path` on disk still holds exactly the state the watch last wrote there.
/// Why:
///  A source change makes a generated file drift while its path is in `changed` from the watch's own write;
///  equal state means the file was not edited by hand.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function stillHoldsWatchWrite(root: string, path: string, lastWritten: Map<string, Observed>): boolean {
///   const written = lastWritten.get(path); if (!written) return false;
///   try { return observedOf(readReal(root, path)) === written; } catch { return false; }
/// }
/// ```
fn still_holds_watch_write(
    root: &Path,
    path: &str,
    last_written: &BTreeMap<String, Observed>,
) -> bool {
    // What: `let Some(written_state) = last_written.get(path) else { return false };` binds the recorded state or says no write is known.
    // Why: A path the watch never wrote is not covered by the own-write exemption.
    let Some(written_state) = last_written.get(path) else {
        return false;
    };
    // What: `let Ok(current) = read_real(root, path) else { return false };` reads the real state or treats a read failure as a difference.
    // Why: An unreadable or link-replaced path is not the regular file the watch left.
    let Ok(current) = read_real(root, path) else {
        return false;
    };
    return &observed_of(&current) == written_state;
}

/// What:
///  Run one watch cycle:
/// check,
/// warn about hand edits,
/// then write,
/// and remember what it wrote.
/// Why:
///  A drifted file that was itself among the changed paths was edited by hand,
/// unless its content still holds the watch's own last write;
/// one that drifted because an input changed was not,
/// and gets no warning.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function cycle(shared: Shared, sink: RpcSink, request: RunRequest, changed: Set<string>, paths: WatchPaths, notifier: WatchNotifier, lastWritten: Map<string, Observed>, baselines: Map<string, Stamp | undefined>): Set<string>
/// ```
pub(crate) fn cycle(
    shared: &Shared,
    sink: &mut RpcSink,
    base: &RunRequest,
    changed: &BTreeSet<String>,
    paths: &mut WatchPaths,
    notifier: &mut WatchNotifier,
    last_written: &mut BTreeMap<String, Observed>,
    cache: &Mutex<WatchCache>,
    baselines: &BTreeMap<String, Option<Stamp>>,
) -> BTreeSet<String> {
    #[cfg(test)]
    crate::test_support::reach_watch_gap(&base.root, "before-cycle-read");
    #[cfg(test)]
    crate::test_support::delay_watch_step("cycle-start");
    notifier.finish(sink);
    if !changed.is_empty() {
        // What: Lock the shared watch cache and drop the facts a changed path may have invalidated.
        // Why: A same-tick write can keep its metadata stamp, so an event is what proves the path needs a fresh read.
        let mut cache_guard = match cache.lock() {
            Ok(guard) => guard,
            Err(poisoned) => poisoned.into_inner(),
        };
        cache_guard.invalidate_paths(changed);
    }
    let mut collected = CollectingSink::default();
    let check = RunRequest {
        mode: RunMode::Check {
            expected_dir: None,
        },
        ..base.clone()
    };
    let mut seen = WatchPaths::default();
    #[cfg(test)]
    crate::test_support::delay_watch_step("cycle-check");
    let code = run_locked(shared, &check, &mut collected, &mut seen, cache);
    let unsettled = seen.unsettled_sources.clone();
    // What: The sources whose stamp moved between the look and the read.
    // Why: Their event may still be queued, so writing their empty bytes would break the whole-copy guarantee.
    let raced = changed_since_baseline(&base.root, baselines, &seen.sources);
    if !seen.files.is_empty() || !seen.directories.is_empty() {
        *paths = seen;
    }
    if !raced.is_empty() {
        return raced;
    }
    // A source with unresolved conflict markers is a whole file on disk but not a settled one;
    // leave its generated copy as it was and name it until the conflict is resolved.
    if !unsettled.is_empty() {
        for path in &unsettled {
            emit_waiting(sink, path, "it holds unresolved merge conflict markers");
        }
        return BTreeSet::new();
    }
    let mut drifts: Vec<&Event> = Vec::new();
    for event in &collected.events {
        if event.event_type == "drift" {
            drifts.push(event);
        }
    }
    if code == EXIT_CLEAN && drifts.is_empty() {
        return BTreeSet::new();
    }
    if code != EXIT_CLEAN && drifts.is_empty() {
        for event in &collected.events {
            sink.emit(event.clone());
        }
        return BTreeSet::new();
    }
    let mut edited: Vec<String> = Vec::new();
    for drift in drifts {
        let path = drift
            .fields
            .get("path")
            .and_then(Value::as_str)
            .unwrap_or_default();
        if changed.contains(path) && !still_holds_watch_write(&base.root, path, last_written) {
            let message = format!(
                "{path} is generated and was edited; it is being regenerated, edit its source instead"
            );
            sink.emit(Event::new("warning", "generated-file-edited", &message));
            edited.push(path.to_string());
        }
    }
    let write = RunRequest {
        mode: RunMode::Write,
        ..base.clone()
    };
    let mut after = WatchPaths::default();
    #[cfg(test)]
    crate::test_support::delay_watch_step("cycle-write");
    let write_code = run_locked(shared, &write, sink, &mut after, cache);
    // What: Take the written states out before the rest of `after` may replace `paths`.
    // Why: Every successful write updates the watch's record even when no new path was read.
    let written_states = std::mem::take(&mut after.written_states);
    for (path, state) in written_states {
        last_written.insert(path, state);
    }
    if !after.files.is_empty() || !after.directories.is_empty() {
        *paths = after;
    }
    if write_code == EXIT_CLEAN {
        for path in edited {
            notifier.notify_edited(&path);
        }
    }
    return BTreeSet::new();
}
