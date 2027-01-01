//! What:
//!  Takes one burst of file-system events in,
//!  collects the paths it changed and the watched directories it replaced,
//!  and performs the full rescan after lost events.
//! Why:
//!  The watch loop stays a loop;
//! this module owns debouncing a burst and the rescan its lost or replaced folders ask for.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function handleEventBurst(burst: EventBurst): boolean
//! ```

/// Imports `Stamp`,
/// `file_stamp` from `crate::real_fs_stamp`.
use crate::real_fs_stamp::{
    Stamp,
    file_stamp,
};
/// Imports `RunRequest`,
/// `WatchPaths` from `crate::run`.
use crate::run::{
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
/// Imports the change classification helpers from `crate::watch_changes`.
use crate::watch_changes::{
    changed_watched_directories,
    collect_changed,
    events_lost,
    needs_full_rescan,
};
/// Imports `run_cycle_after_look` from `crate::watch_cycle_guard`,
/// which takes baselines before the look and holds raced sources like open writes.
use crate::watch_cycle_guard::run_cycle_after_look;
/// Imports `WatchNotifier` from `crate::watch_notification`.
use crate::watch_notification::WatchNotifier;
/// Imports the open-write helpers from `crate::watch_pending_writes`.
use crate::watch_pending_writes::{
    prune_missing_pending,
    prune_pending_in_forgotten,
};
/// Imports the one-round helpers from `crate::watch_round`.
use crate::watch_round::{
    forget_registered_watches,
    forget_watches,
};
/// Imports `RecommendedWatcher` from `notify`.
use notify::RecommendedWatcher;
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
///     The event burst clears the shared watch cache before a full rescan.
use std::sync::Mutex;
/// Imports `Receiver` from `std::sync::mpsc`.
use std::sync::mpsc::Receiver;
/// Imports `Duration`,
/// `Instant` from `std::time`.
use std::time::{
    Duration,
    Instant,
};

/// How long the file system must stay quiet before a cycle runs.
const QUIET_PERIOD: Duration = Duration::from_millis(200);
/// The longest a burst of events may extend the quiet-period wait.
const MAX_DEBOUNCE: Duration = Duration::from_secs(2);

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
pub(crate) fn config_stamp_now(
    root: &Path,
    config_relative: Option<&str>,
) -> Option<Stamp> {
    let relative = config_relative?;
    return file_stamp(&root.join(relative));
}

/// What:
///  The state and handles one event burst needs to debounce and rescan.
/// Why:
///  Grouping them keeps the burst call short while every field still names the loop state it borrows.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type EventBurst = { root; receiver; watcher; current; cache; shared; sink; base; notifier; changed; pending; announced; paths; lastWritten; configRelative; configStamp; catchUpDue; received };
/// ```
pub(crate) struct EventBurst<'a> {
    /// The watched worktree root.
    pub root: &'a Path,
    /// The watcher's event queue.
    pub receiver: &'a Receiver<Result<notify::Event, notify::Error>>,
    /// The operating system watcher whose registrations a rescan may drop.
    pub watcher: &'a mut RecommendedWatcher,
    /// The watched directories currently registered.
    pub current: &'a mut BTreeSet<PathBuf>,
    /// The shared watch cache.
    pub cache: &'a Mutex<WatchCache>,
    /// The in-process server state.
    pub shared: &'a Shared,
    /// The client event sink.
    pub sink: &'a mut RpcSink,
    /// The request every cycle copies.
    pub base: &'a RunRequest,
    /// The desktop notifier.
    pub notifier: &'a mut WatchNotifier,
    /// Changed repo-relative paths awaiting a cycle.
    pub changed: &'a mut BTreeSet<String>,
    /// Open writes awaiting their close or bound.
    pub pending: &'a mut BTreeMap<String, Instant>,
    /// Paths already named in a waiting event.
    pub announced: &'a mut BTreeSet<String>,
    /// The watched paths the last round read.
    pub paths: &'a mut WatchPaths,
    /// The state each generated path was left in by the watch's last write.
    pub last_written: &'a mut BTreeMap<String, Observed>,
    /// The config's repo-relative path when it is inside the root.
    pub config_relative: Option<&'a str>,
    /// The config file's metadata stamp after the last cycle.
    pub config_stamp: &'a mut Option<Stamp>,
    /// Whether a full catch-up cycle is still due.
    pub catch_up_due: &'a mut bool,
    /// The first event received for this burst.
    pub received: Result<notify::Event, notify::Error>,
}

/// What:
///  Debounce one received event and the events after it,
/// then rescan after lost or replaced watches.
/// Why:
///  A burst settles the changed paths once it is quiet;
/// lost events or a replaced watched folder ask for a full rescan that returns true.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function handleEventBurst(burst: EventBurst): boolean {
///   collect first; debounce until quiet; if rescan { clear cache; forget watches; cycle; return true; } return false;
/// }
/// ```
pub(crate) fn handle_event_burst(burst: EventBurst<'_>) -> bool {
    let EventBurst {
        root,
        receiver,
        watcher,
        current,
        cache,
        shared,
        sink,
        base,
        notifier,
        changed,
        pending,
        announced,
        paths,
        last_written,
        config_relative,
        config_stamp,
        catch_up_due,
        received,
    } = burst;
    #[cfg(test)]
    crate::test_support::delay_watch_step("after-event-received");
    let mut lost = events_lost(&received);
    let mut forgotten: BTreeSet<PathBuf> = BTreeSet::new();
    for path in changed_watched_directories(&received, current) {
        forgotten.insert(path);
    }
    let mut rescan = needs_full_rescan(&received, current);
    rescan |= collect_changed(root, received, changed, pending, announced, Instant::now());
    let debounce_started = Instant::now();
    while debounce_started.elapsed() < MAX_DEBOUNCE {
        let Ok(next_received) = receiver.recv_timeout(QUIET_PERIOD) else {
            break;
        };
        lost |= events_lost(&next_received);
        for path in changed_watched_directories(&next_received, current) {
            forgotten.insert(path);
        }
        rescan |= needs_full_rescan(&next_received, current);
        rescan |= collect_changed(
            root,
            next_received,
            changed,
            pending,
            announced,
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
            forget_watches(watcher, current);
        } else {
            forget_registered_watches(watcher, current, &forgotten);
            prune_pending_in_forgotten(root, pending, &forgotten);
        }
        changed.clear();
        if lost {
            pending.clear();
        } else {
            prune_missing_pending(root, pending);
        }
        announced.clear();
        *catch_up_due = false;
        if run_cycle_after_look(
            root,
            config_relative,
            shared,
            sink,
            base,
            changed,
            paths,
            notifier,
            last_written,
            cache,
            pending,
            announced,
            true,
            false,
        ) {
            *config_stamp = config_stamp_now(root, config_relative);
        }
        // What: In a test, pause here after a rescan dropped its changed watchers and emitted its waiting events.
        // Why: A control closes an open source before the next sync re-registers the dropped directory.
        #[cfg(test)]
        {
            crate::test_support::reach_watch_gap(root, "after-rescan");
        }
        return true;
    }
    return false;
}
