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
/// Imports `WatchCache` from `crate::watch_cache`.
use crate::watch_cache::WatchCache;
/// Imports `WatchCacheSlot` from `crate::watch_cache_slot`,
/// which registers the shared cache handle and releases it when the watch ends.
use crate::watch_cache_slot::WatchCacheSlot;
/// Imports the change classification helpers from `crate::watch_changes`.
use crate::watch_changes::{
    changed_watched_directories,
    collect_changed,
    events_lost,
    needs_full_rescan,
};
/// Imports `WatchNotifier` from `crate::watch_notification`.
use crate::watch_notification::WatchNotifier;
/// Imports the open-write helpers from `crate::watch_pending_writes`,
/// which filter,
/// announce and prune the pending paths whose write is still open,
/// record when they began,
/// settle those past the bound,
/// and mark sources that changed before a watch covered them.
use crate::watch_pending_writes::{
    announce_open_writes,
    blocked_open_writes,
    file_stamp,
    mark_gap_changed_sources,
    prune_missing_pending,
    prune_pending_in_forgotten,
    settle_expired_open_writes,
};
/// Imports the one-round helpers from `crate::watch_round`.
use crate::watch_round::{
    cycle,
    forget_registered_watches,
    forget_watches,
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
/// `TryRecvError`,
/// `channel` from `std::sync::mpsc`.
use std::sync::mpsc::{
    RecvTimeoutError,
    TryRecvError,
    channel,
};
/// Imports `Arc`,
/// `Mutex` from `std::sync`.
/// What:
///     `Arc` is a shared reference-counted pointer (TS:
/// an object several closures keep alive);
///     `Mutex` is a lock around a value (TS has no equivalent:
/// threads share memory).
/// Why:
///     The watch's cache lives in one shared handle that a client request clones to validate the same facts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Arc, Mutex } from 'std/sync';
/// ```
use std::sync::{
    Arc,
    Mutex,
};
/// Imports `Duration`,
/// `Instant`,
/// `SystemTime`,
/// `UNIX_EPOCH` from `std::time`.
use std::time::{
    Duration,
    Instant,
    SystemTime,
    UNIX_EPOCH,
};

/// How long the file system must stay quiet before a cycle runs.
const QUIET_PERIOD: Duration = Duration::from_millis(200);
/// How often the loop pings the client and checks for shutdown.
const TICK: Duration = Duration::from_millis(500);
/// The longest a burst of events may extend the quiet-period wait.
const MAX_DEBOUNCE: Duration = Duration::from_secs(2);
/// A wall-clock jump this far ahead of monotonic time means the machine slept or the clock stepped;
/// ordinary scheduling never separates the two clocks.
const WAKE_GAP: Duration = Duration::from_secs(5);

/// What:
///  Whether wall time and monotonic time separated by more than the wake tolerance.
/// Why:
///  A sleep or a clock step means events may have been missed,
/// so the watch drops its cache and reads everything again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function clock_lost(wallDelta: Duration, monoDelta: Duration): boolean {
///   return wallDelta > monoDelta + WAKE_GAP || monoDelta > wallDelta + WAKE_GAP;
/// }
/// ```
pub(crate) fn clock_lost(
    wall_delta: Duration,
    mono_delta: Duration,
) -> bool {
    return wall_delta > mono_delta + WAKE_GAP || mono_delta > wall_delta + WAKE_GAP;
}

/// What:
///  The metadata stamp of the config file now,
/// or `None` when it has no repo-relative name or cannot be inspected.
/// Why:
///  A config file changed before its watch covered it waits like any other source.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function configStampNow(root: string, configRelative?: string): Stamp | undefined
/// ```
fn config_stamp_now(
    root: &Path,
    config_relative: Option<&str>,
) -> Option<crate::real_fs_stamp::Stamp> {
    let relative = config_relative?;
    return file_stamp(&root.join(relative));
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
    #[cfg(test)]
    crate::test_support::delay_watch_step("before-first-cycle");
    let mut changed: BTreeSet<String> = BTreeSet::new();
    let mut pending: BTreeMap<String, Instant> = BTreeMap::new();
    let mut announced: BTreeSet<String> = BTreeSet::new();
    let mut notifier = WatchNotifier::default();
    let mut last_written: BTreeMap<String, Observed> = BTreeMap::new();
    let config_relative = config_path.strip_prefix(&root).ok().map(path_text);
    let cache = Arc::new(Mutex::new(WatchCache::default()));
    let _cache_slot = WatchCacheSlot::register(shared, Arc::clone(&cache));
    cycle(
        shared,
        &mut sink,
        &base,
        &changed,
        &mut paths,
        &mut notifier,
        &mut last_written,
        cache.as_ref(),
    );
    let mut config_stamp = config_stamp_now(&root, config_relative.as_deref());
    let mut catch_up_due = false;
    let mut last_ping = Instant::now();
    let mut last_wall = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default();
    let mut last_mono = Instant::now();
    loop {
        // A notification that could not be shown is named as soon as its thread has ended.
        notifier.report_finished(&mut sink);
        let now = Instant::now();
        let expired_took_up = settle_expired_open_writes(
            &mut pending,
            &mut changed,
            &mut announced,
            config_relative.as_deref(),
            &paths,
            now,
        );
        let wall_now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default();
        let mono_now = Instant::now();
        let wall_delta = wall_now.saturating_sub(last_wall);
        let mono_delta = mono_now.duration_since(last_mono);
        let mut prefetched: Option<Result<notify::Event, notify::Error>> = None;
        if clock_lost(wall_delta, mono_delta) {
            // What: Lock the shared watch cache and drop its cached copies.
            // Why: A sleep or clock step means events may have been missed.
            match cache.lock() {
                Ok(mut guard) => guard.clear_all(),
                Err(poisoned) => poisoned.into_inner().clear_all(),
            }
            changed.clear();
            announced.clear();
            prune_missing_pending(&root, &mut pending);
            let blocked = blocked_open_writes(&pending, config_relative.as_deref(), &paths);
            if !announce_open_writes(&root, &mut sink, &blocked, &mut announced) {
                cycle(
                    shared,
                    &mut sink,
                    &base,
                    &BTreeSet::new(),
                    &mut paths,
                    &mut notifier,
                    &mut last_written,
                    cache.as_ref(),
                );
                config_stamp = config_stamp_now(&root, config_relative.as_deref());
            }
            last_wall = wall_now;
            last_mono = Instant::now();
            continue;
        }
        last_wall = wall_now;
        last_mono = mono_now;
        let wanted = watch_targets(&root, config_path, &paths);
        let armed_new = sync_watches(&mut watcher, &mut current, &wanted);
        if shared.shutdown.load(Ordering::SeqCst) {
            return;
        }
        // A directory is watched only after the run that discovered it, so a change made between that run's read and
        // the watch produced no event. One more cycle, started after the watch exists, settles it:
        // anything changed later is reported by the watcher.
        if armed_new {
            #[cfg(test)]
            crate::test_support::delay_watch_step("after-arming-new");
            #[cfg(test)]
            crate::test_support::reach_watch_gap(&root, "after-arming-new");
            mark_gap_changed_sources(
                &root,
                cache.as_ref(),
                config_relative.as_deref(),
                config_stamp,
                &last_written,
                &mut changed,
                &mut pending,
                &mut announced,
                Instant::now(),
            );
            match receiver.try_recv() {
                Ok(event) => {
                    prefetched = Some(event);
                    catch_up_due = true;
                }
                Err(TryRecvError::Empty) => {
                    let blocked = blocked_open_writes(&pending, config_relative.as_deref(), &paths);
                    if !announce_open_writes(&root, &mut sink, &blocked, &mut announced) {
                        cycle(
                            shared,
                            &mut sink,
                            &base,
                            &changed,
                            &mut paths,
                            &mut notifier,
                            &mut last_written,
                            cache.as_ref(),
                        );
                        changed.clear();
                        config_stamp = config_stamp_now(&root, config_relative.as_deref());
                    }
                    continue;
                }
                Err(TryRecvError::Disconnected) => return,
            }
        }
        // A closed client is noticed by a failing write, so ping on a clock, not only when the file system is quiet.
        if last_ping.elapsed() >= TICK {
            if !sink.ping() {
                return;
            }
            last_ping = Instant::now();
        }
        if expired_took_up && prefetched.is_none() {
            let blocked = blocked_open_writes(&pending, config_relative.as_deref(), &paths);
            if announce_open_writes(&root, &mut sink, &blocked, &mut announced) {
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
                cache.as_ref(),
            );
            changed.clear();
            config_stamp = config_stamp_now(&root, config_relative.as_deref());
            continue;
        }
        let received = match prefetched {
            Some(event) => event,
            None => match receiver.recv_timeout(TICK) {
                Ok(event) => Ok(event),
                Err(RecvTimeoutError::Timeout) => continue,
                Err(RecvTimeoutError::Disconnected) => return,
            },
        };
        {
            #[cfg(test)]
            crate::test_support::delay_watch_step("after-event-received");
            let mut lost = events_lost(&received);
            let mut forgotten: BTreeSet<PathBuf> = BTreeSet::new();
            for path in changed_watched_directories(&received, &current) {
                forgotten.insert(path);
            }
            let mut rescan = needs_full_rescan(&received, &current);
            rescan |= collect_changed(
                &root,
                received,
                &mut changed,
                &mut pending,
                &mut announced,
                Instant::now(),
            );
            let debounce_started = Instant::now();
            while debounce_started.elapsed() < MAX_DEBOUNCE {
                let Ok(next) = receiver.recv_timeout(QUIET_PERIOD) else {
                    break;
                };
                let next_received: Result<notify::Event, notify::Error> = Ok(next);
                lost |= events_lost(&next_received);
                for path in changed_watched_directories(&next_received, &current) {
                    forgotten.insert(path);
                }
                rescan |= needs_full_rescan(&next_received, &current);
                rescan |= collect_changed(
                    &root,
                    next_received,
                    &mut changed,
                    &mut pending,
                    &mut announced,
                    Instant::now(),
                );
            }
            #[cfg(test)]
            crate::test_support::delay_watch_step("after-event-debounce");
            if rescan {
                // What: Lock the shared watch cache and drop its cached copies.
                // Why: A lost event or replaced watched folder makes every cached fact untrusted.
                match cache.lock() {
                    Ok(mut guard) => guard.clear_all(),
                    Err(poisoned) => poisoned.into_inner().clear_all(),
                }
                // What: Forget every registration only when events were lost; otherwise forget just the changed watched directories.
                // Why: A lost queue may have dropped a directory rename, while keeping unrelated registrations armed preserves their events.
                if lost {
                    forget_watches(&mut watcher, &mut current);
                } else {
                    forget_registered_watches(&mut watcher, &mut current, &forgotten);
                    prune_pending_in_forgotten(&root, &mut pending, &forgotten);
                }
                changed.clear();
                if lost {
                    pending.clear();
                } else {
                    prune_missing_pending(&root, &mut pending);
                }
                announced.clear();
                catch_up_due = false;
                let blocked = blocked_open_writes(&pending, config_relative.as_deref(), &paths);
                if !announce_open_writes(&root, &mut sink, &blocked, &mut announced) {
                    cycle(
                        shared,
                        &mut sink,
                        &base,
                        &BTreeSet::new(),
                        &mut paths,
                        &mut notifier,
                        &mut last_written,
                        cache.as_ref(),
                    );
                    config_stamp = config_stamp_now(&root, config_relative.as_deref());
                }
                // What: In a test, pause here after a rescan dropped its changed watchers and emitted its waiting events.
                // Why: A control closes an open source before the next sync re-registers the dropped directory.
                #[cfg(test)]
                {
                    crate::test_support::reach_watch_gap(&root, "after-rescan");
                }
                last_wall = SystemTime::now()
                    .duration_since(UNIX_EPOCH)
                    .unwrap_or_default();
                last_mono = Instant::now();
                continue;
            }
        }
        let blocked = blocked_open_writes(&pending, config_relative.as_deref(), &paths);
        // A write still open is half a file; wait for its close instead of reading it,
        // and say which path holds the wait.
        if announce_open_writes(&root, &mut sink, &blocked, &mut announced) {
            continue;
        }
        if changed.is_empty() && !catch_up_due {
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
            cache.as_ref(),
        );
        changed.clear();
        catch_up_due = false;
        config_stamp = config_stamp_now(&root, config_relative.as_deref());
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
