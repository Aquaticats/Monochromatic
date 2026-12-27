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

/// Imports `WatchPaths` from `crate::run`.
use crate::run::WatchPaths;
/// Imports `RpcSink` from `crate::server_connection`.
use crate::server_connection::RpcSink;
/// Imports the predicate that says whether an open write holds the cycle back from `crate::watch_changes`.
use crate::watch_changes::pending_matters;
/// Imports the waiting event emitter from `crate::watch_round`.
use crate::watch_round::emit_waiting;
/// Imports `BTreeSet` from `std::collections`;
/// it keeps the announced paths sorted and unique.
use std::collections::BTreeSet;
/// Imports `Path`,
/// `PathBuf` from `std::path`.
use std::path::{
    Path,
    PathBuf,
};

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
    pending: &BTreeSet<String>,
    config_relative: Option<&str>,
    paths: &WatchPaths,
) -> Vec<String> {
    let mut blocked: Vec<String> = Vec::new();
    for path in pending {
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
    pending: &mut BTreeSet<String>,
) {
    let mut missing: Vec<String> = Vec::new();
    for path in pending.iter() {
        if !root.join(path).symlink_metadata().is_ok() {
            missing.push(path.clone());
        }
    }
    for path in &missing {
        pending.remove(path);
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
    pending: &mut BTreeSet<String>,
    forgotten: &BTreeSet<PathBuf>,
) {
    if forgotten.is_empty() {
        return;
    }
    let mut dropped: Vec<String> = Vec::new();
    for path in pending.iter() {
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
