//! What:
//!  The server side of `watch`:
//! keep the generated files current and warn when one is edited by hand.
//! Why:
//!  The server watches every path the last run depended on (inputs,
//! outputs,
//! listed directories,
//! the nearest existing ancestor of an absent one,
//! and the config),
//! re-runs when something changes,
//! and so also notices files and directories that appear later.
//! Its watch set is rebuilt after every cycle from what the run actually read.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! async function watchConnection(shared: Shared, sink: RpcSink, configPath: string): Promise<void>
//! ```

/// Imports `CollectingSink`,
/// `Event`,
/// `EventSink` from `crate::event`.
use crate::event::{
    CollectingSink,
    Event,
    EventSink,
};
/// Imports `OutputScope` from `crate::output_scope`.
use crate::output_scope::OutputScope;
/// Imports `read_real` from `crate::real_fs`.
use crate::real_fs::read_real;
/// Imports `Observed`,
/// `observed_of` from `crate::view_types`.
use crate::view_types::{
    Observed,
    observed_of,
};
/// Imports `EXIT_CLEAN`,
/// `RunMode`,
/// `RunRequest`,
/// `WatchPaths`,
/// `run_detailed` from `crate::run`.
use crate::run::{
    EXIT_CLEAN,
    RunMode,
    RunRequest,
    WatchPaths,
    run_detailed,
};
/// Imports `Shared` from `crate::server`.
use crate::server::Shared;
/// Imports `WatchNotifier` from `crate::watch_notification`.
use crate::watch_notification::WatchNotifier;
/// Imports the change classification helpers from `crate::watch_changes`.
use crate::watch_changes::{
    collect_changed,
    pending_matters,
};
/// Imports `RpcSink` from `crate::server_connection`.
use crate::server_connection::RpcSink;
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
///  `BTreeMap` is a sorted map from owned text to a value (TS:
/// a `Map`, iterated in key order).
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
/// Imports `Ordering` from `std::sync::atomic`.
use std::sync::atomic::Ordering;
/// Imports `RecvTimeoutError`,
/// `channel` from `std::sync::mpsc`.
use std::sync::mpsc::{
    RecvTimeoutError,
    channel,
};
/// Imports `Duration`,
/// `Instant` from `std::time`.
use std::time::{
    Duration,
    Instant,
};

