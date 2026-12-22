//! What:
//!  The pure path claim decisions of trace execution.
//! Why:
//!  Workers touching a path an in-flight operation selected wait for that operation's capture,
//!  or for its landing when the path is removed,
//!  and those created,
//!  removed and blocker decisions are pure functions of planned operations.
//!  Starting workers and awaiting their connections stay outside this module.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // createdPaths, removedPaths, blockerOf
//! ```

/// Import the planned operation records these decisions inspect.
/// What:
///     `TraceOperation` holds the named changes with their kinds and paths,
///     and `push_unique_path` keeps first-occurrence order for the returned path sets.
/// Why:
///     The path decisions read planned operations rather than trace commits,
///     because reproduction paths are already named there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { pushUniquePath, type TraceOperation } from './trace-replay-planning';
/// ```
use crate::trace_replay_planning::{
    TraceOperation,
    push_unique_path,
};
/// Import the change kind enum used by the path decisions.
/// What:
///     `TraceReplayChangeKind` distinguishes additions and renames from modifications and deletions.
/// Why:
///     Created paths come from additions and rename destinations,
///     while removed paths come from deletions and rename sources.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ShapeChangeKind } from './commit-shape-trace-fixture';
/// ```
use crate::trace_replay_committed_shapes::TraceReplayChangeKind;

/// What:
///  Which claim signal an operation waits for on one path.
/// Why:
///  The live worker layer awaits a promise handle,
///  so the pure decision returns a typed signal rather than a promise,
///  keeping worker handles out of this module.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type BlockerSignal = 'captured' | 'finished';
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum TraceReplayBlockerSignal {
    /// What:
    ///  Wait until the claiming operation captured the path's bytes.
    /// Why:
    ///  Every overlap without a removal waits only for that capture.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// 'captured'
    /// ```
    Captured,
    /// What:
    ///  Wait until the claiming operation's wrapper exited after its landing.
    /// Why:
    ///  Removing a path a claimant creates needs the landing first,
    ///  because the path exists in neither the base nor the worktree before it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// 'finished'
    /// ```
    Finished,
}

/// What:
///  The claim an in-flight operation holds on one path.
/// Why:
///  The only claim field the blocker rule reads is whether the claiming operation or an earlier
///  in-flight operation creates the path;
///  promise handles belong to the live worker layer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PathClaim = Readonly<{ captured: Promise<void>; finished: Promise<void>; adds: boolean }>;
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct TraceReplayPathClaim {
    /// What:
    ///  Whether the claiming operation or an earlier in-flight operation creates this path.
    /// Why:
    ///  A removal waits for landing only when the claimant creates the path.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// adds: boolean;
    /// ```
    pub adds: bool,
}

/// What:
///  Paths an operation creates:
///  additions and rename destinations.
/// Why:
///  Operations claim and stage these paths,
///  and an earlier in-flight creation decides whether a later removal waits for landing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function createdPaths(operation: TraceOperation): ReadonlySet<string> {
///   return new Set(operation.changes.flatMap(change => change.shape.kind === 'add' || change.shape.kind === 'rename' ? [change.path] : []));
/// }
/// ```
pub fn created_paths(operation: &TraceOperation) -> Vec<String> {
    // What: Collect unique created paths in change order.
    // Why: The returned list reproduces the insertion order of the TypeScript `Set`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const created = [];
    // ```
    let mut created: Vec<String> = Vec::new();
    for change in &operation.changes {
        // What: Decide whether this change creates its path.
        // Why: Only additions and rename destinations create paths.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const creates = change.shape.kind === 'add' || change.shape.kind === 'rename';
        // ```
        let creates: bool = match change.shape.kind {
            TraceReplayChangeKind::Add => true,
            TraceReplayChangeKind::Rename => true,
            TraceReplayChangeKind::Modify => false,
            TraceReplayChangeKind::Delete => false,
        };
        if creates {
            // What: Add the created path once in first-seen order.
            // Why: The `Set` drops repeated creations while keeping their earliest position.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // pushUniquePath(created, change.path);
            // ```
            push_unique_path(
                &mut created,
                &change.path,
            );
        }
    }
    // What: Return the created path list.
    // Why: Callers inspect membership and order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return new Set(created);
    // ```
    return created;
}

