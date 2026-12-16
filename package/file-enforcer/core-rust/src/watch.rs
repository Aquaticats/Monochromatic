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

/// Imports `Event`,
/// `EventSink` from `crate::event`.
use crate::event::{
    Event,
    EventSink,
};
/// Imports `OutputScope` from `crate::output_scope`.
use crate::output_scope::OutputScope;
/// Imports `RunMode`,
/// `RunRequest`,
/// `WatchPaths` from `crate::run`.
use crate::run::{
    RunMode,
    RunRequest,
    WatchPaths,
};
/// Imports `Shared` from `crate::server`.
use crate::server::Shared;
/// Imports `RpcSink` from `crate::server_connection`.
use crate::server_connection::RpcSink;
/// Imports `Observed` from `crate::view_types`.
use crate::view_types::Observed;
/// Imports the change classification helpers from `crate::watch_changes`.
use crate::watch_changes::{
    collect_changed,
    pending_matters,
};
/// Imports `WatchNotifier` from `crate::watch_notification`.
use crate::watch_notification::WatchNotifier;
/// Imports the one-round helpers from `crate::watch_round`.
use crate::watch_round::{
    cycle,
    emit_waiting,
    path_text,
    sync_watches,
    watch_targets,
};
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
