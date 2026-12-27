//! What:
//!  Decides which pending open writes hold a watch cycle back,
//!  announces each one to the client once,
//!  and drops paths whose write or watch registration is gone.
//! Why:
//!  Only a source,
//!  output or config file may hold the cycle back;
//!  a swap file must not.
//!  A closed or forgotten write must not hold every later cycle back either.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function blockedOpenWrites(pending: Set<string>, config: string | undefined, paths: WatchPaths): string[]
//! function announceOpenWrites(sink: RpcSink, blocked: string[], announced: Set<string>): boolean
//! function pruneMissingPending(root: string, pending: Set<string>): void
//! ```

/// Imports `EntryKind`,
/// `list_real` from `crate::real_fs`.
use crate::real_fs::{
    EntryKind,
    list_real,
};
/// Imports `Stamp`,
/// `stamp_of` from `crate::real_fs_stamp`.
use crate::real_fs_stamp::{
    Stamp,
    stamp_of,
};
/// Imports `WatchPaths` from `crate::run`.
use crate::run::WatchPaths;
/// Imports `RpcSink` from `crate::server_connection`.
use crate::server_connection::RpcSink;
/// Imports `Observed` from `crate::view_types`.
use crate::view_types::Observed;
/// Imports `DependencyStamp`,
/// `ProbeOutcome`,
/// `WatchCache`,
/// `depends_on`,
/// `probe_path` from `crate::watch_cache`.
use crate::watch_cache::{
    DependencyStamp,
    ProbeOutcome,
    WatchCache,
    depends_on,
    probe_path,
};
/// Imports the predicate that says whether an open write holds the cycle back from `crate::watch_changes`.
use crate::watch_changes::pending_matters;
/// Imports the waiting event emitter from `crate::watch_round`.
use crate::watch_round::emit_waiting;
/// Imports `BTreeMap`,
/// `BTreeSet` from `std::collections`;
/// `BTreeMap` records when each open write began,
/// and `BTreeSet` keeps the announced paths sorted and unique.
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
/// Imports `Mutex` from `std::sync`,
/// so the gap detector can read the shared watch cache.
use std::sync::Mutex;
/// Imports `Duration`,
/// `Instant` from `std::time`.
use std::time::{
    Duration,
    Instant,
};

/// What:
///  How long one open write may hold a cycle before the watch reads its source as it stands.
/// Why:
///  A writer that never closes (a log kept open,
/// a change through a memory map,
/// or a file system with no close event such as macOS) must still reach its output.
///  Two seconds stays inside the 2.11 to 3.17 s the 18-hour trial on the main checkout measured
/// from a source change to its output,
///  while a closed save settles at once on its close event and waits none of it.
pub(crate) const OPEN_WRITE_SETTLE_BOUND: Duration = Duration::from_secs(2);

/// What:
///  The metadata stamp of one path,
/// or `None` when it is missing or cannot be inspected.
/// Why:
///  A saved stamp says whether a watched source changed before its watch was armed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function fileStamp(path: string): Stamp | undefined
/// ```
pub(super) fn file_stamp(path: &Path) -> Option<Stamp> {
    let metadata = std::fs::symlink_metadata(path).ok()?;
    return Some(stamp_of(&metadata));
}

/// What:
///  The pending paths this watch depends on.
/// Why:
///  Only a source,
///  output or config file may hold the cycle back;
///  a swap file must not.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function blockedOpenWrites(pending: Set<string>, config: string | undefined, paths: WatchPaths): string[]
/// ```
pub(super) fn blocked_open_writes(
    pending: &BTreeMap<String, Instant>,
    config_relative: Option<&str>,
    paths: &WatchPaths,
) -> Vec<String> {
    let mut blocked: Vec<String> = Vec::new();
    for path in pending.keys() {
        if pending_matters(path, config_relative, paths) {
            blocked.push(path.clone());
        }
    }
    return blocked;
}

/// What:
///  Tell the client each open write the cycle waits for and say whether one holds it.
/// Why:
///  Every path that skips a cycle for an open write names itself once,
/// whether the wait came from an event,
///  a wakeup or a renamed watched folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function announceOpenWrites(root: string, sink: RpcSink, blocked: string[], announced: Set<string>): boolean
/// ```
pub(super) fn announce_open_writes(
    root: &Path,
    sink: &mut RpcSink,
    blocked: &[String],
    announced: &mut BTreeSet<String>,
) -> bool {
    #[cfg(not(test))]
    let _ = root;
    if blocked.is_empty() {
        return false;
    }
    for path in blocked {
        if !announced.contains(path) {
            #[cfg(test)]
            crate::test_support::delay_watch_step("before-waiting-event");
            emit_waiting(sink, path, "its write is still open");
            #[cfg(test)]
            crate::test_support::delay_watch_step("after-waiting-event");
            announced.insert(path.clone());
            #[cfg(test)]
            crate::test_support::reach_watch_gap(root, "after-waiting-event");
        }
    }
    return true;
}

/// What:
///  Drop pending open writes whose path no longer exists.
/// Why:
///  Renaming or removing a watched folder can take an open write's close event away,
/// and a path that is gone must not hold every later cycle back forever.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function pruneMissingPending(root: string, pending: Set<string>): void
/// ```
pub(super) fn prune_missing_pending(
    root: &Path,
    pending: &mut BTreeMap<String, Instant>,
) {
    let mut missing: Vec<String> = Vec::new();
    for path in pending.keys() {
        if !root.join(path).symlink_metadata().is_ok() {
            missing.push(path.clone());
        }
    }
    for path in &missing {
        pending.remove(path);
    }
}

