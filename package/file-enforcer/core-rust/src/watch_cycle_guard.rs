//! What:
//!  Guards one watch cycle against a source that moved between the open-write look and its read:
//!  takes the source stamp baselines before the look,
//!  runs the cycle when no open write holds it,
//!  and holds a raced source like an open write.
//! Why:
//!  A writer can truncate a source after the look and before the read,
//!  and its event may reach the loop later still;
//!  this keeps the empty gap from reaching the generated file.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function sourceBaselinesBeforeLook(root, paths, changed, cache): Map<string, Stamp | undefined>
//! function runCycleAfterLook(...): boolean
//! ```

/// Imports `Stamp`,
/// `file_stamp` from `crate::real_fs_stamp`.
///  `Stamp` is the metadata identity a watch compares;
///  `file_stamp` reads the identity of one path without following a link.
use crate::real_fs_stamp::{
    Stamp,
    file_stamp,
};
/// Imports `RunRequest`,
/// `WatchPaths` from `crate::run`.
///  `RunRequest` is the request every cycle copies;
///  `WatchPaths` lists the files and directories the last round read.
use crate::run::{
    RunRequest,
    WatchPaths,
};
/// Imports `Shared` from `crate::server`,
/// the in-process server state a cycle locks.
use crate::server::Shared;
/// Imports `RpcSink` from `crate::server_connection`,
/// the client connection a cycle emits its events to.
use crate::server_connection::RpcSink;
/// Imports `Observed` from `crate::view_types`,
/// the state the watch last wrote at each generated path.
use crate::view_types::Observed;
/// Imports `WatchCache` from `crate::watch_cache`,
/// the copies and rule plans the watch keeps between rounds.
use crate::watch_cache::WatchCache;
/// Imports `WatchNotifier` from `crate::watch_notification`,
/// the notifier a cycle starts after a hand edit.
use crate::watch_notification::WatchNotifier;
/// Imports the open-write look helpers from `crate::watch_pending_writes`,
/// which filter pending paths and announce the ones that hold the cycle.
use crate::watch_pending_writes::{
    announce_open_writes,
    blocked_open_writes,
    prune_missing_pending,
};
/// Imports `cycle` from `crate::watch_round`,
/// the one-round check and write step.
use crate::watch_round::cycle;
/// Imports `BTreeMap`,
/// `BTreeSet` from `std::collections`.
///  `BTreeMap` maps a path to its stamp or start time (TS:
/// a `Map`);
///  `BTreeSet` is a sorted set (TS:
/// `Set`).
use std::collections::{
    BTreeMap,
    BTreeSet,
};
/// Imports `Path` from `std::path`,
/// a borrowed path (TS:
/// `string`).
use std::path::Path;
/// Imports `Mutex` from `std::sync`.
/// What:
///     `Mutex` is a lock around a value (TS has no equivalent:
/// threads share memory).
/// Why:
///     The watch cache is shared with client requests while the watch is attached.
use std::sync::Mutex;
/// Imports `Instant` from `std::time`,
/// a point on a clock that only moves forward (TS:
/// `performance.now()`).
use std::time::Instant;