/// How long the file system must stay quiet before a cycle runs.
const QUIET_PERIOD: Duration = Duration::from_millis(200);
/// How often the loop pings the client and checks for shutdown.
const TICK: Duration = Duration::from_millis(500);
/// The longest a burst of events may extend the quiet-period wait.
const MAX_DEBOUNCE: Duration = Duration::from_secs(2);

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
fn watch_targets(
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
///  The result says whether a directory was newly watched,
/// because a change made to it before the watch began produced no event
/// and only a fresh run can notice it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function syncWatches(watcher: Watcher, current: Set<string>, wanted: Set<string>): boolean
/// ```
fn sync_watches(
    watcher: &mut RecommendedWatcher,
    current: &mut BTreeSet<PathBuf>,
    wanted: &BTreeSet<PathBuf>,
) -> bool {
    for stale in current
        .difference(wanted)
        .cloned()
        .collect::<Vec<PathBuf>>()
    {
        let _ = watcher.unwatch(&stale);
        current.remove(&stale);
    }
    let mut armed_new = false;
    for added in wanted.difference(&current.clone()) {
        if watcher.watch(added, RecursiveMode::NonRecursive).is_ok() {
            current.insert(added.clone());
            armed_new = true;
        }
    }
    return armed_new;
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
fn path_text(path: &Path) -> String {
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
fn emit_waiting(
    sink: &mut RpcSink,
    path: &str,
    reason: &str,
) {
    let message = format!(
        "waiting for {path} to settle before writing generated files: {reason}"
    );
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
) -> i32 {
    let _guard = shared.run_lock.lock();
    return run_detailed(request, &shared.registry, sink, paths);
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
/// function cycle(shared: Shared, sink: RpcSink, request: RunRequest, changed: Set<string>, paths: WatchPaths, notifier: WatchNotifier, lastWritten: Map<string, Observed>): void
/// ```
fn cycle(
    shared: &Shared,
    sink: &mut RpcSink,
    base: &RunRequest,
    changed: &BTreeSet<String>,
    paths: &mut WatchPaths,
    notifier: &mut WatchNotifier,
    last_written: &mut BTreeMap<String, Observed>,
) {
    notifier.finish();
    let mut collected = CollectingSink::default();
    let check = RunRequest {
        mode: RunMode::Check {
            expected_dir: None,
        },
        ..base.clone()
    };
    let mut seen = WatchPaths::default();
    let code = run_locked(shared, &check, &mut collected, &mut seen);
    let unsettled = seen.unsettled_sources.clone();
    if !seen.files.is_empty() || !seen.directories.is_empty() {
        *paths = seen;
    }
    // A source with unresolved conflict markers is a whole file on disk but not a settled one;
    // leave its generated copy as it was and name it until the conflict is resolved.
    if !unsettled.is_empty() {
        for path in &unsettled {
            emit_waiting(sink, path, "it holds unresolved merge conflict markers");
        }
        return;
    }
    let mut drifts: Vec<&Event> = Vec::new();
    for event in &collected.events {
        if event.event_type == "drift" {
            drifts.push(event);
        }
    }
    if code == EXIT_CLEAN && drifts.is_empty() {
        return;
    }
    if code != EXIT_CLEAN && drifts.is_empty() {
        for event in &collected.events {
            sink.emit(event.clone());
        }
        return;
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
    let write_code = run_locked(shared, &write, sink, &mut after);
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
}

/// What:
///  Serve one `watch` subscription until the client leaves or the server shuts down.
/// Why:
///  The first cycle brings every file current;
/// later cycles run when watched paths change.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function watchConnection(shared: Shared, sink: RpcSink, configPath: string): Promise<void>
/// ```
pub fn watch_connection(
    shared: &Shared,
    mut sink: RpcSink,
    config_path: &Path,
) {
    let root = shared.options.root.clone();
    // Watch keeps every generated file current, so every cycle covers all outputs; the request layer refuses an
    // outputs member instead of ignoring it.
    let base = RunRequest {
        root: root.clone(),
        config_path: config_path.to_path_buf(),
        scope: shared.options.scope,
        mode: RunMode::Write,
        outputs: OutputScope::All,
    };
    let (sender, receiver) = channel();
    let Ok(mut watcher) = notify::recommended_watcher(sender) else {
        sink.emit(Event::new(
            "error",
            "watch-unavailable",
            "the operating system's file watcher could not start",
        ));
        return;
    };
    let mut current: BTreeSet<PathBuf> = BTreeSet::new();
    let mut paths = WatchPaths::default();
    sink.emit(Event::new(
        "watching",
        "watch-started",
        "watching; the first run brings every generated file current",
    ));
    let mut changed: BTreeSet<String> = BTreeSet::new();
    let mut pending: BTreeSet<String> = BTreeSet::new();
    let mut announced: BTreeSet<String> = BTreeSet::new();
    let mut notifier = WatchNotifier::default();
    let mut last_written: BTreeMap<String, Observed> = BTreeMap::new();
    cycle(
        shared,
        &mut sink,
        &base,
        &changed,
        &mut paths,
        &mut notifier,
        &mut last_written,
    );
    let config_relative = config_path
        .strip_prefix(&root)
        .ok()
        .map(path_text);
    let mut last_ping = Instant::now();
    loop {
        let wanted = watch_targets(&root, config_path, &paths);
        let armed_new = sync_watches(&mut watcher, &mut current, &wanted);
        if shared.shutdown.load(Ordering::SeqCst) {
            return;
        }
        // A directory is watched only after the run that discovered it, so a change made between that run's read and
        // the watch produced no event. One more cycle, started after the watch exists, settles it:
        // anything changed later is reported by the watcher.
        if armed_new {
            cycle(
                shared,
                &mut sink,
                &base,
                &BTreeSet::new(),
                &mut paths,
                &mut notifier,
                &mut last_written,
            );
            continue;
        }
        // A closed client is noticed by a failing write, so ping on a clock, not only when the file system is quiet.
        if last_ping.elapsed() >= TICK {
            if !sink.ping() {
                return;
            }
            last_ping = Instant::now();
        }
        match receiver.recv_timeout(TICK) {
            Ok(first) => {
                collect_changed(&root, first, &mut changed, &mut pending, &mut announced);
                let debounce_started = Instant::now();
                while debounce_started.elapsed() < MAX_DEBOUNCE {
                    let Ok(next) = receiver.recv_timeout(QUIET_PERIOD) else {
                        break;
                    };
                    collect_changed(&root, next, &mut changed, &mut pending, &mut announced);
                }
            }
            Err(RecvTimeoutError::Timeout) => continue,
            Err(RecvTimeoutError::Disconnected) => return,
        }
        // What: `blocked` is the list of pending paths this watch depends on.
        // Why: Only a source, output or config file may hold the cycle back; a swap file must not.
        let mut blocked: Vec<String> = Vec::new();
        for path in &pending {
            if pending_matters(path, config_relative.as_deref(), &paths) {
                blocked.push(path.clone());
            }
        }
        // A write still open is half a file; wait for its close instead of reading it,
        // and say which path holds the wait.
        if !blocked.is_empty() {
            for path in &blocked {
                if !announced.contains(path) {
                    emit_waiting(&mut sink, path, "its write is still open");
                    announced.insert(path.clone());
                }
            }
            continue;
        }
        if changed.is_empty() {
            continue;
        }
        cycle(
            shared,
            &mut sink,
            &base,
            &changed,
            &mut paths,
            &mut notifier,
            &mut last_written,
        );
        changed.clear();
    }
}

/// What:
///  Tests for a watch cycle's handling of its own write beside a source change.
/// Why:
///  The changed paths are built directly so one round holds both every time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import './watch.test';
/// ```
#[cfg(test)]
#[path = "watch_tests.rs"]
mod tests;