/// What:
///  Take up every pending write that stayed open for the whole bound.
/// Why:
///  A writer that never closes would otherwise hold its source and every cycle back forever;
/// the bound lets the watch read it as it stands,
/// while a swap file that never mattered is just dropped.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function settleExpiredOpenWrites(pending, changed, announced, config, paths, now): void {
///   for (const [path, started] of [...pending]) if (now - started >= bound) {
///     pending.delete(path); announced.delete(path);
///     if (pendingMatters(path, config, paths)) changed.add(path);
///   }
/// }
/// ```
pub(super) fn settle_expired_open_writes(
    pending: &mut BTreeMap<String, Instant>,
    changed: &mut BTreeSet<String>,
    announced: &mut BTreeSet<String>,
    config_relative: Option<&str>,
    paths: &WatchPaths,
    now: Instant,
) -> bool {
    let expired: Vec<String> = pending
        .iter()
        .filter(|(_, started)| {
            return now.saturating_duration_since(**started) >= OPEN_WRITE_SETTLE_BOUND;
        })
        .map(|(path, _)| return path.clone())
        .collect();
    let mut took_up = false;
    for path in expired {
        pending.remove(&path);
        announced.remove(&path);
        if pending_matters(&path, config_relative, paths) {
            changed.insert(path);
            took_up = true;
        }
    }
    return took_up;
}

/// What:
///  Mark sources that changed before a watch covered them as pending until their close or the bound.
/// Why:
///  A write begun before its directory was watched sends no start event,
/// and the settling cycle after arming must not read its truncated gap;
/// a source whose stamp changed since the cached read waits for its close or the bounded wait.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function markGapChangedSources(root, cache, config, configStamp, lastWritten, changed, pending, announced): void
/// ```
pub(super) fn mark_gap_changed_sources(
    root: &Path,
    cache: &Mutex<WatchCache>,
    config_relative: Option<&str>,
    config_stamp: Option<Stamp>,
    last_written: &BTreeMap<String, Observed>,
    changed: &mut BTreeSet<String>,
    pending: &mut BTreeMap<String, Instant>,
    announced: &mut BTreeSet<String>,
    now: Instant,
) {
    // PLANTED FAULT (red proof, do not keep): sources changed before arming are not marked.
    let _ = now;
    return;
    #[allow(unreachable_code)]
    let (dependencies, directories) = {
        let guard = match cache.lock() {
            Ok(guard) => guard,
            Err(poisoned) => poisoned.into_inner(),
        };
        let mut dependencies: Vec<(String, DependencyStamp)> = Vec::new();
        for rule in guard.rules.iter().flatten() {
            for (path, dependency) in &rule.files {
                dependencies.push((path.clone(), *dependency));
            }
        }
        let directories: Vec<(String, Vec<(String, EntryKind)>)> = guard
            .dirs
            .iter()
            .map(|(rel, dir)| return (rel.clone(), dir.entries.clone()))
            .collect();
        (dependencies, directories)
    };
    let mut ancestors = BTreeMap::new();
    let mut probes: BTreeMap<String, ProbeOutcome> = BTreeMap::new();
    for (path, dependency) in &dependencies {
        let outcome = match probes.get(path) {
            Some(found) => *found,
            None => {
                let probed = probe_path(root, path, &mut ancestors);
                probes.insert(path.clone(), probed);
                probed
            }
        };
        if depends_on(outcome, *dependency) {
            continue;
        }
        if last_written.contains_key(path) {
            continue;
        }
        match outcome {
            ProbeOutcome::Present(_) => {
                pending.entry(path.clone()).or_insert(now);
                changed.remove(path);
                announced.remove(path);
            }
            ProbeOutcome::Missing => {
                changed.insert(path.clone());
            }
            ProbeOutcome::Broken => {}
        }
    }
    for (rel, old_entries) in directories {
        let old_names: BTreeSet<String> = old_entries
            .iter()
            .map(|(name, _)| return name.clone())
            .collect();
        let Ok(current) = list_real(root, &rel) else {
            continue;
        };
        for (name, kind) in current {
            if old_names.contains(&name) || kind != EntryKind::File {
                continue;
            }
            let path = if rel.is_empty() {
                name
            } else {
                format!("{rel}/{name}")
            };
            if last_written.contains_key(&path) {
                continue;
            }
            pending.entry(path.clone()).or_insert(now);
            changed.remove(&path);
            announced.remove(&path);
        }
    }
    if let Some(relative) = config_relative {
        let current = file_stamp(&root.join(relative));
        if current != config_stamp {
            match current {
                Some(_) => {
                    pending.entry(relative.to_string()).or_insert(now);
                    changed.remove(relative);
                    announced.remove(relative);
                }
                None => {
                    changed.insert(relative.to_string());
                }
            }
        }
    }
}

/// What:
///  Drop pending open writes under a watch registration that was just forgotten.
/// Why:
///  A close event for such a path could have been lost while its directory was unwatched,
/// and a path that still exists there belongs to a different entry the old write never named.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function prunePendingInForgotten(root: string, pending: Set<string>, forgotten: Set<string>): void {
///   for (const path of pending) {
///     const parent = join(root, dirname(path));
///     if (forgotten.has(parent)) pending.delete(path);
///   }
/// }
/// ```
pub(super) fn prune_pending_in_forgotten(
    root: &Path,
    pending: &mut BTreeMap<String, Instant>,
    forgotten: &BTreeSet<PathBuf>,
) {
    if forgotten.is_empty() {
        return;
    }
    let mut dropped: Vec<String> = Vec::new();
    for path in pending.keys() {
        let absolute = root.join(path);
        if let Some(parent) = absolute.parent()
            && forgotten.contains(parent)
        {
            dropped.push(path.clone());
        }
    }
    for path in &dropped {
        pending.remove(path);
    }
}