/// What:
///  The stamp each watched file is compared against after a round reads it:
///  the pre-look stamp for a path an event marked changed or the cache never read,
///  and the stamp of the cached copy for every other path.
/// Why:
///  A changed path's event says its old copy is obsolete,
///  so only a fresh pre-look stamp proves what was on disk while the watch looked;
///  a late event still differs from the cached copy.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function sourceBaselinesBeforeLook(root, paths, changed, cache): Map<string, Stamp | undefined>
/// ```
pub(super) fn source_baselines_before_look(
    root: &Path,
    paths: &WatchPaths,
    changed: &BTreeSet<String>,
    cache: &Mutex<WatchCache>,
) -> BTreeMap<String, Option<Stamp>> {
    // What: The paths whose current disk stamp must be read before the look.
    // Why: Changed paths lost their cached copy's trust, and uncached paths have none.
    let mut fresh: BTreeSet<String> = BTreeSet::new();
    for path in changed {
        fresh.insert(path.clone());
    }
    // What: The stamps of the copies the cache held before this round.
    // Why: An unchanged path compares its new read against the copy the watch last trusted.
    let mut baselines: BTreeMap<String, Option<Stamp>> = BTreeMap::new();
    {
        let guard = match cache.lock() {
            Ok(guard) => guard,
            Err(poisoned) => poisoned.into_inner(),
        };
        for path in &paths.files {
            if !guard.files.contains_key(path) {
                fresh.insert(path.clone());
            }
        }
        for (path, entry) in &guard.files {
            baselines.insert(path.clone(), entry.stamp);
        }
    }
    for path in fresh {
        let stamp = file_stamp(&root.join(&path));
        baselines.insert(path, stamp);
    }
    return baselines;
}

/// What:
///  Take the baselines,
///  look for open writes,
///  run one cycle when nothing holds it,
///  and hold each source that moved during the read like an open write.
/// Why:
///  The baseline must be taken before the look so a truncation landing in the gap is caught;
///  a raced source waits for its late close event or the bounded wait instead of being copied empty.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function runCycleAfterLook(root, configRelative, shared, sink, base, changed, paths, notifier, lastWritten, cache, pending, announced, mayCycle, settling): boolean
/// ```
pub(super) fn run_cycle_after_look(
    root: &Path,
    config_relative: Option<&str>,
    shared: &Shared,
    sink: &mut RpcSink,
    base: &RunRequest,
    changed: &mut BTreeSet<String>,
    paths: &mut WatchPaths,
    notifier: &mut WatchNotifier,
    last_written: &mut BTreeMap<String, Observed>,
    cache: &Mutex<WatchCache>,
    pending: &mut BTreeMap<String, Instant>,
    announced: &mut BTreeSet<String>,
    may_cycle: bool,
    settling: bool,
) -> bool {
    #[cfg(not(test))]
    let _ = settling;
    let baselines = if may_cycle {
        source_baselines_before_look(root, paths, changed, cache)
    } else {
        BTreeMap::new()
    };
    let blocked = blocked_open_writes(pending, config_relative, paths);
    if announce_open_writes(root, sink, &blocked, announced) {
        return false;
    }
    if !may_cycle {
        return false;
    }
    #[cfg(test)]
    if settling {
        crate::test_support::reach_watch_gap(root, "settling-cycle-before-read");
    }
    let raced = cycle(
        shared,
        sink,
        base,
        changed,
        paths,
        notifier,
        last_written,
        cache,
        &baselines,
    );
    let now = Instant::now();
    for path in raced {
        pending.entry(path.clone()).or_insert(now);
        changed.remove(&path);
        announced.remove(&path);
    }
    return true;
}

/// What:
///  Drop every cached fact after a clock jump or sleep,
///  forget the changed and announced sets,
///  prune gone pending paths,
///  and run the catch-up cycle if no open write holds it.
/// Why:
///  Events may have been missed,
///  so the round rereads everything and still waits for a source whose write is open.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function runClockLostCycle(...): boolean
/// ```
pub(super) fn run_clock_lost_cycle(
    root: &Path,
    config_relative: Option<&str>,
    shared: &Shared,
    sink: &mut RpcSink,
    base: &RunRequest,
    changed: &mut BTreeSet<String>,
    paths: &mut WatchPaths,
    notifier: &mut WatchNotifier,
    last_written: &mut BTreeMap<String, Observed>,
    cache: &Mutex<WatchCache>,
    pending: &mut BTreeMap<String, Instant>,
    announced: &mut BTreeSet<String>,
) -> bool {
    match cache.lock() {
        Ok(mut guard) => guard.clear_all(),
        Err(poisoned) => poisoned.into_inner().clear_all(),
    }
    changed.clear();
    announced.clear();
    prune_missing_pending(root, pending);
    return run_cycle_after_look(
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
    );
}