/// What:
///  Paths an operation removes:
///  deletions and rename sources.
/// Why:
///  Operations claim these paths too,
///  and removal of a created path forces waiting for the claimant's landing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function removedPaths(operation: TraceOperation): ReadonlySet<string> {
///   return new Set(operation.changes.flatMap(change => [
///     ...(change.shape.kind === 'delete' ? [change.path] : []),
///     ...(change.from === undefined ? [] : [change.from]),
///   ]));
/// }
/// ```
pub fn removed_paths(operation: &TraceOperation) -> Vec<String> {
    // What: Collect unique removed paths in change order.
    // Why: The returned list reproduces the insertion order of the TypeScript `Set`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const removed = [];
    // ```
    let mut removed: Vec<String> = Vec::new();
    for change in &operation.changes {
        // What: Check whether this change deletes its own path.
        // Why: A deletion removes its destination path.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (change.shape.kind === 'delete') pushUniquePath(removed, change.path);
        // ```
        let deletes_path: bool = match change.shape.kind {
            TraceReplayChangeKind::Delete => true,
            TraceReplayChangeKind::Add => false,
            TraceReplayChangeKind::Modify => false,
            TraceReplayChangeKind::Rename => false,
        };
        if deletes_path {
            // What: Add the deleted path in its first-seen position.
            // Why: A deletion names the path it removes before any rename source on the same change.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // pushUniquePath(removed, change.path);
            // ```
            push_unique_path(
                &mut removed,
                &change.path,
            );
        }
        // What: Add a source path when the change names one.
        // Why: Rename sources are removed after their destinations are written,
        //  and any change carrying a source removes it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (change.from !== undefined) pushUniquePath(removed, change.from);
        // ```
        if let Some(from_path) = &change.from {
            // What: Add the source path in its first-seen position.
            // Why: The `Set` records removals in the same flatMap order as the reference.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // pushUniquePath(removed, from_path);
            // ```
            push_unique_path(
                &mut removed,
                from_path,
            );
        }
    }
    // What: Return the removed path list.
    // Why: Callers inspect membership and order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return new Set(removed);
    // ```
    return removed;
}

/// What:
///  Choose what an operation waits for on one of its paths.
/// Why:
///  A removal of a path the claimant creates waits for the claimant's landing,
///  while every other overlap waits only for its capture.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function blockerOf({ claim, removes }): Promise<void> {
///   return removes && claim.adds ? claim.finished : claim.captured;
/// }
/// ```
pub fn blocker_of(
    claim: &TraceReplayPathClaim,
    removes: bool,
) -> TraceReplayBlockerSignal {
    // What: Test whether this operation removes a path the claim creates.
    // Why: Only that combination needs the claimant's landing before the commit can name the path.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (removes && claim.adds) return 'finished';
    // ```
    if removes && claim.adds {
        // What: Return the landing signal choice.
        // Why: The path exists in neither the base nor the worktree until that landing.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return claim.finished;
        // ```
        return TraceReplayBlockerSignal::Finished;
    }
    // What: Return the capture signal choice for every other overlap.
    // Why: The claiming operation's bytes are captured by then,
    //  or its claim does not create the removed path.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return claim.captured;
    // ```
    return TraceReplayBlockerSignal::Captured;
}

/// What:
///  Unit tests for trace execution path decisions against the captured corpus.
/// Why:
///  Keeps test functions in a sidecar file as the repository's Rust rules require.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // see trace_replay_execution_tests.rs
/// ```
#[cfg(test)]
#[path = "trace_replay_execution_tests.rs"]
mod tests;
